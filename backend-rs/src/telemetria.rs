//! Telemetria opt-in anônima: só envia se o administrador aceitar.
//!
//! Opt-in anonymous telemetry: only sends if the admin accepts.
//!
//! Desenho (decisão do dono, 2027-01-02): pergunta curta e discreta no
//! setup/primeiro acesso, detalhe recolhido em "o que é enviado". Aceitou,
//! envia 1x/dia um payload mínimo e exato — ID aleatório da instalação,
//! versão, sistema e arquitetura — para o endpoint do dono no gateway da
//! demo (`POST https://demo.hadestech.com.br/telemetria`). Nada mais: sem
//! nome de apps, sem hostname, sem domínio, sem dado pessoal. Recusou,
//! nunca envia e não pergunta de novo; "agora não" adia por 60 dias.
//! Desligável em Configurações; ao desligar, o ID é apagado.
//!
//! Design (owner decision, 2027-01-02): a short, subtle question during
//! setup/first access, details collapsed under "what is sent". If accepted,
//! sends once a day a minimal, exact payload — random install ID, version,
//! OS and architecture — to the owner's endpoint on the demo gateway
//! (`POST https://demo.hadestech.com.br/telemetria`). Nothing else: no app
//! names, no hostname, no domain, no personal data. If declined, never
//! sends and never asks again; "not now" snoozes for 60 days. Can be turned
//! off in Settings; turning it off deletes the ID.
//!
//! Kill switch para quem empacota/distribui: `VERTICELAB_TELEMETRIA_DESLIGADA=1`
//! desliga pergunta e envio (a demo pública usa isso). O destino pode ser
//! trocado com `VERTICELAB_TELEMETRIA_URL` (testes e auto-hospedagem).
//!
//! Kill switch for packagers: `VERTICELAB_TELEMETRIA_DESLIGADA=1` disables
//! both the question and sending (the public demo uses it). The destination
//! can be changed with `VERTICELAB_TELEMETRIA_URL` (tests and self-hosting).

use crate::{auth::SessionUser, err, release_notes, AppState};
use axum::{
    extract::{Extension, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs,
    path::PathBuf,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

pub const URL_PADRAO: &str = "https://demo.hadestech.com.br/telemetria";
const INTERVALO_ENVIO: i64 = 24 * 60 * 60;
const ADIAR_SEGUNDOS: i64 = 60 * 24 * 60 * 60;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Estado {
    /// "nao_perguntado" | "aceito" | "recusado"
    #[serde(default = "nao_perguntado")]
    pub estado: String,
    /// ID aleatório da instalação; só existe depois do aceite.
    /// Random install ID; only exists after acceptance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ultimo_envio: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adiado_ate: Option<i64>,
}

fn nao_perguntado() -> String {
    "nao_perguntado".into()
}

fn arquivo() -> PathBuf {
    let dir = std::env::var("VERTICELAB_DATA_DIR").unwrap_or_else(|_| "/var/lib/verticelab".into());
    PathBuf::from(dir).join("telemetria.json")
}

pub fn desligada_por_ambiente() -> bool {
    std::env::var("VERTICELAB_TELEMETRIA_DESLIGADA").is_ok_and(|v| v == "1")
}

fn url_destino() -> String {
    std::env::var("VERTICELAB_TELEMETRIA_URL")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| URL_PADRAO.into())
}

fn agora() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn ler() -> Estado {
    ler_de(&arquivo())
}

fn ler_de(caminho: &PathBuf) -> Estado {
    fs::read_to_string(caminho)
        .ok()
        .and_then(|texto| serde_json::from_str(&texto).ok())
        .unwrap_or_else(|| Estado {
            estado: nao_perguntado(),
            ..Default::default()
        })
}

fn gravar(estado: &Estado) -> Result<(), String> {
    gravar_em(&arquivo(), estado)
}

fn gravar_em(caminho: &PathBuf, estado: &Estado) -> Result<(), String> {
    if let Some(pai) = caminho.parent() {
        fs::create_dir_all(pai).map_err(|e| e.to_string())?;
    }
    let texto = serde_json::to_string_pretty(estado).map_err(|e| e.to_string())?;
    // Grava ao lado e renomeia: nunca fica arquivo pela metade.
    // Write beside and rename: never a half-written file.
    let temporario = caminho.with_extension("json.tmp");
    fs::write(&temporario, texto).map_err(|e| e.to_string())?;
    fs::rename(&temporario, caminho).map_err(|e| e.to_string())
}

/// ID aleatório de 128 bits em hexadecimal (32 caracteres). Não deriva de
/// nada da máquina: é sorteado no aceite e apagado ao desligar.
/// Random 128-bit ID as hex (32 chars). Derived from nothing on the
/// machine: drawn on acceptance and deleted when turned off.
fn novo_id() -> String {
    let mut bytes = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Aplica a decisão do administrador. Devolve o estado novo.
/// Applies the admin decision. Returns the new state.
pub fn decidir(atual: Estado, acao: &str, agora: i64) -> Result<Estado, String> {
    match acao {
        "aceitar" => Ok(Estado {
            estado: "aceito".into(),
            id: Some(atual.id.filter(|id| !id.is_empty()).unwrap_or_else(novo_id)),
            ultimo_envio: atual.ultimo_envio,
            adiado_ate: None,
        }),
        // Recusar/desligar apaga o ID: se um dia religar, nasce outro.
        // Declining/turning off deletes the ID: re-enabling draws a new one.
        "recusar" => Ok(Estado {
            estado: "recusado".into(),
            id: None,
            ultimo_envio: None,
            adiado_ate: None,
        }),
        "adiar" => Ok(Estado {
            estado: "nao_perguntado".into(),
            id: None,
            ultimo_envio: None,
            adiado_ate: Some(agora + ADIAR_SEGUNDOS),
        }),
        _ => Err("acao inválida".into()),
    }
}

/// Deve perguntar agora? Só se nunca decidiu e o adiamento já passou.
/// Should we ask now? Only if undecided and the snooze has expired.
pub fn deve_perguntar(estado: &Estado, agora: i64) -> bool {
    estado.estado == "nao_perguntado"
        && estado.adiado_ate.is_none_or(|ate| agora >= ate)
}

/// Deve enviar agora? Só com aceite, ID presente e 24h desde o último.
/// Should we send now? Only when accepted, with an ID, 24h after the last.
pub fn deve_enviar(estado: &Estado, agora: i64) -> bool {
    estado.estado == "aceito"
        && estado.id.as_deref().is_some_and(|id| !id.is_empty())
        && estado
            .ultimo_envio
            .is_none_or(|ultimo| agora - ultimo >= INTERVALO_ENVIO)
}

/// O payload exato que sai daqui. Quatro campos, nenhum a mais — o teste
/// abaixo trava isso. / The exact payload that leaves. Four fields, no
/// more — the test below locks this in.
pub fn montar_payload(id: &str, versao: &str, sistema: &str, arquitetura: &str) -> Value {
    json!({
        "id": id,
        "versao": versao,
        "sistema": sistema,
        "arquitetura": arquitetura,
    })
}

fn payload_atual(estado: &Estado) -> Option<Value> {
    let id = estado.id.as_deref().filter(|id| !id.is_empty())?;
    Some(montar_payload(
        id,
        &release_notes::app_version(),
        std::env::consts::OS,
        std::env::consts::ARCH,
    ))
}

/// Um ciclo do laço: envia se deve, grava o instante só em caso de sucesso.
/// Falha de rede não grava nada e o próximo ciclo (1h) tenta de novo.
/// One loop tick: sends if due, records the time only on success. A network
/// failure records nothing and the next tick (1h) retries.
pub async fn talvez_enviar(http: &reqwest::Client, url: &str, caminho: &PathBuf) -> bool {
    if desligada_por_ambiente() {
        return false;
    }
    let mut estado = ler_de(caminho);
    if !deve_enviar(&estado, agora()) {
        return false;
    }
    let Some(payload) = payload_atual(&estado) else {
        return false;
    };
    let resposta = http
        .post(url)
        .timeout(Duration::from_secs(10))
        .json(&payload)
        .send()
        .await;
    match resposta {
        Ok(r) if r.status().is_success() => {
            estado.ultimo_envio = Some(agora());
            let _ = gravar_em(caminho, &estado);
            true
        }
        _ => false,
    }
}

/// Laço diário: acorda de hora em hora e só envia quando deve.
/// Daily loop: wakes hourly and only sends when due.
pub fn inicia_laco(http: reqwest::Client) {
    if desligada_por_ambiente() {
        return;
    }
    tokio::spawn(async move {
        // Espera curta na subida para não disputar com o boot do painel.
        tokio::time::sleep(Duration::from_secs(60)).await;
        loop {
            talvez_enviar(&http, &url_destino(), &arquivo()).await;
            tokio::time::sleep(Duration::from_secs(3600)).await;
        }
    });
}

fn visao(estado: &Estado) -> Value {
    let desligada = desligada_por_ambiente();
    json!({
        "estado": if desligada { "desligada" } else { &estado.estado },
        "ligado": !desligada && estado.estado == "aceito",
        "perguntar": !desligada && deve_perguntar(estado, agora()),
        "ultimo_envio": estado.ultimo_envio,
        // O que seria enviado, para a tela mostrar sem inventar:
        // What would be sent, so the UI shows it without inventing:
        "versao": release_notes::app_version(),
        "sistema": std::env::consts::OS,
        "arquitetura": std::env::consts::ARCH,
    })
}

fn so_admin(user: &SessionUser) -> Option<Response> {
    if user.is_admin {
        None
    } else {
        Some(err(StatusCode::FORBIDDEN, "Só administradores podem fazer isto."))
    }
}

/// GET /api/telemetria — estado atual (só administrador, sem o ID).
/// GET /api/telemetria — current state (admin only, without the ID).
pub async fn ler_estado(Extension(user): Extension<SessionUser>) -> Response {
    if let Some(resp) = so_admin(&user) {
        return resp;
    }
    Json(visao(&ler())).into_response()
}

#[derive(Deserialize)]
pub struct Decisao {
    acao: String,
}

/// PUT /api/telemetria — {acao: "aceitar"|"recusar"|"adiar"} (só administrador).
/// PUT /api/telemetria — {acao: "aceitar"|"recusar"|"adiar"} (admin only).
pub async fn decidir_estado(
    State(st): State<AppState>,
    Extension(user): Extension<SessionUser>,
    Json(decisao): Json<Decisao>,
) -> Response {
    if let Some(resp) = so_admin(&user) {
        return resp;
    }
    if desligada_por_ambiente() {
        return Json(visao(&ler())).into_response();
    }
    let novo = match decidir(ler(), &decisao.acao, agora()) {
        Ok(estado) => estado,
        Err(motivo) => return err(StatusCode::BAD_REQUEST, motivo),
    };
    if let Err(motivo) = gravar(&novo) {
        return err(StatusCode::INTERNAL_SERVER_ERROR, motivo);
    }
    // Aceitou: o primeiro envio sai já, sem esperar o laço de hora em hora.
    // Accepted: the first send goes out now, without waiting for the loop.
    if novo.estado == "aceito" {
        let http = st.http.clone();
        tokio::spawn(async move {
            talvez_enviar(&http, &url_destino(), &arquivo()).await;
        });
    }
    Json(visao(&novo)).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn estado(nome: &str) -> Estado {
        Estado {
            estado: nome.into(),
            ..Default::default()
        }
    }

    #[test]
    fn payload_e_minimo_e_exato() {
        let payload = montar_payload("abc123", "4.25.0", "linux", "x86_64");
        assert_eq!(
            payload,
            json!({"id": "abc123", "versao": "4.25.0", "sistema": "linux", "arquitetura": "x86_64"})
        );
        assert_eq!(payload.as_object().unwrap().len(), 4);
    }

    #[test]
    fn sem_optin_nunca_envia() {
        let agora = 1_800_000_000;
        assert!(!deve_enviar(&estado("nao_perguntado"), agora));
        assert!(!deve_enviar(&estado("recusado"), agora));
        // Aceito sem ID também não envia (estado inconsistente).
        assert!(!deve_enviar(&estado("aceito"), agora));
    }

    #[test]
    fn com_optin_envia_uma_vez_por_dia() {
        let agora = 1_800_000_000;
        let mut e = decidir(estado("nao_perguntado"), "aceitar", agora).unwrap();
        assert!(deve_enviar(&e, agora));
        e.ultimo_envio = Some(agora);
        assert!(!deve_enviar(&e, agora + 3600));
        assert!(!deve_enviar(&e, agora + INTERVALO_ENVIO - 1));
        assert!(deve_enviar(&e, agora + INTERVALO_ENVIO));
    }

    #[test]
    fn desligar_para_e_apaga_o_id() {
        let agora = 1_800_000_000;
        let aceito = decidir(estado("nao_perguntado"), "aceitar", agora).unwrap();
        let id = aceito.id.clone().unwrap();
        assert_eq!(id.len(), 32);
        assert!(id.chars().all(|c| c.is_ascii_hexdigit()));
        let desligado = decidir(aceito, "recusar", agora).unwrap();
        assert_eq!(desligado.estado, "recusado");
        assert!(desligado.id.is_none());
        assert!(!deve_enviar(&desligado, agora + INTERVALO_ENVIO * 365));
        assert!(!deve_perguntar(&desligado, agora + INTERVALO_ENVIO * 365));
        // Religar sorteia outro ID.
        let religado = decidir(desligado, "aceitar", agora).unwrap();
        assert_ne!(religado.id.unwrap(), id);
    }

    #[test]
    fn adiar_nao_pergunta_de_novo_toda_hora() {
        let agora = 1_800_000_000;
        assert!(deve_perguntar(&estado("nao_perguntado"), agora));
        let adiado = decidir(estado("nao_perguntado"), "adiar", agora).unwrap();
        assert!(!deve_perguntar(&adiado, agora + 3600));
        assert!(!deve_enviar(&adiado, agora + ADIAR_SEGUNDOS));
        assert!(deve_perguntar(&adiado, agora + ADIAR_SEGUNDOS));
    }

    /// Servidor HTTP mínimo que conta pedidos e guarda o corpo.
    /// Minimal HTTP server that counts requests and keeps the body.
    async fn servidor_contador() -> (String, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let corpos = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let registro = corpos.clone();
        tokio::spawn(async move {
            loop {
                let Ok((mut socket, _)) = listener.accept().await else { break };
                let registro = registro.clone();
                tokio::spawn(async move {
                    use tokio::io::{AsyncReadExt, AsyncWriteExt};
                    let mut buf = vec![0u8; 8192];
                    let n = socket.read(&mut buf).await.unwrap_or(0);
                    let texto = String::from_utf8_lossy(&buf[..n]).to_string();
                    let corpo = texto.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
                    registro.lock().unwrap().push(corpo);
                    let _ = socket
                        .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\n\r\n{}")
                        .await;
                });
            }
        });
        (format!("http://{addr}/telemetria"), corpos)
    }

    #[tokio::test]
    async fn ciclo_sem_optin_zero_envio_com_optin_um_exato() {
        let dir = std::env::temp_dir().join(format!("vl-telemetria-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let caminho = dir.join("telemetria.json");
        let (url, corpos) = servidor_contador().await;
        let http = reqwest::Client::new();

        // Sem arquivo (nunca perguntado): zero pedidos.
        assert!(!talvez_enviar(&http, &url, &caminho).await);
        // Recusado: zero pedidos.
        gravar_em(&caminho, &decidir(estado("nao_perguntado"), "recusar", agora()).unwrap()).unwrap();
        assert!(!talvez_enviar(&http, &url, &caminho).await);
        assert!(corpos.lock().unwrap().is_empty());

        // Aceito: exatamente um pedido, corpo mínimo exato.
        let aceito = decidir(estado("recusado"), "aceitar", agora()).unwrap();
        let id = aceito.id.clone().unwrap();
        gravar_em(&caminho, &aceito).unwrap();
        assert!(talvez_enviar(&http, &url, &caminho).await);
        {
            let corpos = corpos.lock().unwrap();
            assert_eq!(corpos.len(), 1);
            let corpo: Value = serde_json::from_str(&corpos[0]).unwrap();
            assert_eq!(
                corpo,
                montar_payload(&id, &release_notes::app_version(), std::env::consts::OS, std::env::consts::ARCH)
            );
        }
        // De novo no mesmo dia: não repete.
        assert!(!talvez_enviar(&http, &url, &caminho).await);
        assert_eq!(corpos.lock().unwrap().len(), 1);

        // Desligou: para de vez, mesmo passado o dia.
        let mut desligado = decidir(ler_de(&caminho), "recusar", agora()).unwrap();
        desligado.ultimo_envio = Some(0);
        gravar_em(&caminho, &desligado).unwrap();
        assert!(!talvez_enviar(&http, &url, &caminho).await);
        assert_eq!(corpos.lock().unwrap().len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }
}
