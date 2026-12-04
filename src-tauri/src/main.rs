//! PrimaPorts — application de bureau (Tauri 2 + cœur Rust).
//!
//! Pour consommer le moins possible :
//! - aucun PowerShell, aucune requête WMI : la collecte appelle directement Windows (quelques dizaines de ms) ;
//! - aucune analyse à intervalle court : Windows signale lui-même chaque branchement ;
//! - fenêtre cachée = fenêtre détruite au bout de 30 s : il ne reste que ce petit programme près de l'horloge,
//!   le moteur web (WebView2) n'est relancé qu'à la réouverture.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod icon;
mod os;
mod tray;
mod window;
mod worker;

use primaports_core::engine::Engine;
use primaports_core::text::{Lang, Text};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{Manager, RunEvent};

/// État partagé par les commandes, le menu de l'icône et le fil de collecte
pub struct Shared {
    pub engine: Mutex<Engine>,
    pub text: Mutex<Text>,
    pub worker: worker::Worker,
    pub window: window::State,
    pub quitting: AtomicBool,
}

impl Shared {
    pub fn lang(&self) -> Lang {
        self.text.lock().unwrap().lang
    }
    /// Langue effective : réglage explicite, sinon celle de Windows
    pub fn apply_lang(&self) {
        let pref = self.engine.lock().unwrap().settings.lang.clone();
        *self.text.lock().unwrap() = Text::new(Lang::resolve(&pref, &os::locale()));
    }
}

pub type SharedState = Arc<Shared>;

fn main() {
    let start_hidden = std::env::args().any(|a| a == "--hidden");
    let dir = os::data_dir();

    tauri::Builder::default()
        // Une seule instance : relancer PrimaPorts affiche la fenêtre existante
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| window::show(app)))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .setup(move |app| {
            let engine = Engine::open(&dir);
            let shared = Arc::new(Shared {
                engine: Mutex::new(engine),
                text: Mutex::new(Text::new(Lang::En)),
                worker: worker::Worker::start(app.handle().clone()),
                window: window::State::load(&dir),
                quitting: AtomicBool::new(false),
            });
            shared.apply_lang();
            app.manage(shared.clone());
            tray::create(app.handle())?;
            commands::restore_shortcut(app.handle());
            shared.worker.refresh();
            if !start_hidden {
                window::show(app.handle());
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_state,
            commands::refresh,
            commands::net_stats,
            commands::power_now,
            commands::set_output,
            commands::set_measured,
            commands::set_charger,
            commands::clear_history,
            commands::set_open_at_login,
            commands::set_theme,
            commands::set_app_icon,
            commands::set_lang,
            commands::set_pref,
            commands::set_name,
            commands::set_muted,
            commands::dismiss_advice,
            commands::restore_advice,
            commands::eject,
            commands::save_file,
            commands::report_content_height,
            commands::window_action,
            commands::set_zoom,
        ])
        .build(tauri::generate_context!())
        .expect("PrimaPorts n'a pas pu démarrer")
        .run(|app, event| {
            // Toutes les fenêtres fermées (ou détruites pour libérer la mémoire) : PrimaPorts reste près de l'horloge
            if let RunEvent::ExitRequested { api, code, .. } = event {
                let quitting = app.try_state::<SharedState>().is_some_and(|s| s.quitting.load(Ordering::SeqCst));
                if code.is_none() && !quitting {
                    api.prevent_exit();
                }
            }
        });
}
