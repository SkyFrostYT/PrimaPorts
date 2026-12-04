//! Logo choisi dans « Personnaliser » : PNG dessinés par l'interface (32 px pour la zone de notification,
//! 256 px pour la fenêtre), validés puis mémorisés (`icon.json`, même format que la version 1.x).
use crate::SharedState;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::image::Image;
use tauri::{AppHandle, Manager};

const PREFIX: &str = "data:image/png;base64,";
static CURRENT: Mutex<Option<Pngs>> = Mutex::new(None);

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Pngs {
    pub s16: String,
    pub s32: String,
    pub s256: String,
}

fn file(app: &AppHandle) -> Option<std::path::PathBuf> {
    app.try_state::<SharedState>()
        .map(|s| s.engine.lock().unwrap().dir().join("icon.json"))
}

/// Décodage base64 (alphabet standard), sans dépendance
fn base64(s: &str) -> Option<Vec<u8>> {
    let val = |c: u8| -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        } as u32)
    };
    let b = s.trim_end_matches('=').as_bytes();
    let mut out = Vec::with_capacity(b.len() * 3 / 4);
    for chunk in b.chunks(4) {
        let mut n = 0u32;
        for (i, &c) in chunk.iter().enumerate() {
            n |= val(c)? << (18 - 6 * i);
        }
        let bytes = n.to_be_bytes();
        out.extend_from_slice(&bytes[1..chunk.len()]);
    }
    Some(out)
}

/// Image PNG d'une adresse `data:` (400 000 caractères au plus)
fn image(data_url: &str) -> Option<Image<'static>> {
    if data_url.len() >= 400_000 {
        return None;
    }
    let bytes = base64(data_url.strip_prefix(PREFIX)?)?;
    Image::from_bytes(&bytes).ok().map(|i| i.to_owned())
}

fn valid(p: &Pngs) -> bool {
    image(&p.s16).is_some() && image(&p.s32).is_some() && image(&p.s256).is_some()
}

/// Logo mémorisé (lu au démarrage)
pub fn load(app: &AppHandle) {
    let saved: Option<Pngs> = file(app)
        .and_then(|f| std::fs::read(f).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .filter(valid);
    *CURRENT.lock().unwrap() = saved;
}

pub fn tray_icon(app: &AppHandle) -> Image<'static> {
    CURRENT
        .lock()
        .unwrap()
        .as_ref()
        .and_then(|p| image(&p.s32))
        .unwrap_or_else(|| default_tray(app))
}
pub fn default_tray(_app: &AppHandle) -> Image<'static> {
    Image::from_bytes(include_bytes!("../icons/tray.png"))
        .expect("icône de la zone de notification")
        .to_owned()
}
pub fn window_icon(_app: &AppHandle) -> Option<Image<'static>> {
    CURRENT
        .lock()
        .unwrap()
        .as_ref()
        .and_then(|p| image(&p.s256))
}

/// Applique un nouveau logo (ou remet celui d'origine avec `None`)
pub fn set(app: &AppHandle, pngs: Option<Pngs>) -> Result<(), String> {
    if let Some(p) = &pngs {
        if !valid(p) {
            return Err("invalid-icon".into());
        }
    }
    *CURRENT.lock().unwrap() = pngs.clone();
    if let Some(f) = file(app) {
        match &pngs {
            Some(p) => {
                let _ = primaports_core::engine::write_atomic(
                    &f,
                    serde_json::to_string(p).unwrap_or_default().as_bytes(),
                );
            }
            None => {
                let _ = std::fs::remove_file(f);
            }
        }
    }
    if let Some(tray) = app.tray_by_id("main") {
        let _ = tray.set_icon(Some(tray_icon(app)));
    }
    if let Some(w) = crate::window::get(app) {
        let icon =
            window_icon(app).or_else(|| app.default_window_icon().map(|i| i.clone().to_owned()));
        if let Some(i) = icon {
            let _ = w.set_icon(i);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn base64() {
        assert_eq!(super::base64("UHJpbWFQb3J0cw==").unwrap(), b"PrimaPorts");
        assert_eq!(super::base64("YWI=").unwrap(), b"ab");
        assert!(super::base64("@@@@").is_none());
    }
}
