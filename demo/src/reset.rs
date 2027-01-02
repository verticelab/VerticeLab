//! Relógio do reset da demo: a cada 3 dias (72h) tudo volta ao estado
//! inicial. O serviço `demo-reset` do compose roda `reset-watch`: guarda o
//! instante do último reset num volume próprio (`demo-reset-state`, que
//! sobrevive a deploy e a restart) e, vencidas as 72h, grava o marcador
//! `reset-due`. Quem executa o reset é o `infra/demo/reset.sh` no host
//! (cron de hora em hora): ele confere o marcador e recria o stack apagando
//! **só** os volumes descartáveis — nunca `demo-inscricoes` (inscrições) nem
//! `demo-reset-state` (este relógio). Sem socket do Docker dentro do stack:
//! nenhum container da demo consegue apagar volume nem parar outro serviço.
//!
//! Demo reset clock: every 3 days (72h) everything returns to the initial
//! state. The compose `demo-reset` service runs `reset-watch`: it keeps the
//! last-reset instant on its own volume (`demo-reset-state`, surviving
//! deploys and restarts) and, once 72h pass, writes the `reset-due` marker.
//! The reset itself is executed by `infra/demo/reset.sh` on the host (hourly
//! cron): it checks the marker and recreates the stack wiping **only** the
//! disposable volumes — never `demo-inscricoes` (signups) nor
//! `demo-reset-state` (this clock). No Docker socket inside the stack: no
//! demo container can wipe a volume or stop another service.

use std::path::{Path, PathBuf};

/// 3 dias = 72 horas.
pub const RESET_INTERVAL_SECS: i64 = 72 * 3600;
pub const EPOCH_FILE: &str = "ultimo-reset";
pub const DUE_FILE: &str = "reset-due";

fn write_atomic(dir: &Path, file: &str, contents: &str) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let tmp = dir.join(format!(".{file}.tmp"));
    std::fs::write(&tmp, contents).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, dir.join(file)).map_err(|e| e.to_string())
}

pub fn ultimo_reset(dir: &Path) -> Option<i64> {
    std::fs::read_to_string(dir.join(EPOCH_FILE))
        .ok()?
        .trim()
        .parse()
        .ok()
}

/// Marca o reset como feito agora: relógio reinicia e o marcador some.
pub fn marcar_reset(dir: &Path, now: i64) -> Result<(), String> {
    write_atomic(dir, EPOCH_FILE, &format!("{now}\n"))?;
    let _ = std::fs::remove_file(dir.join(DUE_FILE));
    Ok(())
}

/// Um passo do relógio. Sem registro anterior, o relógio começa agora
/// (primeira subida do stack conta como estado inicial). Devolve `true`
/// quando o reset está vencido (marcador gravado para o script do host).
pub fn tick(dir: &Path, now: i64, interval_secs: i64) -> Result<bool, String> {
    let Some(last) = ultimo_reset(dir) else {
        marcar_reset(dir, now)?;
        return Ok(false);
    };
    if now - last >= interval_secs {
        if !dir.join(DUE_FILE).exists() {
            write_atomic(dir, DUE_FILE, &format!("{now}\n"))?;
        }
        Ok(true)
    } else {
        Ok(false)
    }
}

pub fn status(dir: &Path, now: i64, interval_secs: i64) -> Result<String, String> {
    match ultimo_reset(dir) {
        Some(last) => Ok(format!(
            "ultimo-reset={last} proximo-reset={} vencido={}",
            last + interval_secs,
            now - last >= interval_secs
        )),
        None => Err("sem registro de reset ainda".to_string()),
    }
}

/// Laço do serviço `demo-reset`: confere o relógio a cada minuto.
pub fn watch(dir: PathBuf, interval_secs: i64) -> Result<(), String> {
    let mut announced_due = false;
    loop {
        let now = crate::host::now_unix() as i64;
        match tick(&dir, now, interval_secs) {
            Ok(true) => {
                if !announced_due {
                    println!(
                        "[demo] reset de {}h vencido; marcador {} gravado para o reset.sh do host",
                        interval_secs / 3600,
                        DUE_FILE
                    );
                    announced_due = true;
                }
            }
            Ok(false) => announced_due = false,
            Err(error) => eprintln!("[demo] relógio do reset: {error}"),
        }
        std::thread::sleep(std::time::Duration::from_secs(interval_secs.clamp(1, 60) as u64));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "verticelab-demo-reset-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn intervalo_e_72_horas() {
        assert_eq!(RESET_INTERVAL_SECS, 3 * 24 * 3600);
    }

    #[test]
    fn relogio_comeca_na_primeira_subida_e_vence_em_72h() {
        let dir = temp_dir("vence");
        let start = 1_700_000_000;
        assert!(!tick(&dir, start, RESET_INTERVAL_SECS).unwrap());
        assert_eq!(ultimo_reset(&dir), Some(start));
        // 71h59 depois: ainda não.
        assert!(!tick(&dir, start + RESET_INTERVAL_SECS - 60, RESET_INTERVAL_SECS).unwrap());
        assert!(!dir.join(DUE_FILE).exists());
        // 72h depois: vencido, marcador gravado.
        assert!(tick(&dir, start + RESET_INTERVAL_SECS, RESET_INTERVAL_SECS).unwrap());
        assert!(dir.join(DUE_FILE).exists());
        // Continua vencido até o script executar e marcar.
        assert!(tick(&dir, start + RESET_INTERVAL_SECS + 3600, RESET_INTERVAL_SECS).unwrap());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn marcar_reset_reinicia_o_relogio_e_limpa_marcador() {
        let dir = temp_dir("marca");
        let start = 1_700_000_000;
        assert!(!tick(&dir, start, RESET_INTERVAL_SECS).unwrap());
        let due_at = start + RESET_INTERVAL_SECS + 10;
        assert!(tick(&dir, due_at, RESET_INTERVAL_SECS).unwrap());
        marcar_reset(&dir, due_at).unwrap();
        assert!(!dir.join(DUE_FILE).exists());
        assert_eq!(ultimo_reset(&dir), Some(due_at));
        assert!(!tick(&dir, due_at + 3600, RESET_INTERVAL_SECS).unwrap());
        assert!(status(&dir, due_at, RESET_INTERVAL_SECS)
            .unwrap()
            .contains("vencido=false"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn relogio_sobrevive_a_restart_do_container() {
        // O epoch mora no volume: reler do disco (restart/deploy) mantém a
        // contagem, não reinicia as 72h a cada subida do serviço.
        let dir = temp_dir("restart");
        let start = 1_700_000_000;
        assert!(!tick(&dir, start, RESET_INTERVAL_SECS).unwrap());
        assert!(!tick(&dir, start + 48 * 3600, RESET_INTERVAL_SECS).unwrap());
        assert_eq!(ultimo_reset(&dir), Some(start));
        assert!(tick(&dir, start + 72 * 3600, RESET_INTERVAL_SECS).unwrap());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
