//! Commandes appelées par l'interface (`window.primaports`, voir `ui/bridge.js`).
//! Tout ce qui vient de l'interface est validé ici : réglages, noms, fichiers, identifiants à éjecter.
use crate::{icon, os, tray, window, worker, SharedState};
use primaports_core::engine::SHORTCUTS;
use primaports_core::model::Snapshot;
use serde::Deserialize;
use serde_json::{json, Value};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

type Res<T> = Result<T, String>;
fn err(e: &str) -> String {
    e.to_string()
}

/// Republie l'instantané courant (surnom, chargeur… modifiés) sans attendre une collecte
fn republish(app: &AppHandle, s: &SharedState) {
    let snap = s.engine.lock().unwrap().snapshot.clone();
    if let Some(snap) = snap {
        worker::emit(app, &snap, &[]);
    }
}

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Res<T> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|_| err("collector-stopped"))
}

#[tauri::command]
pub async fn get_state(app: AppHandle, s: State<'_, SharedState>) -> Res<Value> {
    let ready = s.engine.lock().unwrap().snapshot.clone();
    let snapshot = match ready {
        Some(snap) => snap,
        None => {
            let shared = s.inner().clone();
            blocking(move || shared.worker.refresh_wait()).await??
        }
    };
    window::reveal(&app); // l'interface est prête : la fenêtre peut apparaître
    let e = s.engine.lock().unwrap();
    Ok(json!({
        "snapshot": snapshot,
        "history": e.history,
        "prefs": e.prefs(),
        "openAtLogin": os::open_at_login(),
        "langPref": e.settings.lang,
        "lang": s.lang().code(),
        "version": app.package_info().version.to_string(),
    }))
}

#[tauri::command]
pub async fn refresh(s: State<'_, SharedState>) -> Res<Snapshot> {
    let shared = s.inner().clone();
    blocking(move || shared.worker.refresh_wait()).await?
}

/// Débit en direct : compteurs de toutes les connexions réseau. L'interface l'appelle chaque seconde, seulement
/// quand la fenêtre est affichée (cachée, elle est détruite : rien ne tourne).
#[tauri::command]
pub async fn net_stats() -> Res<Vec<primaports_core::collect::system::NetSample>> {
    blocking(primaports_core::collect::system::net_samples).await
}

/// Alimentation à l'instant : l'interface l'appelle chaque seconde pendant la mesure de la consommation d'un écran
#[tauri::command]
pub async fn power_now() -> Res<primaports_core::collect::system::PowerNow> {
    blocking(primaports_core::collect::system::power_now).await
}

/// L'utilisateur indique où est branché un écran (sortie vidéo → prise) ; `None` : laisser PrimaPorts deviner
#[tauri::command]
pub fn set_output(s: State<'_, SharedState>, key: String, to: Option<String>) -> Res<Value> {
    let prefs = s.engine.lock().unwrap().set_output(&key, to.as_deref()).map_err(err)?;
    s.worker.refresh();
    Ok(prefs)
}

/// Consommation mesurée d'un modèle d'écran ; `None` : l'oublier
#[tauri::command]
pub fn set_measured(s: State<'_, SharedState>, model: String, w: Option<f64>) -> Res<Value> {
    let prefs = s.engine.lock().unwrap().set_measured(&model, w).map_err(err)?;
    s.worker.refresh();
    Ok(prefs)
}

#[tauri::command]
pub fn set_charger(app: AppHandle, s: State<'_, SharedState>, w: Option<f64>) -> Res<Option<f64>> {
    let r = s.engine.lock().unwrap().set_charger(w).map_err(err)?;
    republish(&app, &s);
    Ok(r)
}

#[tauri::command]
pub fn clear_history(s: State<'_, SharedState>) -> Vec<Value> {
    s.engine.lock().unwrap().clear_history();
    vec![]
}

#[tauri::command]
pub fn set_open_at_login(app: AppHandle, on: bool) -> bool {
    let r = os::set_open_at_login(on);
    tray::refresh_menu(&app);
    r
}

#[derive(Deserialize)]
pub struct Colors {
    #[serde(default)]
    bg: String,
    #[serde(default)]
    ink: String,
}

#[tauri::command]
pub fn set_theme(app: AppHandle, colors: Colors) {
    window::set_theme(&app, &colors.bg, &colors.ink);
}

#[tauri::command]
pub fn set_app_icon(app: AppHandle, pngs: Option<icon::Pngs>) -> Res<bool> {
    icon::set(&app, pngs)?;
    Ok(true)
}

#[tauri::command]
pub fn set_lang(app: AppHandle, s: State<'_, SharedState>, pref: String) -> Res<Value> {
    s.engine.lock().unwrap().set_lang(&pref).map_err(err)?;
    s.apply_lang();
    tray::refresh_menu(&app);
    Ok(json!({ "pref": pref, "lang": s.lang().code() }))
}

/// Raccourci global : remplace le précédent ; `false` s'il est déjà pris par un autre programme
fn apply_shortcut(app: &AppHandle, accel: Option<&str>) -> bool {
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();
    let Some(accel) = accel else { return true };
    gs.on_shortcut(accel, |app, _, event| {
        if event.state == ShortcutState::Pressed {
            window::toggle(app);
        }
    })
    .is_ok()
}

/// Raccourci choisi lors d'une session précédente ; s'il est pris entre-temps, il est désactivé
pub fn restore_shortcut(app: &AppHandle) {
    let s = app.state::<SharedState>();
    let accel = s.engine.lock().unwrap().settings.shortcut.clone();
    if let Some(a) = accel {
        if !apply_shortcut(app, Some(&a)) {
            let _ = s.engine.lock().unwrap().set_pref("shortcut", &Value::Null);
        }
    }
}

#[tauri::command]
pub fn set_pref(app: AppHandle, s: State<'_, SharedState>, key: String, value: Value) -> Res<Value> {
    let prefs = s.engine.lock().unwrap().set_pref(&key, &value).map_err(err)?; // valide avant de toucher aux raccourcis
    if key == "shortcut" {
        let accel = value.as_str().filter(|a| SHORTCUTS.contains(a));
        if !apply_shortcut(&app, accel) {
            let _ = s.engine.lock().unwrap().set_pref("shortcut", &Value::Null);
            return Err(err("shortcut-taken"));
        }
    }
    Ok(prefs)
}

#[tauri::command]
pub fn set_name(app: AppHandle, s: State<'_, SharedState>, id: String, name: String) -> Res<Value> {
    let prefs = s.engine.lock().unwrap().set_name(&id, &name).map_err(err)?;
    republish(&app, &s);
    Ok(prefs)
}

#[tauri::command]
pub fn set_muted(s: State<'_, SharedState>, id: String, on: bool) -> Res<Value> {
    s.engine.lock().unwrap().set_muted(&id, on).map_err(err)
}

#[tauri::command]
pub fn dismiss_advice(s: State<'_, SharedState>, key: String) -> Res<Value> {
    s.engine.lock().unwrap().dismiss_advice(&key).map_err(err)
}

#[tauri::command]
pub fn restore_advice(s: State<'_, SharedState>) -> Value {
    s.engine.lock().unwrap().restore_advice()
}

/// Éjecte un disque USB de l'instantané courant (l'appareil réellement éjecté vient du collecteur)
#[tauri::command]
pub async fn eject(s: State<'_, SharedState>, id: String) -> Res<worker::EjectResult> {
    let target = s.engine.lock().unwrap().eject_target(&id).map_err(err)?;
    let shared = s.inner().clone();
    blocking(move || shared.worker.eject(target)).await?
}

#[derive(Deserialize)]
pub struct Filter {
    #[serde(default)]
    name: String,
    #[serde(default)]
    extensions: Vec<String>,
}

/// Export : l'utilisateur choisit le dossier ; le nom proposé ne contient jamais de chemin ni de caractère interdit
#[tauri::command]
pub async fn save_file(app: AppHandle, name: String, content: String, filters: Option<Vec<Filter>>) -> Res<Option<String>> {
    let base = name.rsplit(['/', '\\']).next().unwrap_or("primaports.txt");
    let mut safe: String = base.chars().map(|c| if "<>:\"/\\|?*".contains(c) || c.is_control() { '-' } else { c }).take(120).collect();
    if safe.trim().is_empty() {
        safe = "primaports.txt".into();
    }
    let filters: Vec<(String, Vec<String>)> = filters
        .unwrap_or_default()
        .into_iter()
        .take(4)
        .map(|f| (f.name.chars().take(60).collect(), f.extensions.into_iter().take(8).map(|x| x.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>()).filter(|x| !x.is_empty()).collect()))
        .collect();
    let dir = app.path().document_dir().ok();
    let path = blocking(move || {
        let mut d = app.dialog().file().set_file_name(&safe);
        if let Some(dir) = dir {
            d = d.set_directory(dir);
        }
        for (n, exts) in &filters {
            let e: Vec<&str> = exts.iter().map(String::as_str).collect();
            d = d.add_filter(n, &e);
        }
        d.blocking_save_file()
    })
    .await?;
    let Some(path) = path.and_then(|p| p.into_path().ok()) else { return Ok(None) };
    std::fs::write(&path, content).map_err(|e| e.to_string())?;
    Ok(Some(path.display().to_string()))
}

#[tauri::command]
pub fn report_content_height(app: AppHandle, h: f64) {
    window::fit_to_content(&app, h);
}

/// Boutons de la barre de titre (dessinés par l'interface) et déplacement de la fenêtre
#[tauri::command]
pub fn window_action(app: AppHandle, action: String) {
    let Some(w) = window::get(&app) else { return };
    let _ = match action.as_str() {
        "minimize" => w.minimize(),
        "maximize" => {
            if w.is_maximized().unwrap_or(false) {
                w.unmaximize()
            } else {
                w.maximize()
            }
        }
        "close" => {
            window::hide(&app);
            Ok(())
        }
        "drag" => w.start_dragging(),
        _ => Ok(()),
    };
}

#[tauri::command]
pub fn set_zoom(app: AppHandle, step: String) -> f64 {
    window::set_zoom(&app, &step)
}
