//! Coletor da telemetria opt-in anônima, no gateway da demo.
//!
//! Anonymous opt-in telemetry collector, on the demo gateway.
//!
//! Recebe `POST /telemetria` das instalações que aceitaram enviar
//! estatísticas anônimas: só ID aleatório da instalação, versão, sistema e
//! arquitetura, 1x/dia. O IP de quem envia NÃO é gravado — nem recebido por
//! este módulo: a função de registro nem tem parâmetro para ele, e a tabela
//! não tem coluna para isso (teste trava os dois). Sem nome de apps, sem
//! hostname, sem domínio, sem dado pessoal.
//!
//! Receives `POST /telemetria` from installs that accepted sending anonymous
//! statistics: only a random install ID, version, OS and architecture, once
//! a day. The sender's IP is NOT stored — not even received by this module:
//! the record function has no parameter for it and the table has no column
//! for it (tests lock both). No app names, hostname, domain or personal data.
//!
//! A contagem (instalações ativas: IDs distintos em 7/30 dias) sai só no
//! `/demo-admin`, junto das inscrições, com o mesmo token de ambiente.
//! The count (active installs: distinct IDs in 7/30 days) is only exposed
//! on `/demo-admin`, next to the signups, with the same environment token.

use crate::http::{Request, Response};
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Mutex;

pub struct Store {
    db: Mutex<Connection>,
}

impl Store {
    pub fn new(dir: PathBuf) -> Self {
        let _ = std::fs::create_dir_all(&dir);
        let caminho = dir.join("telemetria.sqlite3");
        let conn = Connection::open(&caminho)
            .or_else(|_| Connection::open_in_memory())
            .expect("telemetria: sem banco");
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS pings (
                id TEXT NOT NULL,
                dia INTEGER NOT NULL,
                versao TEXT NOT NULL,
                sistema TEXT NOT NULL,
                arquitetura TEXT NOT NULL,
                PRIMARY KEY (id, dia)
            );",
        )
        .expect("telemetria: sem tabela");
        Self { db: Mutex::new(conn) }
    }

    #[cfg(test)]
    fn memoria() -> Self {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE pings (
                id TEXT NOT NULL,
                dia INTEGER NOT NULL,
                versao TEXT NOT NULL,
                sistema TEXT NOT NULL,
                arquitetura TEXT NOT NULL,
                PRIMARY KEY (id, dia)
            );",
        )
        .unwrap();
        Self { db: Mutex::new(conn) }
    }

    /// Grava um ping do dia. Repetido no mesmo dia não duplica.
    /// Records one ping for the day. A repeat the same day does not duplicate.
    pub fn registrar(&self, ping: &Ping, dia: i64) -> Result<(), String> {
        let db = self.db.lock().unwrap();
        db.execute(
            "INSERT OR REPLACE INTO pings (id, dia, versao, sistema, arquitetura)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![ping.id, dia, ping.versao, ping.sistema, ping.arquitetura],
        )
        .map_err(|e| e.to_string())?;
        // Retenção: pouco mais de um ano basta para 7/30 dias e tendência.
        // Retention: a little over a year is enough for 7/30 days and trend.
        let _ = db.execute("DELETE FROM pings WHERE dia < ?1", params![dia - 400]);
        Ok(())
    }

    /// Contagem agregada para o admin: IDs distintos em 7/30 dias, total e
    /// quebras por versão/sistema/arquitetura nos últimos 30 dias. Nunca
    /// lista IDs. / Aggregate count for the admin: distinct IDs in 7/30
    /// days, total and breakdowns by version/OS/architecture over the last
    /// 30 days. Never lists IDs.
    pub fn contagem(&self, dia: i64) -> Value {
        let db = self.db.lock().unwrap();
        let distintos = |desde: i64| -> i64 {
            db.query_row(
                "SELECT COUNT(DISTINCT id) FROM pings WHERE dia > ?1 AND dia <= ?2",
                params![desde, dia],
                |row| row.get(0),
            )
            .unwrap_or(0)
        };
        let quebra = |coluna: &str| -> Value {
            let sql = format!(
                "SELECT {coluna}, COUNT(DISTINCT id) FROM pings
                 WHERE dia > ?1 AND dia <= ?2 GROUP BY {coluna} ORDER BY 2 DESC, 1"
            );
            let mut mapa = serde_json::Map::new();
            if let Ok(mut stmt) = db.prepare(&sql) {
                if let Ok(linhas) = stmt.query_map(params![dia - 30, dia], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
                }) {
                    for linha in linhas.flatten() {
                        mapa.insert(linha.0, json!(linha.1));
                    }
                }
            }
            Value::Object(mapa)
        };
        json!({
            "instalacoes_ativas_7d": distintos(dia - 7),
            "instalacoes_ativas_30d": distintos(dia - 30),
            "instalacoes_total": distintos(i64::MIN / 2),
            "por_versao_30d": quebra("versao"),
            "por_sistema_30d": quebra("sistema"),
            "por_arquitetura_30d": quebra("arquitetura"),
        })
    }
}

#[derive(Debug, PartialEq)]
pub struct Ping {
    pub id: String,
    pub versao: String,
    pub sistema: String,
    pub arquitetura: String,
}

fn campo_curto(valor: &Value, max: usize) -> Option<String> {
    let texto = valor.as_str()?;
    if texto.is_empty()
        || texto.len() > max
        || !texto
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+'))
    {
        return None;
    }
    Some(texto.to_string())
}

/// Valida o payload: exatamente os quatro campos combinados, nada a mais.
/// Campo extra (hostname, apps, o que for) recusa o ping inteiro.
/// Validates the payload: exactly the four agreed fields, nothing more. An
/// extra field (hostname, apps, anything) rejects the whole ping.
pub fn validar(corpo: &[u8]) -> Option<Ping> {
    if corpo.len() > 1024 {
        return None;
    }
    let valor: Value = serde_json::from_slice(corpo).ok()?;
    let objeto = valor.as_object()?;
    if objeto.len() != 4 {
        return None;
    }
    let id = objeto.get("id")?.as_str()?;
    if id.len() != 32 || !id.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    Some(Ping {
        id: id.to_ascii_lowercase(),
        versao: campo_curto(objeto.get("versao")?, 32)?,
        sistema: campo_curto(objeto.get("sistema")?, 32)?,
        arquitetura: campo_curto(objeto.get("arquitetura")?, 32)?,
    })
}

/// `POST /telemetria`: aceita o ping mínimo e responde `{}`. Não recebe nem
/// olha o IP do pedido — quem chama não passa o IP para cá.
/// `POST /telemetria`: accepts the minimal ping and replies `{}`. It does
/// not receive or look at the request IP — the caller does not pass it here.
pub fn receber(store: &Store, req: &Request, agora_unix: i64) -> Response {
    if req.method != "POST" {
        return Response::json(405, json!({"detail": "method not allowed"}));
    }
    let Some(ping) = validar(&req.body) else {
        return Response::json(
            400,
            json!({"detail": "Payload inválido: só id, versao, sistema e arquitetura. / Invalid payload: only id, versao, sistema and arquitetura."}),
        );
    };
    match store.registrar(&ping, agora_unix.div_euclid(86_400)) {
        Ok(()) => Response::json(200, json!({})),
        Err(_) => Response::json(500, json!({"detail": "erro interno / internal error"})),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(corpo: &[u8]) -> Request {
        Request {
            method: "POST".into(),
            path: "/telemetria".into(),
            query: String::new(),
            headers: vec![("x-forwarded-for".into(), "203.0.113.99".into())],
            body: corpo.to_vec(),
            peer_ip: "203.0.113.99".into(),
        }
    }

    const PING: &[u8] = br#"{"id":"0123456789abcdef0123456789abcdef","versao":"4.25.0","sistema":"linux","arquitetura":"x86_64"}"#;

    #[test]
    fn aceita_so_o_payload_minimo_exato() {
        assert!(validar(PING).is_some());
        // Campo extra recusa: hostname, apps, ip — qualquer um.
        for extra in [
            br#"{"id":"0123456789abcdef0123456789abcdef","versao":"4.25.0","sistema":"linux","arquitetura":"x86_64","hostname":"casa"}"#.as_slice(),
            br#"{"id":"0123456789abcdef0123456789abcdef","versao":"4.25.0","sistema":"linux","arquitetura":"x86_64","apps":["jellyfin"]}"#.as_slice(),
            br#"{"id":"0123456789abcdef0123456789abcdef","versao":"4.25.0","sistema":"linux","arquitetura":"x86_64","ip":"203.0.113.99"}"#.as_slice(),
            br#"{"id":"curto","versao":"4.25.0","sistema":"linux","arquitetura":"x86_64"}"#.as_slice(),
            br#"{"id":"0123456789abcdef0123456789abcdef","versao":"4.25.0","sistema":"linux"}"#.as_slice(),
            br#"{"id":"0123456789abcdef0123456789abcdef","versao":"4.25.0; rm -rf","sistema":"linux","arquitetura":"x86_64"}"#.as_slice(),
        ] {
            assert!(validar(extra).is_none(), "{}", String::from_utf8_lossy(extra));
        }
    }

    #[test]
    fn servidor_nao_grava_ip() {
        let store = Store::memoria();
        let resp = receber(&store, &req(PING), 1_800_000_000);
        assert_eq!(resp.status, 200);
        let db = store.db.lock().unwrap();
        // A tabela nem tem coluna para IP.
        let schema: String = db
            .query_row(
                "SELECT sql FROM sqlite_master WHERE type='table' AND name='pings'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(!schema.to_lowercase().contains("ip"), "{schema}");
        // E nenhum valor gravado contém o IP do pedido.
        let mut stmt = db.prepare("SELECT id, versao, sistema, arquitetura FROM pings").unwrap();
        let linhas: Vec<String> = stmt
            .query_map([], |row| {
                Ok(format!(
                    "{} {} {} {}",
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?
                ))
            })
            .unwrap()
            .flatten()
            .collect();
        assert_eq!(linhas.len(), 1);
        assert!(!linhas[0].contains("203.0.113.99"), "{}", linhas[0]);
    }

    #[test]
    fn contagem_ids_distintos_7_e_30_dias() {
        let store = Store::memoria();
        let dia = 20_000;
        let ping = |id: &str, versao: &str| Ping {
            id: id.repeat(32 / id.len()),
            versao: versao.into(),
            sistema: "linux".into(),
            arquitetura: "x86_64".into(),
        };
        store.registrar(&ping("aa", "4.25.0"), dia).unwrap();
        store.registrar(&ping("aa", "4.25.0"), dia).unwrap(); // mesmo dia: não duplica
        store.registrar(&ping("bb", "4.24.0"), dia - 3).unwrap();
        store.registrar(&ping("cc", "4.24.0"), dia - 20).unwrap();
        store.registrar(&ping("dd", "4.20.0"), dia - 60).unwrap();
        let contagem = store.contagem(dia);
        assert_eq!(contagem["instalacoes_ativas_7d"], 2);
        assert_eq!(contagem["instalacoes_ativas_30d"], 3);
        assert_eq!(contagem["instalacoes_total"], 4);
        assert_eq!(contagem["por_versao_30d"]["4.25.0"], 1);
        assert_eq!(contagem["por_versao_30d"]["4.24.0"], 2);
        assert_eq!(contagem["por_sistema_30d"]["linux"], 3);
    }

}
