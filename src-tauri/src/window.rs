//! Fenêtre principale : créée à la demande, cachée à la fermeture puis détruite au bout de 30 s pour libérer
//! le moteur web. Taille, position, zoom et couleurs mémorisés comme dans la version 1.x (`window.json`).
use crate::{worker, SharedState};
use primaports_core::engine::write_atomic;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::window::Color;
use tauri::{
    AppHandle, LogicalPosition, LogicalSize, Manager, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder, WindowEvent,
};

const LABEL: &str = "main";
const DESTROY_AFTER: Duration = Duration::from_secs(30);

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Colors {
    pub bg: String,
    pub ink: String,
}

/// Réglages de la fenêtre (même fichier et mêmes clés que PrimaPorts 1.x)
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Layout {
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub maximized: bool,
    pub zoom: Option<f64>,
    pub colors: Option<Colors>,
}

pub struct State {
    file: PathBuf,
    pub layout: Mutex<Layout>,
    /// Une mise en page a déjà été enregistrée (sinon : premier lancement, hauteur ajustée au contenu)
    saved: AtomicBool,
    last_blur: Mutex<Option<Instant>>,
    last_save: Mutex<Option<Instant>>,
    /// Incrémenté à chaque affichage : annule une destruction programmée
    generation: AtomicU64,
    visible: AtomicBool,
    told_about_tray: AtomicBool,
}

pub fn is_hex(v: &str) -> bool {
    v.len() == 7 && v.starts_with('#') && v[1..].chars().all(|c| c.is_ascii_hexdigit())
}
fn color(hex: &str) -> Option<Color> {
    is_hex(hex).then(|| {
        let n = u32::from_str_radix(&hex[1..], 16).unwrap_or(0);
        Color((n >> 16) as u8, (n >> 8) as u8, n as u8, 255)
    })
}
const LIGHT: (&str, &str) = ("#f5f5f2", "#16181d");

impl State {
    pub fn load(dir: &Path) -> State {
        let file = dir.join("window.json");
        let layout: Option<Layout> = std::fs::read(&file)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok());
        State {
            file,
            saved: AtomicBool::new(layout.as_ref().is_some_and(|l| l.width.is_some())),
            layout: Mutex::new(layout.unwrap_or_default()),
            last_blur: Mutex::new(None),
            last_save: Mutex::new(None),
            generation: AtomicU64::new(0),
            visible: AtomicBool::new(false),
            told_about_tray: AtomicBool::new(false),
        }
    }
    fn write(&self) {
        let l = self.layout.lock().unwrap().clone();
        let _ = write_atomic(
            &self.file,
            serde_json::to_string(&l).unwrap_or_default().as_bytes(),
        );
        *self.last_save.lock().unwrap() = Some(Instant::now());
        self.saved.store(true, Ordering::SeqCst);
    }
    pub fn colors(&self) -> (String, String) {
        match &self.layout.lock().unwrap().colors {
            Some(c) if is_hex(&c.bg) && is_hex(&c.ink) => (c.bg.clone(), c.ink.clone()),
            _ => (LIGHT.0.into(), LIGHT.1.into()),
        }
    }
    pub fn set_colors(&self, bg: &str, ink: &str) {
        self.layout.lock().unwrap().colors = Some(Colors {
            bg: bg.into(),
            ink: ink.into(),
        });
        self.write();
    }
    pub fn zoom(&self) -> f64 {
        self.layout.lock().unwrap().zoom.unwrap_or(1.0)
    }
}

fn state(app: &AppHandle) -> Option<tauri::State<'_, SharedState>> {
    app.try_state::<SharedState>()
}
pub fn get(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(LABEL)
}
pub fn visible(app: &AppHandle) -> bool {
    state(app).is_some_and(|s| s.window.visible.load(Ordering::SeqCst))
}
/// La fenêtre est sous les yeux de l'utilisateur (visible et au premier plan)
pub fn foreground(app: &AppHandle) -> bool {
    visible(app) && get(app).and_then(|w| w.is_focused().ok()).unwrap_or(false)
}

/// Affiche la fenêtre (la recrée si elle a été détruite). Elle apparaît quand l'interface est prête.
pub fn show(app: &AppHandle) {
    let Some(s) = state(app) else { return };
    s.window.generation.fetch_add(1, Ordering::SeqCst);
    match get(app) {
        Some(w) => {
            let _ = w.unminimize();
            let _ = w.show();
            let _ = w.set_focus();
            s.window.visible.store(true, Ordering::SeqCst);
        }
        None => create(app),
    }
    s.worker.refresh(); // données fraîches à l'ouverture
}

/// Appelé quand l'interface a chargé ses données : la fenêtre s'affiche sans éclair ni page vide
pub fn reveal(app: &AppHandle) {
    let (Some(s), Some(w)) = (state(app), get(app)) else {
        return;
    };
    if !s.window.visible.swap(true, Ordering::SeqCst) {
        let _ = w.show();
        let _ = w.set_focus();
    }
}

pub fn hide(app: &AppHandle) {
    let Some(s) = state(app) else { return };
    let Some(w) = get(app) else { return };
    save_bounds(app, &w, true);
    let _ = w.hide();
    s.window.visible.store(false, Ordering::SeqCst);
    if !s.window.told_about_tray.swap(true, Ordering::SeqCst) {
        let t = s.text.lock().unwrap();
        let (title, body) = (
            t.t("notif.stillRunning", &[]),
            t.t("notif.stillRunningBody", &[]),
        );
        drop(t);
        worker::notify(app, &title, &body);
    }
    // Fenêtre toujours cachée 30 s plus tard : détruite, la mémoire du moteur web est rendue à Windows
    let generation = s.window.generation.load(Ordering::SeqCst);
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(DESTROY_AFTER);
        let Some(s) = state(&app) else { return };
        if s.window.generation.load(Ordering::SeqCst) == generation
            && !s.window.visible.load(Ordering::SeqCst)
        {
            if let Some(w) = get(&app) {
                let _ = w.destroy();
            }
        }
    });
}

/// Clic sur l'icône près de l'horloge ou raccourci : cache la fenêtre si elle est au premier plan, sinon l'affiche.
/// Cliquer sur l'icône retire le focus à la fenêtre juste avant : un « blur » très récent compte comme premier plan.
pub fn toggle(app: &AppHandle) {
    let Some(s) = state(app) else { return };
    let recent_blur = s
        .window
        .last_blur
        .lock()
        .unwrap()
        .is_some_and(|t| t.elapsed() < Duration::from_millis(400));
    let focused = get(app).and_then(|w| w.is_focused().ok()).unwrap_or(false);
    if visible(app) && (focused || recent_blur) {
        hide(app);
    } else {
        show(app);
    }
}

fn initial_bounds(app: &AppHandle, s: &State) -> (f64, f64, Option<(f64, f64)>, f64) {
    let l = s.layout.lock().unwrap().clone();
    let monitors = app.available_monitors().unwrap_or_default();
    let primary = app
        .primary_monitor()
        .ok()
        .flatten()
        .or_else(|| monitors.first().cloned());
    let (mx, my, mw, mh) = primary
        .map(|m| {
            let f = m.scale_factor();
            let a = m.work_area();
            (
                a.position.x as f64 / f,
                a.position.y as f64 / f,
                a.size.width as f64 / f,
                a.size.height as f64 / f,
            )
        })
        .unwrap_or((0.0, 0.0, 1280.0, 800.0));
    // Petits écrans (portables à 125-150 %) : interface un peu plus dense pour tout voir sans défiler
    let zoom = l
        .zoom
        .unwrap_or_else(|| ((mh / 900.0 * 20.0).round() / 20.0).clamp(0.8, 1.0));
    if let (Some(w), Some(h)) = (l.width, l.height) {
        // Position ignorée si elle tombe hors des écrans actuels (écran externe débranché…)
        let pos = match (l.x, l.y) {
            (Some(x), Some(y)) => monitors
                .iter()
                .any(|m| {
                    let f = m.scale_factor();
                    let a = m.work_area();
                    let (ax, ay, aw, ah) = (
                        a.position.x as f64 / f,
                        a.position.y as f64 / f,
                        a.size.width as f64 / f,
                        a.size.height as f64 / f,
                    );
                    x < ax + aw - 80.0 && x + w > ax + 80.0 && y >= ay - 10.0 && y < ay + ah - 80.0
                })
                .then_some((x, y)),
            _ => None,
        };
        return (w, h, pos, zoom);
    }
    let w = (1240.0 * zoom + 40.0).min(mw - 64.0).round();
    let h = (mh * 0.92).min(900.0).round();
    (
        w,
        h,
        Some((mx + ((mw - w) / 2.0).round(), my + ((mh - h) / 2.0).round())),
        zoom,
    )
}

fn create(app: &AppHandle) {
    let Some(s) = state(app) else { return };
    let (w, h, pos, zoom) = initial_bounds(app, &s.window);
    s.window.layout.lock().unwrap().zoom = Some(zoom);
    let (bg, _) = s.window.colors();
    let mut b = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("index.html".into()))
        .title("PrimaPorts")
        .inner_size(w, h)
        .min_inner_size(420.0, 480.0)
        .decorations(false)
        .visible(false)
        // Glisser-déposer HTML (schéma du PC) au lieu du dépôt de fichiers de Tauri
        .disable_drag_drop_handler()
        // L'interface ne quitte jamais ses propres pages (un lien ou un fichier glissé n'est pas ouvert)
        .on_navigation(|url| {
            matches!(url.scheme(), "tauri" | "http" | "https")
                && url
                    .host_str()
                    .is_some_and(|h| h == "tauri.localhost" || h == "localhost")
        });
    if let Some(c) = color(&bg) {
        b = b.background_color(c);
    }
    if let Some((x, y)) = pos {
        b = b.position(x, y);
    } else {
        b = b.center();
    }
    let Ok(win) = b.build() else { return };
    if let Some(icon) = crate::icon::window_icon(app) {
        let _ = win.set_icon(icon);
    }
    let _ = win.set_zoom(zoom);
    if s.window.layout.lock().unwrap().maximized {
        let _ = win.maximize();
    }
    let handle = app.clone();
    win.on_window_event(move |e| match e {
        // Fermer = cacher près de l'horloge ; « Quitter » est dans le menu de l'icône
        WindowEvent::CloseRequested { api, .. } => {
            let quitting = state(&handle).is_some_and(|s| s.quitting.load(Ordering::SeqCst));
            if !quitting {
                api.prevent_close();
                hide(&handle);
            }
        }
        WindowEvent::Moved(_) | WindowEvent::Resized(_) => {
            if let Some(w) = get(&handle) {
                save_bounds(&handle, &w, false);
            }
        }
        WindowEvent::Focused(false) => {
            if let Some(s) = state(&handle) {
                *s.window.last_blur.lock().unwrap() = Some(Instant::now());
            }
        }
        WindowEvent::Destroyed => {
            if let Some(s) = state(&handle) {
                s.window.visible.store(false, Ordering::SeqCst);
            }
        }
        _ => {}
    });
    // Filet de sécurité : si l'interface tarde à se signaler, la fenêtre s'affiche quand même
    let app = app.clone();
    let generation = s.window.generation.load(Ordering::SeqCst);
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(2500));
        if state(&app).is_some_and(|s| s.window.generation.load(Ordering::SeqCst) == generation) {
            reveal(&app);
        }
    });
}

/// Mémorise taille et position (au plus deux fois par seconde pendant un déplacement ; tout de suite si `now`)
fn save_bounds(app: &AppHandle, w: &WebviewWindow, now: bool) {
    let Some(s) = state(app) else { return };
    let maximized = w.is_maximized().unwrap_or(false);
    let minimized = w.is_minimized().unwrap_or(false);
    {
        let mut l = s.window.layout.lock().unwrap();
        l.maximized = maximized;
        if !maximized && !minimized {
            let f = w.scale_factor().unwrap_or(1.0);
            if let (Ok(p), Ok(sz)) = (w.outer_position(), w.inner_size()) {
                l.x = Some((p.x as f64 / f).round());
                l.y = Some((p.y as f64 / f).round());
                l.width = Some((sz.width as f64 / f).round());
                l.height = Some((sz.height as f64 / f).round());
            }
        }
    }
    let recent = s
        .window
        .last_save
        .lock()
        .unwrap()
        .is_some_and(|t| t.elapsed() < Duration::from_millis(500));
    if now || !recent {
        s.window.write();
    }
}

/// Hauteur du contenu mesurée par l'interface : au premier lancement, la fenêtre s'y ajuste
pub fn fit_to_content(app: &AppHandle, css_height: f64) {
    let (Some(s), Some(w)) = (state(app), get(app)) else {
        return;
    };
    if s.window.saved.load(Ordering::SeqCst)
        || w.is_maximized().unwrap_or(false)
        || !(css_height > 0.0 && css_height < 20000.0)
    {
        return;
    }
    let Ok(Some(m)) = w.current_monitor() else {
        return;
    };
    let f = m.scale_factor();
    let a = m.work_area();
    let (ay, ah) = (a.position.y as f64 / f, a.size.height as f64 / f);
    let width = w
        .inner_size()
        .map(|sz| sz.width as f64 / f)
        .unwrap_or(1000.0);
    let h = (css_height * s.window.zoom())
        .ceil()
        .clamp(480.0, ah - 24.0);
    let _ = w.set_size(LogicalSize::new(width, h));
    if let Ok(p) = w.outer_position() {
        let _ = w.set_position(LogicalPosition::new(
            p.x as f64 / f,
            (ay + ((ah - h) / 2.0).round()).clamp(ay, ay + ah - h),
        ));
    }
    save_bounds(app, &w, true);
}

/// Ctrl + / Ctrl - / Ctrl 0 : zoom de l'interface, mémorisé
pub fn set_zoom(app: &AppHandle, step: &str) -> f64 {
    let Some(s) = state(app) else { return 1.0 };
    let z = s.window.zoom();
    let z = match step {
        "in" => z + 0.05,
        "out" => z - 0.05,
        _ => 1.0,
    };
    let z = ((z * 20.0).round() / 20.0).clamp(0.7, 1.5);
    s.window.layout.lock().unwrap().zoom = Some(z);
    if let Some(w) = get(app) {
        let _ = w.set_zoom(z);
    }
    s.window.write();
    z
}

/// Fond de la fenêtre accordé à l'apparence choisie (pas d'éclair blanc au démarrage en thème sombre)
pub fn set_theme(app: &AppHandle, bg: &str, ink: &str) {
    let Some(s) = state(app) else { return };
    if !(is_hex(bg) && is_hex(ink)) {
        return;
    }
    s.window.set_colors(bg, ink);
    if let (Some(w), Some(c)) = (get(app), color(bg)) {
        let _ = w.set_background_color(Some(c));
    }
}
