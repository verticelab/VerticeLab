//! Aparência da conta (tema, acento, papel de parede, transparência) [VL-139].
//!
//! Account appearance (theme, accent, wallpaper, transparency) [VL-139].
//!
//! A escolha mora no servidor, por conta (`appearance.json`, chave = usuário):
//! trocar de aparelho ou navegador mantém o visual. O localStorage do painel
//! vira só cache para pintar a primeira tela sem esperar a rede. Rota nova,
//! nasce em Rust e entra em `soNoRust` (o Python nunca teve esta rota).
//!
//! The choice lives on the server, per account (`appearance.json`, keyed by
//! username): switching device or browser keeps the look. The panel's
//! localStorage becomes a cache only, to paint the first screen without
//! waiting for the network. New route, born in Rust, registered in
//! `soNoRust` (Python never had this route).

use crate::{auth::SessionUser, err, AppState};
use axum::{
    extract::{Extension, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

static LOCK: Mutex<()> = Mutex::new(());

/// Mesmos campos e limites de `sanitizeTheme` no frontend
/// (`frontend/src/lib/theme-state.js`): o servidor recusa o que a tela
/// também recusaria, em vez de guardar lixo para o próximo aparelho.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
pub struct Aparencia {
    pub layout: String,
    pub shell: String,
    #[serde(rename = "shellChosen")]
    pub shell_chosen: bool,
    pub mode: String,
    pub accent: String,
    #[serde(rename = "textColor")]
    pub text_color: String,
    #[serde(rename = "wallpaperId")]
    pub wallpaper_id: String,
    pub blur: f64,
    pub transparency: f64,
    #[serde(rename = "iconStyle")]
    pub icon_style: String,
}

fn is_hex(value: &str) -> bool {
    value.len() == 7 && value.starts_with('#') && value[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

fn is_wallpaper_id(value: &str) -> bool {
    (1..=80).contains(&value.len())
        && value
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b':' || b == b'-')
}

pub fn validate(a: &Aparencia) -> Result<(), String> {
    let bad = |field: &str| Err(format!("Aparência inválida: {field}."));
    if a.layout.is_empty() || a.layout.len() > 40 {
        return bad("layout");
    }
    if !matches!(a.shell.as_str(), "redesenho" | "atual" | "modulos") {
        return bad("shell");
    }
    if !matches!(a.mode.as_str(), "dark" | "light") {
        return bad("mode");
    }
    if !is_hex(&a.accent) {
        return bad("accent");
    }
    if !(a.text_color.is_empty() || is_hex(&a.text_color)) {
        return bad("textColor");
    }
    if !is_wallpaper_id(&a.wallpaper_id) {
        return bad("wallpaperId");
    }
    if !a.blur.is_finite() || !(0.0..=24.0).contains(&a.blur) {
        return bad("blur");
    }
    if !a.transparency.is_finite() || !(35.0..=95.0).contains(&a.transparency) {
        return bad("transparency");
    }
    if !matches!(a.icon_style.as_str(), "round" | "square") {
        return bad("iconStyle");
    }
    Ok(())
}

pub fn file() -> PathBuf {
    let dir = std::env::var("VERTICELAB_DATA_DIR").unwrap_or_else(|_| "/var/lib/verticelab".into());
    PathBuf::from(dir).join("appearance.json")
}

fn read_all(file: &Path) -> Result<Map<String, Value>, String> {
    match fs::read_to_string(file) {
        Ok(text) => serde_json::from_str(&text).map_err(|e| e.to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Map::new()),
        Err(e) => Err(e.to_string()),
    }
}

fn write_all(file: &Path, data: &Map<String, Value>) -> Result<(), String> {
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let tmp = file.with_extension("tmp");
    fs::write(
        &tmp,
        serde_json::to_string(data).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    fs::rename(&tmp, file).map_err(|e| e.to_string())
}

/// Aparência salva da conta, ou `None` se a conta nunca salvou (o painel
/// então sobe a escolha local uma vez, como fez com os widgets).
pub fn load_at(file: &Path, owner: &str) -> Result<Option<Aparencia>, String> {
    let data = read_all(file)?;
    match data.get(owner) {
        None => Ok(None),
        Some(value) => serde_json::from_value(value.clone())
            .map(Some)
            .map_err(|e| e.to_string()),
    }
}

pub fn save_at(
    file: &Path,
    owner: &str,
    aparencia: &Aparencia,
) -> Result<Aparencia, (StatusCode, String)> {
    validate(aparencia).map_err(|m| (StatusCode::BAD_REQUEST, m))?;
    let _guard = LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let mut data = read_all(file).map_err(|m| (StatusCode::INTERNAL_SERVER_ERROR, m))?;
    data.insert(
        owner.to_string(),
        serde_json::to_value(aparencia)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?,
    );
    write_all(file, &data).map_err(|m| (StatusCode::INSUFFICIENT_STORAGE, m))?;
    Ok(aparencia.clone())
}

pub async fn get(State(_st): State<AppState>, Extension(user): Extension<SessionUser>) -> Response {
    match load_at(&file(), &user.username) {
        Ok(aparencia) => Json(json!({ "appearance": aparencia })).into_response(),
        Err(m) => err(StatusCode::INTERNAL_SERVER_ERROR, m),
    }
}

pub async fn put(
    State(_st): State<AppState>,
    Extension(user): Extension<SessionUser>,
    Json(req): Json<Aparencia>,
) -> Response {
    match save_at(&file(), &user.username, &req) {
        Ok(aparencia) => Json(json!({ "appearance": aparencia })).into_response(),
        Err((status, m)) => err(status, m),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valida() -> Aparencia {
        Aparencia {
            layout: "operacional-v1".into(),
            shell: "redesenho".into(),
            shell_chosen: true,
            mode: "light".into(),
            accent: "#2563EB".into(),
            text_color: String::new(),
            wallpaper_id: "upload:abc123".into(),
            blur: 8.0,
            transparency: 80.0,
            icon_style: "square".into(),
        }
    }

    #[test]
    fn aceita_a_escolha_da_tela_e_recusa_lixo() {
        assert!(validate(&valida()).is_ok());
        let mut ruim = valida();
        ruim.mode = "sepia".into();
        assert!(validate(&ruim).is_err());
        let mut ruim = valida();
        ruim.accent = "red;}".into();
        assert!(validate(&ruim).is_err());
        let mut ruim = valida();
        ruim.wallpaper_id = "\");x".into();
        assert!(validate(&ruim).is_err());
        let mut ruim = valida();
        ruim.transparency = 10.0;
        assert!(validate(&ruim).is_err());
        let mut ruim = valida();
        ruim.blur = f64::NAN;
        assert!(validate(&ruim).is_err());
    }

    #[test]
    fn salva_por_conta_sem_misturar() {
        let dir = std::env::temp_dir().join(format!("vl-aparencia-{}", std::process::id()));
        let file = dir.join("appearance.json");
        let _ = fs::remove_dir_all(&dir);
        assert_eq!(load_at(&file, "jef").unwrap(), None);
        save_at(&file, "jef", &valida()).unwrap();
        let mut outra = valida();
        outra.mode = "dark".into();
        save_at(&file, "maria", &outra).unwrap();
        assert_eq!(load_at(&file, "jef").unwrap(), Some(valida()));
        assert_eq!(load_at(&file, "maria").unwrap().unwrap().mode, "dark");
        let _ = fs::remove_dir_all(&dir);
    }
}
