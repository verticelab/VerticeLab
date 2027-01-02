//! Gateway público da demo: único serviço exposto ao Traefik.
//! Limita pedidos por IP, bloqueia o que uma conta pública nunca deve fazer
//! (trocar a senha da conta compartilhada, ligar 2FA, recuperar conta, mexer
//! no assistente de instalação, integrações com segredo, terminal) e repassa
//! o resto ao painel, que fica numa rede interna sem saída. Também serve a
//! página de inscrição em atualizações (`/inscricao`, ver `inscricao.rs`),
//! injeta o link dela na página inicial e registra o IP de acesso
//! (só IP + timestamp, dedupe de 1/hora por IP).
//!
//! Public demo gateway: the only service exposed to Traefik.
//! It rate-limits per IP, blocks what a public account must never do
//! (change the shared account password, enable 2FA, recover the account,
//! touch the setup wizard, secret integrations, terminal) and proxies the
//! rest to the panel, which sits on an internal network with no egress. It
//! also serves the update signup page (`/inscricao`, see `inscricao.rs`),
//! injects its link into the home page and records the access IP
//! (IP + timestamp only, deduped to 1/hour per IP).

use crate::http::{self, Request, Response};
use crate::inscricao::{self, Lang, Message, Store};
use crate::telemetria;
use serde_json::json;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Instant;

const BLOCKED_DETAIL: &str =
    "Demo pública: esta ação está desligada para a conta compartilhada. / Public demo: this action is disabled for the shared account.";

/// Widgets que buscam URL no servidor (SSRF) ou guardam segredo: fora da demo.
/// Widgets that fetch a URL server-side (SSRF) or store a secret: not in the demo.
const BLOCKED_WIDGET_KINDS: &[&str] = &[
    "weather", "feed", "minecraft", "trello", "uptime-kuma", "calendar", "github",
    "rates", "vikunja", "image", "qrcode",
];

pub fn blocked(req: &Request) -> bool {
    let path = req.path.as_str();
    let write = matches!(req.method.as_str(), "POST" | "PUT" | "PATCH" | "DELETE");
    if path.starts_with("/ws/") {
        return true;
    }
    if !write {
        return false;
    }
    if path.starts_with("/api/setup/") {
        return true;
    }
    if path == "/api/auth/password"
        || path.starts_with("/api/auth/totp/")
        || path.starts_with("/api/auth/recover/")
    {
        return true;
    }
    if path == "/api/telemetria" {
        return true;
    }
    if path.starts_with("/api/home-integrations") {
        return true;
    }
    if req.method == "POST" && path == "/api/widgets" {
        if let Ok(body) = serde_json::from_slice::<serde_json::Value>(&req.body) {
            if let Some(kind) = body["kind"].as_str() {
                return BLOCKED_WIDGET_KINDS.contains(&kind);
            }
        }
    }
    false
}

struct Bucket {
    tokens: f64,
    updated: Instant,
}

pub struct RateLimiter {
    buckets: Mutex<HashMap<String, Bucket>>,
    capacity: f64,
    refill_per_sec: f64,
}

impl RateLimiter {
    pub fn new(capacity: f64, refill_per_sec: f64) -> Self {
        Self {
            buckets: Mutex::new(HashMap::new()),
            capacity,
            refill_per_sec,
        }
    }

    pub fn allow(&self, key: &str) -> bool {
        let now = Instant::now();
        let mut buckets = self.buckets.lock().unwrap();
        if buckets.len() > 10_000 {
            buckets.retain(|_, b| now.duration_since(b.updated).as_secs() < 600);
        }
        let bucket = buckets.entry(key.to_string()).or_insert(Bucket {
            tokens: self.capacity,
            updated: now,
        });
        let elapsed = now.duration_since(bucket.updated).as_secs_f64();
        bucket.tokens = (bucket.tokens + elapsed * self.refill_per_sec).min(self.capacity);
        bucket.updated = now;
        if bucket.tokens >= 1.0 {
            bucket.tokens -= 1.0;
            true
        } else {
            false
        }
    }
}

pub struct Gateway {
    panel: String,
    general: RateLimiter,
    login: RateLimiter,
    /// Inscrição/descadastro: poucas tentativas por IP por hora.
    signup: RateLimiter,
    store: Store,
    /// Coletor da telemetria anônima opt-in (`POST /telemetria`, sem IP).
    /// Anonymous opt-in telemetry collector (`POST /telemetria`, no IP).
    telemetria: telemetria::Store,
    /// Ping de telemetria: poucas tentativas por IP (só memória).
    telemetria_limite: RateLimiter,
    /// Token dos endpoints admin da demo (`/demo-admin` unificado e
    /// `/inscricao/admin`); `None` = endpoints desligados.
    admin_token: Option<String>,
}

impl Gateway {
    pub fn new(panel: String, store: Store, telemetria: telemetria::Store, admin_token: Option<String>) -> Self {
        Self {
            panel,
            // Painel consulta várias rotas a cada poucos segundos.
            general: RateLimiter::new(240.0, 8.0),
            login: RateLimiter::new(20.0, 20.0 / 60.0),
            signup: RateLimiter::new(5.0, 5.0 / 3600.0),
            telemetria_limite: RateLimiter::new(10.0, 10.0 / 3600.0),
            store,
            telemetria,
            admin_token: admin_token.filter(|token| !token.trim().is_empty()),
        }
    }

    fn client_ip(&self, req: &Request) -> String {
        // Atrás do túnel Cloudflare + Traefik: CF-Connecting-IP é o visitante.
        // Behind the Cloudflare tunnel + Traefik: CF-Connecting-IP is the visitor.
        req.header("cf-connecting-ip")
            .or_else(|| req.header("x-forwarded-for").and_then(|v| v.split(',').next()))
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| req.peer_ip.clone())
    }

    pub fn handle(&self, req: &Request) -> Response {
        if req.path == "/health" {
            return Response::json(200, json!({"status": "ok", "demo": true}));
        }
        let ip = self.client_ip(req);
        if req.path == "/telemetria" {
            // Coletor anônimo opt-in: o IP só limita abuso em memória e
            // nunca é gravado nem repassado ao coletor (nem como acesso).
            // Anonymous opt-in collector: the IP only rate-limits abuse in
            // memory and is never stored nor passed to the collector (not
            // even as an access record).
            if !self.telemetria_limite.allow(&ip) {
                return too_many();
            }
            return telemetria::receber(&self.telemetria, req, crate::host::now_unix() as i64);
        }
        if req.path == "/inscricao"
            || req.path == "/inscricao/descadastro"
            || req.path == "/inscricao/admin"
            || req.path == "/demo-admin"
        {
            return self.handle_inscricao(req, &ip);
        }
        // IP de acesso: só IP + timestamp, dedupe de 1/hora por IP.
        // Nunca o corpo do pedido (senha de login jamais é gravada).
        self.store
            .registrar_acesso(&ip, crate::host::now_unix() as i64);
        if req.method == "POST" && req.path == "/api/auth/login" && !self.login.allow(&ip) {
            return too_many();
        }
        if !self.general.allow(&ip) {
            return too_many();
        }
        if blocked(req) {
            return Response::json(403, json!({"detail": BLOCKED_DETAIL}));
        }
        let target = if req.query.is_empty() {
            req.path.clone()
        } else {
            format!("{}?{}", req.path, req.query)
        };
        let mut headers: Vec<(String, String)> = req
            .headers
            .iter()
            .filter(|(k, _)| {
                !k.eq_ignore_ascii_case("cf-connecting-ip")
                    && !k.eq_ignore_ascii_case("x-forwarded-for")
                    && !k.eq_ignore_ascii_case("x-forwarded-host")
                    && !k.eq_ignore_ascii_case("x-forwarded-proto")
            })
            .cloned()
            .collect();
        headers.push(("X-Forwarded-For".into(), ip));
        headers.push(("X-Forwarded-Proto".into(), "https".into()));
        match http::request(&self.panel, &req.method, &target, &headers, &req.body) {
            Ok(mut resp) => {
                resp.headers
                    .push(("X-Robots-Tag".into(), "noindex, nofollow".into()));
                if req.path.starts_with("/api/") {
                    resp.headers
                        .push(("Cache-Control".into(), "no-store".into()));
                }
                inject_signup_link(req, &mut resp);
                resp
            }
            Err(_) => Response::json(
                502,
                json!({"detail": "A demo está reiniciando; tente de novo em instantes. / The demo is restarting; try again shortly."}),
            ),
        }
    }

    fn handle_inscricao(&self, req: &Request, ip: &str) -> Response {
        let lang = inscricao::lang_of(req);
        if req.path == "/inscricao/admin" || req.path == "/demo-admin" {
            return self.handle_admin(req, ip);
        }
        if req.method == "GET" {
            self.store
                .registrar_acesso(ip, crate::host::now_unix() as i64);
            return inscricao::pagina(lang, None);
        }
        if req.method != "POST" {
            return Response::json(405, json!({"detail": "method not allowed"}));
        }
        if req.body.len() > 8192 {
            return inscricao::pagina(lang, Some(Message::ErrEmail));
        }
        if !self.signup.allow(ip) {
            return inscricao::pagina(lang, Some(Message::ErrRate));
        }
        let form = inscricao::parse_form(&req.body);
        // Honeypot: campo invisível que humano não preenche. Robô recebe
        // um "pronto" e nada é gravado.
        if form.get("site").map(|v| !v.trim().is_empty()).unwrap_or(false) {
            return inscricao::pagina(
                lang,
                Some(if req.path.ends_with("descadastro") {
                    Message::OkUnsubscribe
                } else {
                    Message::OkSubscribe
                }),
            );
        }
        let Some(email) = form.get("email").and_then(|raw| inscricao::validar_email(raw)) else {
            return inscricao::pagina(lang, Some(Message::ErrEmail));
        };
        let now = crate::host::now_unix() as i64;
        if req.path == "/inscricao/descadastro" {
            // Resposta igual exista ou não a inscrição: sem enumerar e-mails.
            return match self.store.registrar_evento("descadastro", &email, ip, false, now) {
                Ok(()) => inscricao::pagina(lang, Some(Message::OkUnsubscribe)),
                Err(_) => inscricao::pagina(lang, Some(Message::ErrStore)),
            };
        }
        if !inscricao::consentiu(&form) {
            return inscricao::pagina(lang, Some(Message::ErrConsent));
        }
        match self.store.registrar_evento("inscricao", &email, ip, true, now) {
            Ok(()) => inscricao::pagina(lang, Some(Message::OkSubscribe)),
            Err(_) => inscricao::pagina(lang, Some(Message::ErrStore)),
        }
    }

    fn handle_admin(&self, req: &Request, ip: &str) -> Response {
        // Sem token no ambiente o endpoint nem existe (404). Com token, só
        // quem apresenta o token no cabeçalho lê; nunca listagem pública.
        let Some(expected) = &self.admin_token else {
            return Response::json(404, json!({"detail": "not found"}));
        };
        if req.method != "GET" {
            return Response::json(405, json!({"detail": "method not allowed"}));
        }
        if !self.login.allow(&format!("admin:{ip}")) {
            return too_many();
        }
        let provided = req
            .header("authorization")
            .and_then(|value| value.strip_prefix("Bearer "))
            .or_else(|| req.header("x-demo-admin-token"));
        if !inscricao::token_ok(expected, provided) {
            return Response::json(401, json!({"detail": "unauthorized"}));
        }
        let eventos = self.store.eventos();
        let ativos = inscricao::ativos(&eventos);
        if req.query_params().get("format").map(String::as_str) == Some("csv") {
            let mut resp = Response::text(200, &format!("{}\n", ativos.join("\n")));
            resp.headers
                .retain(|(k, _)| !k.eq_ignore_ascii_case("content-type"));
            resp.headers
                .push(("Content-Type".into(), "text/csv; charset=utf-8".into()));
            resp.headers.push(("Cache-Control".into(), "no-store".into()));
            return resp;
        }
        let with_iso = |rows: Vec<serde_json::Value>| -> Vec<serde_json::Value> {
            rows.into_iter()
                .map(|mut row| {
                    if let Some(ts) = row["ts"].as_i64() {
                        row["ts_iso"] = json!(crate::host::rfc3339(ts as f64));
                    }
                    row
                })
                .collect()
        };
        // /demo-admin é a leitura administrativa unificada da demo
        // (inscrições + acessos + contagem da telemetria anônima).
        // /inscricao/admin mantém o formato direto.
        let payload = if req.path == "/demo-admin" {
            json!({
                "inscricoes": {
                    "ativos": ativos,
                    "eventos": with_iso(eventos),
                },
                "acessos": with_iso(self.store.acessos()),
                "telemetria": self.telemetria.contagem((crate::host::now_unix() as i64).div_euclid(86_400)),
            })
        } else {
            json!({
                "ativos": ativos,
                "inscricoes": with_iso(eventos),
                "acessos": with_iso(self.store.acessos()),
            })
        };
        let mut resp = Response::json(200, payload);
        resp.headers.push(("Cache-Control".into(), "no-store".into()));
        resp
    }
}

/// Link discreto para `/inscricao` na página inicial (login) da demo, sem
/// tocar no painel: injeta antes de `</body>` só no HTML da raiz.
fn inject_signup_link(req: &Request, resp: &mut Response) {
    if req.method != "GET" || resp.status != 200 {
        return;
    }
    if req.path != "/" && req.path != "/index.html" {
        return;
    }
    let is_html = resp.headers.iter().any(|(k, v)| {
        k.eq_ignore_ascii_case("content-type") && v.to_lowercase().contains("text/html")
    });
    if !is_html {
        return;
    }
    let Ok(body) = std::str::from_utf8(&resp.body) else {
        return;
    };
    if body.contains("/inscricao") {
        return;
    }
    let Some(pos) = body.rfind("</body>") else {
        return;
    };
    let lang = inscricao::lang_of(req);
    let label = inscricao::link_label(lang);
    let link = format!(
        "<a href=\"/inscricao?lang={}\" style=\"position:fixed;right:14px;bottom:14px;z-index:9999;\
         background:#171d24;color:#e8edf2;border:1px solid #3a4654;border-radius:999px;\
         padding:8px 14px;font:14px system-ui,sans-serif;text-decoration:none\">&#9993; {label}</a>",
        lang.code()
    );
    let mut new_body = String::with_capacity(body.len() + link.len());
    new_body.push_str(&body[..pos]);
    new_body.push_str(&link);
    new_body.push_str(&body[pos..]);
    resp.body = new_body.into_bytes();
    // O corpo mudou: o Content-Length do painel não vale mais.
    resp.headers
        .retain(|(k, _)| !k.eq_ignore_ascii_case("content-length"));
    resp.headers.push(("Cache-Control".into(), "no-store".into()));
}

fn too_many() -> Response {
    let mut resp = Response::json(
        429,
        json!({"detail": "Muitos pedidos; aguarde um pouco. / Too many requests; please wait a bit."}),
    );
    resp.headers.push(("Retry-After".into(), "30".into()));
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(method: &str, path: &str, body: &[u8]) -> Request {
        Request {
            method: method.into(),
            path: path.into(),
            query: String::new(),
            headers: Vec::new(),
            body: body.to_vec(),
            peer_ip: "203.0.113.7".into(),
        }
    }

    fn gateway(name: &str, token: Option<&str>) -> (Gateway, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!(
            "verticelab-demo-gateway-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        (
            Gateway::new(
                "127.0.0.1:1".into(),
                Store::new(dir.clone()),
                telemetria::Store::new(dir.clone()),
                token.map(str::to_string),
            ),
            dir,
        )
    }

    #[test]
    fn bloqueia_conta_compartilhada() {
        assert!(blocked(&req("POST", "/api/auth/password", b"")));
        assert!(blocked(&req("POST", "/api/auth/totp/enable", b"")));
        assert!(blocked(&req("POST", "/api/auth/recover/request", b"")));
        assert!(blocked(&req("POST", "/api/setup/account", b"")));
        assert!(blocked(&req("POST", "/api/setup/reset", b"")));
        assert!(blocked(&req("POST", "/api/home-integrations/x/test", b"")));
        assert!(blocked(&req("GET", "/ws/terminal/web", b"")));
        assert!(blocked(&req("POST", "/api/widgets", br#"{"kind":"feed"}"#)));
    }

    #[test]
    fn libera_uso_normal_da_demo() {
        assert!(!blocked(&req("POST", "/api/auth/login", b"")));
        assert!(!blocked(&req("GET", "/api/containers", b"")));
        assert!(!blocked(&req("GET", "/api/setup/status", b"")));
        assert!(!blocked(&req("POST", "/api/widgets", br#"{"kind":"notes"}"#)));
        assert!(!blocked(&req("PUT", "/api/widgets/abc/note", b"")));
    }

    #[test]
    fn limite_por_ip() {
        let limiter = RateLimiter::new(3.0, 0.0);
        assert!(limiter.allow("1.2.3.4"));
        assert!(limiter.allow("1.2.3.4"));
        assert!(limiter.allow("1.2.3.4"));
        assert!(!limiter.allow("1.2.3.4"));
        assert!(limiter.allow("5.6.7.8"));
    }

    #[test]
    fn inscricao_exige_consentimento_e_email_valido() {
        let (gw, dir) = gateway("consentimento", None);
        let sem_consentimento = gw.handle(&req(
            "POST",
            "/inscricao",
            b"email=pessoa%40exemplo.com",
        ));
        assert_eq!(sem_consentimento.status, 400);
        let email_ruim = gw.handle(&req(
            "POST",
            "/inscricao",
            b"email=nao-e-email&consentimento=sim",
        ));
        assert_eq!(email_ruim.status, 400);
        assert!(gw.store.eventos().is_empty());

        let ok = gw.handle(&req(
            "POST",
            "/inscricao",
            b"email=Pessoa%40Exemplo.com&consentimento=sim",
        ));
        assert_eq!(ok.status, 200);
        let eventos = gw.store.eventos();
        assert_eq!(eventos.len(), 1);
        assert_eq!(eventos[0]["email"], "pessoa@exemplo.com");
        assert_eq!(eventos[0]["ip"], "203.0.113.7");
        assert_eq!(eventos[0]["consentimento"], true);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn descadastro_e_admin_protegido() {
        let (gw, dir) = gateway("admin", Some("token-de-teste-longo"));
        assert_eq!(
            gw.handle(&req(
                "POST",
                "/inscricao",
                b"email=a%40exemplo.com&consentimento=sim"
            ))
            .status,
            200
        );
        assert_eq!(
            gw.handle(&req("POST", "/inscricao/descadastro", b"email=a%40exemplo.com"))
                .status,
            200
        );
        // Sem token e com token errado: nada de listagem.
        assert_eq!(gw.handle(&req("GET", "/inscricao/admin", b"")).status, 401);
        let mut errado = req("GET", "/inscricao/admin", b"");
        errado
            .headers
            .push(("Authorization".into(), "Bearer errado-errado-errado".into()));
        assert_eq!(gw.handle(&errado).status, 401);

        let mut certo = req("GET", "/inscricao/admin", b"");
        certo.headers.push((
            "Authorization".into(),
            "Bearer token-de-teste-longo".into(),
        ));
        let resp = gw.handle(&certo);
        assert_eq!(resp.status, 200);
        let body: serde_json::Value = serde_json::from_slice(&resp.body).unwrap();
        assert_eq!(body["ativos"].as_array().unwrap().len(), 0);
        assert_eq!(body["inscricoes"].as_array().unwrap().len(), 2);
        assert_eq!(body["inscricoes"][1]["tipo"], "descadastro");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn admin_desligado_sem_token() {
        let (gw, dir) = gateway("sem-token", None);
        assert_eq!(gw.handle(&req("GET", "/inscricao/admin", b"")).status, 404);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn telemetria_aceita_so_o_minimo_e_nao_registra_acesso() {
        let (gw, dir) = gateway("telemetria", Some("token-de-teste-longo"));
        // Payload fora do combinado: recusado, nada gravado.
        let resp = gw.handle(&req("POST", "/telemetria", br#"{"evento":"boot"}"#));
        assert_eq!(resp.status, 400);
        // Payload mínimo exato: aceito, sem virar registro de acesso/IP.
        let resp = gw.handle(&req(
            "POST",
            "/telemetria",
            br#"{"id":"0123456789abcdef0123456789abcdef","versao":"4.25.0","sistema":"linux","arquitetura":"x86_64"}"#,
        ));
        assert_eq!(resp.status, 200);
        assert!(gw.store.eventos().is_empty());
        assert!(gw.store.acessos().is_empty());
        let dia = (crate::host::now_unix() as i64).div_euclid(86_400);
        assert_eq!(gw.telemetria.contagem(dia)["instalacoes_ativas_7d"], 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn demo_admin_unificado_com_telemetria() {
        let (gw, dir) = gateway("demo-admin", Some("token-de-teste-longo"));
        assert_eq!(gw.handle(&req("GET", "/demo-admin", b"")).status, 401);
        assert_eq!(
            gw.handle(&req(
                "POST",
                "/inscricao",
                b"email=a%40exemplo.com&consentimento=sim"
            ))
            .status,
            200
        );
        let mut certo = req("GET", "/demo-admin", b"");
        certo.headers.push((
            "Authorization".into(),
            "Bearer token-de-teste-longo".into(),
        ));
        let resp = gw.handle(&certo);
        assert_eq!(resp.status, 200);
        let body: serde_json::Value = serde_json::from_slice(&resp.body).unwrap();
        assert_eq!(body["inscricoes"]["ativos"][0], "a@exemplo.com");
        assert_eq!(body["inscricoes"]["eventos"].as_array().unwrap().len(), 1);
        assert!(body["acessos"].is_array());
        assert_eq!(body["telemetria"]["instalacoes_ativas_7d"], 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn injeta_link_na_raiz_sem_quebrar_o_painel() {
        let request = req("GET", "/", b"");
        let mut resp = Response {
            status: 200,
            headers: vec![
                ("Content-Type".into(), "text/html; charset=utf-8".into()),
                ("Content-Length".into(), "39".into()),
            ],
            body: b"<html><body><div id=app></div></body></html>".to_vec(),
        };
        inject_signup_link(&request, &mut resp);
        let body = String::from_utf8(resp.body).unwrap();
        assert!(body.contains("href=\"/inscricao?lang=pt\""));
        assert!(body.contains("Receber novidades"));
        assert!(!resp
            .headers
            .iter()
            .any(|(k, _)| k.eq_ignore_ascii_case("content-length")));

        // Fora da raiz, nada é injetado.
        let api = req("GET", "/api/health", b"");
        let mut resp2 = Response {
            status: 200,
            headers: vec![("Content-Type".into(), "text/html".into())],
            body: b"<html><body></body></html>".to_vec(),
        };
        inject_signup_link(&api, &mut resp2);
        assert!(!String::from_utf8(resp2.body).unwrap().contains("/inscricao"));
    }

    #[test]
    fn idioma_da_pagina_por_query_e_accept_language() {
        let mut request = req("GET", "/inscricao", b"");
        request.query = "lang=es".into();
        assert_eq!(inscricao::lang_of(&request), Lang::Es);
        let mut request = req("GET", "/inscricao", b"");
        request
            .headers
            .push(("Accept-Language".into(), "en-US,en;q=0.9".into()));
        assert_eq!(inscricao::lang_of(&request), Lang::En);
    }
}
