//! Inscrição em atualizações da demo pública (`/inscricao`), servida pelo
//! gateway. Guarda **somente**: e-mail digitado, IP, timestamp (unix, UTC),
//! tipo (`inscricao`/`descadastro`) e consentimento. Acesso à demo guarda
//! somente IP + timestamp, com dedupe de 1 registro por IP por hora.
//! Nunca guarda senha nem qualquer outro dado. Os arquivos vivem num volume
//! próprio (`demo-inscricoes`) que o reset de 72h **não** apaga; a leitura é
//! só do dono, pelo endpoint admin com token de ambiente (desligado sem
//! token) ou direto no volume. Sem egress novo: nada é enviado para fora.
//!
//! Update signup for the public demo (`/inscricao`), served by the gateway.
//! It stores **only**: the typed e-mail, IP, timestamp (unix, UTC), kind
//! (`inscricao`/`descadastro`) and consent. Demo access stores only IP +
//! timestamp, deduped to 1 record per IP per hour. It never stores a
//! password or anything else. Files live on their own volume
//! (`demo-inscricoes`) that the 72h reset does **not** wipe; reading is
//! owner-only, via the admin endpoint with an environment token (disabled
//! without a token) or directly on the volume. No new egress.

use crate::http::{url_decode, Request, Response};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

pub const EVENTS_FILE: &str = "inscricoes.jsonl";
pub const ACCESS_FILE: &str = "acessos.jsonl";
/// Um registro de acesso por IP por hora, no máximo.
pub const ACCESS_DEDUPE_SECS: i64 = 3600;

pub struct Store {
    dir: PathBuf,
    write_lock: Mutex<()>,
    recent_access: Mutex<HashMap<String, i64>>,
}

impl Store {
    pub fn new(dir: PathBuf) -> Self {
        let _ = std::fs::create_dir_all(&dir);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700));
        }
        Self {
            dir,
            write_lock: Mutex::new(()),
            recent_access: Mutex::new(HashMap::new()),
        }
    }

    fn append_line(&self, file: &str, value: &Value) -> Result<(), String> {
        let _guard = self.write_lock.lock().unwrap();
        std::fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        let path = self.dir.join(file);
        let mut options = std::fs::OpenOptions::new();
        options.create(true).append(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut handle = options.open(&path).map_err(|e| e.to_string())?;
        let mut line = serde_json::to_string(value).map_err(|e| e.to_string())?;
        line.push('\n');
        handle.write_all(line.as_bytes()).map_err(|e| e.to_string())?;
        handle.sync_data().map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Registra inscrição ou descadastro. Só os cinco campos combinados.
    pub fn registrar_evento(
        &self,
        tipo: &str,
        email: &str,
        ip: &str,
        consentimento: bool,
        ts: i64,
    ) -> Result<(), String> {
        self.append_line(
            EVENTS_FILE,
            &json!({
                "tipo": tipo,
                "email": email,
                "ip": ip,
                "ts": ts,
                "consentimento": consentimento,
            }),
        )
    }

    /// Registra acesso (IP + timestamp), no máximo 1x por IP por hora.
    /// Devolve `true` se gravou. Falha de escrita não derruba a demo.
    pub fn registrar_acesso(&self, ip: &str, ts: i64) -> bool {
        {
            let mut recent = self.recent_access.lock().unwrap();
            if recent.len() > 10_000 {
                recent.retain(|_, last| ts - *last < ACCESS_DEDUPE_SECS);
            }
            if let Some(last) = recent.get(ip) {
                if ts - *last < ACCESS_DEDUPE_SECS {
                    return false;
                }
            }
            recent.insert(ip.to_string(), ts);
        }
        self.append_line(ACCESS_FILE, &json!({"ip": ip, "ts": ts})).is_ok()
    }

    fn ler_jsonl(&self, file: &str) -> Vec<Value> {
        let Ok(text) = std::fs::read_to_string(self.dir.join(file)) else {
            return Vec::new();
        };
        text.lines()
            .filter(|line| !line.trim().is_empty())
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect()
    }

    pub fn eventos(&self) -> Vec<Value> {
        self.ler_jsonl(EVENTS_FILE)
    }

    pub fn acessos(&self) -> Vec<Value> {
        self.ler_jsonl(ACCESS_FILE)
    }
}

/// E-mails atualmente inscritos: último evento de cada e-mail é inscrição.
pub fn ativos(eventos: &[Value]) -> Vec<String> {
    let mut state: Vec<(String, bool)> = Vec::new();
    for event in eventos {
        let (Some(email), Some(tipo)) = (event["email"].as_str(), event["tipo"].as_str()) else {
            continue;
        };
        let subscribed = tipo == "inscricao";
        if let Some(entry) = state.iter_mut().find(|(e, _)| e == email) {
            entry.1 = subscribed;
        } else {
            state.push((email.to_string(), subscribed));
        }
    }
    state
        .into_iter()
        .filter(|(_, subscribed)| *subscribed)
        .map(|(email, _)| email)
        .collect()
}

/// Validação conservadora de e-mail: um `@`, domínio com ponto e TLD de
/// letras, sem espaços nem controles. Devolve normalizado (minúsculas).
pub fn validar_email(raw: &str) -> Option<String> {
    let email = raw.trim().to_lowercase();
    if email.len() < 3 || email.len() > 254 {
        return None;
    }
    if email.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return None;
    }
    let (local, domain) = email.split_once('@')?;
    if domain.contains('@') || local.is_empty() || local.len() > 64 {
        return None;
    }
    if local.starts_with('.') || local.ends_with('.') || local.contains("..") {
        return None;
    }
    if !local
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || ".!#$%&'*+/=?^_`{|}~-".contains(c))
    {
        return None;
    }
    let labels: Vec<&str> = domain.split('.').collect();
    if labels.len() < 2 {
        return None;
    }
    for label in &labels {
        if label.is_empty()
            || label.len() > 63
            || label.starts_with('-')
            || label.ends_with('-')
            || !label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        {
            return None;
        }
    }
    let tld = labels[labels.len() - 1];
    if tld.len() < 2 || !tld.chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    Some(email)
}

pub fn parse_form(body: &[u8]) -> HashMap<String, String> {
    String::from_utf8_lossy(body)
        .split('&')
        .filter(|pair| !pair.is_empty())
        .filter_map(|pair| {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            Some((url_decode(key), url_decode(value)))
        })
        .collect()
}

pub fn consentiu(form: &HashMap<String, String>) -> bool {
    matches!(
        form.get("consentimento").map(|v| v.trim().to_lowercase()).as_deref(),
        Some("sim" | "on" | "true" | "yes" | "si" | "sí" | "1")
    )
}

/// Comparação de token em tempo constante (sem vazar pelo tempo de resposta).
pub fn token_ok(expected: &str, provided: Option<&str>) -> bool {
    let Some(provided) = provided else { return false };
    if expected.is_empty() || provided.len() != expected.len() {
        return false;
    }
    expected
        .bytes()
        .zip(provided.bytes())
        .fold(0u8, |acc, (a, b)| acc | (a ^ b))
        == 0
}

// ---------- página PT/EN/ES / page PT/EN/ES ----------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Pt,
    En,
    Es,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::Pt => "pt",
            Lang::En => "en",
            Lang::Es => "es",
        }
    }
}

pub fn lang_of(req: &Request) -> Lang {
    if let Some(lang) = req.query_params().get("lang") {
        match lang.to_lowercase().as_str() {
            "pt" | "pt-br" => return Lang::Pt,
            "en" => return Lang::En,
            "es" => return Lang::Es,
            _ => {}
        }
    }
    if let Some(accept) = req.header("accept-language") {
        for part in accept.split(',') {
            let tag = part.split(';').next().unwrap_or("").trim().to_lowercase();
            if tag.starts_with("pt") {
                return Lang::Pt;
            }
            if tag.starts_with("es") {
                return Lang::Es;
            }
            if tag.starts_with("en") {
                return Lang::En;
            }
        }
    }
    Lang::Pt
}

struct Texts {
    title: &'static str,
    intro: &'static str,
    purpose: &'static str,
    email_label: &'static str,
    consent: &'static str,
    subscribe: &'static str,
    privacy: &'static str,
    unsubscribe_title: &'static str,
    unsubscribe_intro: &'static str,
    unsubscribe: &'static str,
    back: &'static str,
    ok_subscribe: &'static str,
    ok_unsubscribe: &'static str,
    err_email: &'static str,
    err_consent: &'static str,
    err_rate: &'static str,
    err_store: &'static str,
    link_label: &'static str,
}

fn texts(lang: Lang) -> Texts {
    match lang {
        Lang::Pt => Texts {
            title: "Atualizações do VerticeLab",
            intro: "Deixe seu e-mail para receber novidades do VerticeLab: novas versões, a demo pública e o rumo do projeto. Sem spam e sem vender seu e-mail para ninguém.",
            purpose: "Finalidade: enviar novidades do VerticeLab para o e-mail informado. Nada além disso.",
            email_label: "Seu e-mail",
            consent: "Concordo em receber novidades do VerticeLab neste e-mail. Posso descadastrar quando quiser, nesta mesma página.",
            subscribe: "Quero receber novidades",
            privacy: "O que guardamos: somente o e-mail digitado, o IP, a data/hora, o tipo (inscrição ou descadastro) e o consentimento. Ao acessar a demo, guardamos também só IP e data/hora do acesso (no máximo um registro por IP por hora). Nunca guardamos senha. Esses registros ficam fora do reset da demo (a demo volta ao estado inicial a cada 3 dias; sua inscrição não é apagada nesse reset) e só o dono do projeto tem acesso a eles.",
            unsubscribe_title: "Descadastrar",
            unsubscribe_intro: "Não quer mais receber? Informe o mesmo e-mail e pronto: o descadastro vale na hora.",
            unsubscribe: "Descadastrar meu e-mail",
            back: "Voltar para a demo",
            ok_subscribe: "Pronto, inscrição registrada. Obrigado pelo interesse no VerticeLab!",
            ok_unsubscribe: "Pronto, descadastro registrado. Você não receberá mais novidades neste e-mail.",
            err_email: "Confira o e-mail digitado: ele não parece válido.",
            err_consent: "Para inscrever, marque a caixa de consentimento.",
            err_rate: "Muitas tentativas em pouco tempo; aguarde um pouco e tente de novo.",
            err_store: "Não foi possível registrar agora; tente de novo em instantes.",
            link_label: "Receber novidades do VerticeLab",
        },
        Lang::En => Texts {
            title: "VerticeLab updates",
            intro: "Leave your e-mail to get VerticeLab news: new releases, the public demo and where the project is heading. No spam, and your e-mail is never sold.",
            purpose: "Purpose: send VerticeLab news to the e-mail you provide. Nothing else.",
            email_label: "Your e-mail",
            consent: "I agree to receive VerticeLab news at this e-mail. I can unsubscribe at any time on this same page.",
            subscribe: "Send me updates",
            privacy: "What we store: only the typed e-mail, the IP, the date/time, the kind (subscribe or unsubscribe) and the consent. When you visit the demo we also store only the access IP and date/time (at most one record per IP per hour). We never store passwords. These records survive the demo reset (the demo returns to its initial state every 3 days; your subscription is not wiped by that reset) and only the project owner can read them.",
            unsubscribe_title: "Unsubscribe",
            unsubscribe_intro: "No longer want updates? Enter the same e-mail and that is it: unsubscribing takes effect immediately.",
            unsubscribe: "Unsubscribe my e-mail",
            back: "Back to the demo",
            ok_subscribe: "Done, subscription recorded. Thanks for your interest in VerticeLab!",
            ok_unsubscribe: "Done, unsubscribe recorded. You will not receive more news at this e-mail.",
            err_email: "Please check the e-mail you typed: it does not look valid.",
            err_consent: "To subscribe, tick the consent box.",
            err_rate: "Too many attempts in a short time; wait a bit and try again.",
            err_store: "Could not record it right now; please try again shortly.",
            link_label: "Get VerticeLab updates",
        },
        Lang::Es => Texts {
            title: "Novedades de VerticeLab",
            intro: "Deja tu correo para recibir novedades de VerticeLab: nuevas versiones, la demo pública y el rumbo del proyecto. Sin spam y sin vender tu correo a nadie.",
            purpose: "Finalidad: enviar novedades de VerticeLab al correo indicado. Nada más.",
            email_label: "Tu correo",
            consent: "Acepto recibir novedades de VerticeLab en este correo. Puedo cancelar la suscripción cuando quiera, en esta misma página.",
            subscribe: "Quiero recibir novedades",
            privacy: "Lo que guardamos: solamente el correo escrito, la IP, la fecha/hora, el tipo (suscripción o cancelación) y el consentimiento. Al visitar la demo guardamos también solo la IP y la fecha/hora del acceso (como máximo un registro por IP por hora). Nunca guardamos contraseñas. Estos registros sobreviven al reinicio de la demo (la demo vuelve a su estado inicial cada 3 días; tu suscripción no se borra en ese reinicio) y solo el dueño del proyecto puede leerlos.",
            unsubscribe_title: "Cancelar suscripción",
            unsubscribe_intro: "¿Ya no quieres recibir novedades? Escribe el mismo correo y listo: la cancelación vale al instante.",
            unsubscribe: "Cancelar mi suscripción",
            back: "Volver a la demo",
            ok_subscribe: "Listo, suscripción registrada. ¡Gracias por tu interés en VerticeLab!",
            ok_unsubscribe: "Listo, cancelación registrada. Ya no recibirás novedades en este correo.",
            err_email: "Revisa el correo escrito: no parece válido.",
            err_consent: "Para suscribirte, marca la casilla de consentimiento.",
            err_rate: "Demasiados intentos en poco tiempo; espera un poco e inténtalo de nuevo.",
            err_store: "No se pudo registrar ahora; inténtalo de nuevo en unos instantes.",
            link_label: "Recibir novedades de VerticeLab",
        },
    }
}

pub fn link_label(lang: Lang) -> &'static str {
    texts(lang).link_label
}

pub enum Message {
    OkSubscribe,
    OkUnsubscribe,
    ErrEmail,
    ErrConsent,
    ErrRate,
    ErrStore,
}

pub fn pagina(lang: Lang, message: Option<Message>) -> Response {
    let t = texts(lang);
    let banner = match &message {
        Some(Message::OkSubscribe) => format!("<p class=\"ok\" role=\"status\">{}</p>", t.ok_subscribe),
        Some(Message::OkUnsubscribe) => {
            format!("<p class=\"ok\" role=\"status\">{}</p>", t.ok_unsubscribe)
        }
        Some(Message::ErrEmail) => format!("<p class=\"err\" role=\"alert\">{}</p>", t.err_email),
        Some(Message::ErrConsent) => {
            format!("<p class=\"err\" role=\"alert\">{}</p>", t.err_consent)
        }
        Some(Message::ErrRate) => format!("<p class=\"err\" role=\"alert\">{}</p>", t.err_rate),
        Some(Message::ErrStore) => format!("<p class=\"err\" role=\"alert\">{}</p>", t.err_store),
        None => String::new(),
    };
    let code = lang.code();
    let html = format!(
        r#"<!DOCTYPE html>
<html lang="{code}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="robots" content="noindex, nofollow">
<title>{title} · VerticeLab</title>
<style>
body{{font-family:system-ui,sans-serif;background:#101418;color:#e8edf2;margin:0;padding:24px 16px}}
main{{max-width:560px;margin:0 auto}}
h1{{font-size:26px}} h2{{font-size:20px;margin-top:36px}}
p{{line-height:1.55;color:#c6d0da}}
form{{display:grid;gap:12px;margin:16px 0}}
label{{display:grid;gap:6px}}
input[type=email]{{padding:12px;border-radius:8px;border:1px solid #3a4654;background:#171d24;color:#e8edf2;font-size:16px}}
.consent{{display:flex;gap:10px;align-items:flex-start;line-height:1.45}}
.consent input{{margin-top:4px;width:18px;height:18px;flex:none}}
button{{padding:12px;border:0;border-radius:8px;background:#c0392b;color:#fff;font-size:16px;cursor:pointer}}
button.secondary{{background:#2a3441}}
.ok{{background:#17351f;border:1px solid #2e7d4f;padding:12px;border-radius:8px;color:#c9f2d8}}
.err{{background:#3a1a1a;border:1px solid #a33;padding:12px;border-radius:8px;color:#ffd7d7}}
.langs a,.back{{color:#7fc4ff}}
.hp{{position:absolute;left:-9999px;top:-9999px}}
</style>
</head>
<body>
<main>
<p class="langs"><a href="/inscricao?lang=pt">Português</a> · <a href="/inscricao?lang=en">English</a> · <a href="/inscricao?lang=es">Español</a></p>
<h1>{title}</h1>
{banner}
<p>{intro}</p>
<p><strong>{purpose}</strong></p>
<form method="post" action="/inscricao?lang={code}">
<label>{email_label}
<input type="email" name="email" required maxlength="254" autocomplete="email" placeholder="voce@exemplo.com">
</label>
<label class="consent"><input type="checkbox" name="consentimento" value="sim" required> <span>{consent}</span></label>
<label class="hp" aria-hidden="true">Site<input type="text" name="site" tabindex="-1" autocomplete="off"></label>
<button type="submit">{subscribe}</button>
</form>
<p>{privacy}</p>
<h2>{unsubscribe_title}</h2>
<p>{unsubscribe_intro}</p>
<form method="post" action="/inscricao/descadastro?lang={code}">
<label>{email_label}
<input type="email" name="email" required maxlength="254" autocomplete="email" placeholder="voce@exemplo.com">
</label>
<label class="hp" aria-hidden="true">Site<input type="text" name="site" tabindex="-1" autocomplete="off"></label>
<button type="submit" class="secondary">{unsubscribe}</button>
</form>
<p><a class="back" href="/">&larr; {back}</a> · demo / demo1234</p>
</main>
</body>
</html>"#,
        title = t.title,
        intro = t.intro,
        purpose = t.purpose,
        email_label = t.email_label,
        consent = t.consent,
        subscribe = t.subscribe,
        privacy = t.privacy,
        unsubscribe_title = t.unsubscribe_title,
        unsubscribe_intro = t.unsubscribe_intro,
        unsubscribe = t.unsubscribe,
        back = t.back,
    );
    let status = match message {
        Some(Message::ErrEmail | Message::ErrConsent) => 400,
        Some(Message::ErrRate) => 429,
        Some(Message::ErrStore) => 500,
        _ => 200,
    };
    Response {
        status,
        headers: vec![
            ("Content-Type".into(), "text/html; charset=utf-8".into()),
            ("Cache-Control".into(), "no-store".into()),
            ("X-Robots-Tag".into(), "noindex, nofollow".into()),
        ],
        body: html.into_bytes(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_store(name: &str) -> (Store, PathBuf) {
        let dir = std::env::temp_dir().join(format!(
            "verticelab-demo-inscricao-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        (Store::new(dir.clone()), dir)
    }

    #[test]
    fn valida_email() {
        assert_eq!(
            validar_email("  Pessoa@Exemplo.COM.br "),
            Some("pessoa@exemplo.com.br".to_string())
        );
        assert_eq!(validar_email("a+b@exemplo.com"), Some("a+b@exemplo.com".into()));
        for invalid in [
            "",
            "sem-arroba.com",
            "a@b",
            "a@b.c",
            "a b@exemplo.com",
            "a@@exemplo.com",
            ".a@exemplo.com",
            "a.@exemplo.com",
            "a..b@exemplo.com",
            "a@-exemplo.com",
            "a@exemplo-.com",
            "a@exemplo..com",
            "a@exemplo.com\nBcc: x@y.com",
        ] {
            assert_eq!(validar_email(invalid), None, "{invalid:?}");
        }
    }

    #[test]
    fn consentimento_explicito() {
        assert!(consentiu(&parse_form(b"email=a%40b.com&consentimento=sim")));
        assert!(consentiu(&parse_form(b"consentimento=on")));
        assert!(!consentiu(&parse_form(b"email=a%40b.com")));
        assert!(!consentiu(&parse_form(b"consentimento=nao")));
        assert!(!consentiu(&parse_form(b"")));
    }

    #[test]
    fn persiste_eventos_e_descadastro() {
        let (store, dir) = temp_store("eventos");
        store
            .registrar_evento("inscricao", "a@exemplo.com", "203.0.113.7", true, 1_700_000_000)
            .unwrap();
        store
            .registrar_evento("inscricao", "b@exemplo.com", "203.0.113.8", true, 1_700_000_100)
            .unwrap();
        store
            .registrar_evento("descadastro", "a@exemplo.com", "203.0.113.7", false, 1_700_000_200)
            .unwrap();

        // Relê do disco, como depois de um restart/reset da demo.
        let reopened = Store::new(dir.clone());
        let eventos = reopened.eventos();
        assert_eq!(eventos.len(), 3);
        assert_eq!(eventos[0]["email"], "a@exemplo.com");
        assert_eq!(eventos[0]["ip"], "203.0.113.7");
        assert_eq!(eventos[0]["ts"], 1_700_000_000);
        assert_eq!(eventos[0]["tipo"], "inscricao");
        assert_eq!(eventos[0]["consentimento"], true);
        // Só os cinco campos combinados, nada além.
        assert_eq!(eventos[0].as_object().unwrap().len(), 5);
        assert_eq!(ativos(&eventos), vec!["b@exemplo.com".to_string()]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn acesso_dedupe_por_ip_e_hora() {
        let (store, dir) = temp_store("acesso");
        assert!(store.registrar_acesso("203.0.113.7", 1_000_000));
        assert!(!store.registrar_acesso("203.0.113.7", 1_000_100));
        assert!(store.registrar_acesso("203.0.113.8", 1_000_100));
        assert!(store.registrar_acesso("203.0.113.7", 1_000_000 + ACCESS_DEDUPE_SECS));
        let acessos = store.acessos();
        assert_eq!(acessos.len(), 3);
        assert_eq!(acessos[0].as_object().unwrap().len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn token_admin() {
        assert!(token_ok("segredo-longo", Some("segredo-longo")));
        assert!(!token_ok("segredo-longo", Some("segredo-longx")));
        assert!(!token_ok("segredo-longo", Some("curto")));
        assert!(!token_ok("segredo-longo", None));
        assert!(!token_ok("", Some("")));
    }

    #[test]
    fn pagina_nos_tres_idiomas() {
        for (lang, needle) in [
            (Lang::Pt, "Quero receber novidades"),
            (Lang::En, "Send me updates"),
            (Lang::Es, "Quiero recibir novedades"),
        ] {
            let resp = pagina(lang, None);
            assert_eq!(resp.status, 200);
            let body = String::from_utf8(resp.body).unwrap();
            assert!(body.contains(needle), "{lang:?}");
            assert!(body.contains("/inscricao/descadastro"));
            assert!(body.contains("demo1234"));
        }
        assert_eq!(pagina(Lang::Pt, Some(Message::ErrConsent)).status, 400);
    }
}
