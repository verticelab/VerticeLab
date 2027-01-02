//! Demo pública do VerticeLab — um binário, modos:
//! `host` (Docker fictício + /proc simulado), `gateway` (porta pública com
//! limite, bloqueios e inscrição em atualizações), `seed-db` e `seed-api`
//! (dados de exemplo), `reset-watch`/`reset-mark`/`reset-status` (relógio
//! do reset de 3 dias/72h). Ver demo/README.md para o isolamento.
//!
//! VerticeLab public demo — one binary, modes:
//! `host` (fictional Docker + simulated /proc), `gateway` (public door with
//! rate limit, blocks and update signup), `seed-db` and `seed-api`
//! (example data), `reset-watch`/`reset-mark`/`reset-status` (the 3-day/72h
//! reset clock). See demo/README.md for the isolation design.

mod data;
mod gateway;
mod host;
mod http;
mod inscricao;
mod reset;
mod seed;
mod telemetria;

use std::path::PathBuf;
use std::sync::Arc;

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

fn reset_dir() -> PathBuf {
    PathBuf::from(env_or("DEMO_RESET_DIR", "/var/lib/demo-reset"))
}

fn reset_interval() -> i64 {
    // Padrão 72h; a variável existe para teste local com intervalo curto.
    // Default 72h; the variable exists for local tests with a short interval.
    std::env::var("DEMO_RESET_INTERVAL_SECS")
        .ok()
        .and_then(|value| value.parse::<i64>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(reset::RESET_INTERVAL_SECS)
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_default();
    let result = match mode.as_str() {
        "host" => {
            let bind = env_or("DEMO_HOST_BIND", "0.0.0.0:2375");
            host::FakeFs::from_env().spawn();
            let fake = Arc::new(host::Host::new());
            println!("[demo] host fictício {} ouvindo em {bind}", data::HOSTNAME);
            http::serve(&bind, move |req| fake.handle(req)).map_err(|e| e.to_string())
        }
        "gateway" => {
            let bind = env_or("DEMO_GATEWAY_BIND", "0.0.0.0:8080");
            let panel = env_or("DEMO_PANEL", "panel:8000");
            let store = inscricao::Store::new(PathBuf::from(env_or(
                "DEMO_INSCRICOES_DIR",
                "/var/lib/demo-inscricoes",
            )));
            // DEMO_ADMIN_TOKEN é o nome unificado; o antigo segue aceito.
            let admin_token = std::env::var("DEMO_ADMIN_TOKEN")
                .ok()
                .filter(|token| !token.trim().is_empty())
                .or_else(|| std::env::var("DEMO_INSCRICOES_ADMIN_TOKEN").ok());
            // Coletor da telemetria anônima no mesmo volume persistente das
            // inscrições (sobrevive ao reset). / Anonymous telemetry
            // collector on the same persistent volume as the signups
            // (survives the reset).
            let telemetria = telemetria::Store::new(PathBuf::from(env_or(
                "DEMO_TELEMETRIA_DIR",
                "/var/lib/demo-inscricoes",
            )));
            let gateway = Arc::new(gateway::Gateway::new(panel.clone(), store, telemetria, admin_token));
            println!("[demo] gateway ouvindo em {bind}, painel em {panel}");
            http::serve(&bind, move |req| gateway.handle(req)).map_err(|e| e.to_string())
        }
        "seed-db" => {
            let data_dir = PathBuf::from(env_or("VERTICELAB_DATA_DIR", "/var/lib/verticelab"));
            let infra_dir = PathBuf::from(env_or("DEMO_INFRA_DIR", "/demo-infra"));
            seed::seed_db(&data_dir, &infra_dir)
        }
        "seed-api" => {
            let panel = env_or("DEMO_PANEL", "panel:8000");
            seed::seed_api(&panel)
        }
        "reset-watch" => {
            let dir = reset_dir();
            println!(
                "[demo] relógio do reset: a cada {}h ({}s), estado em {}",
                reset_interval() / 3600,
                reset_interval(),
                dir.display()
            );
            reset::watch(dir, reset_interval())
        }
        "reset-mark" => {
            // Chamado pelo reset.sh depois de recriar o stack.
            reset::marcar_reset(&reset_dir(), host::now_unix() as i64)
        }
        "reset-status" => match reset::status(&reset_dir(), host::now_unix() as i64, reset_interval())
        {
            Ok(status) => {
                println!("[demo] {status}");
                Ok(())
            }
            Err(error) => Err(error),
        },
        "healthcheck" => {
            // verticelab-demo healthcheck <host:porta> <caminho>
            let target = std::env::args().nth(2).unwrap_or_else(|| "127.0.0.1:8080".into());
            let path = std::env::args().nth(3).unwrap_or_else(|| "/health".into());
            match http::request(&target, "GET", &path, &[], &[]) {
                Ok(resp) if resp.status == 200 => Ok(()),
                Ok(resp) => Err(format!("healthcheck HTTP {}", resp.status)),
                Err(e) => Err(format!("healthcheck: {e}")),
            }
        }
        _ => Err(
            "uso: verticelab-demo <host|gateway|seed-db|seed-api|reset-watch|reset-mark|reset-status|healthcheck>"
                .into(),
        ),
    };
    if let Err(error) = result {
        eprintln!("[demo] erro: {error}");
        std::process::exit(1);
    }
}
