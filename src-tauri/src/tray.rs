//! Icône près de l'horloge : clic = afficher / cacher ; clic droit = menu (ouvrir, réanalyser, démarrage, quitter).
use crate::{os, window, SharedState};
use std::sync::atomic::{AtomicUsize, Ordering};
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

const ID: &str = "main";
static LAST_COUNT: AtomicUsize = AtomicUsize::new(usize::MAX);

fn menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let s = app.state::<SharedState>();
    let t = s.text.lock().unwrap();
    let open = MenuItem::with_id(app, "open", t.t("tray.open", &[]), true, None::<&str>)?;
    let refresh = MenuItem::with_id(app, "refresh", t.t("tray.refresh", &[]), true, None::<&str>)?;
    let login = CheckMenuItem::with_id(
        app,
        "login",
        t.t("tray.login", &[]),
        true,
        os::open_at_login(),
        None::<&str>,
    )?;
    let quit = MenuItem::with_id(app, "quit", t.t("tray.quit", &[]), true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    Menu::with_items(app, &[&open, &refresh, &sep1, &login, &sep2, &quit])
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    crate::icon::load(app);
    TrayIconBuilder::with_id(ID)
        .icon(crate::icon::tray_icon(app))
        .tooltip("PrimaPorts")
        .menu(&menu(app)?)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                window::toggle(tray.app_handle());
            }
        })
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => window::show(app),
            "refresh" => app.state::<SharedState>().worker.refresh(),
            "login" => {
                os::set_open_at_login(!os::open_at_login());
                refresh_menu(app);
            }
            "quit" => {
                app.state::<SharedState>()
                    .quitting
                    .store(true, Ordering::SeqCst);
                app.exit(0);
            }
            _ => {}
        })
        .build(app)?;
    Ok(())
}

/// Menu reconstruit (changement de langue, démarrage avec Windows modifié depuis la fenêtre)
pub fn refresh_menu(app: &AppHandle) {
    if let (Some(tray), Ok(m)) = (app.tray_by_id(ID), menu(app)) {
        let _ = tray.set_menu(Some(m));
    }
    LAST_COUNT.store(usize::MAX, Ordering::SeqCst);
}

/// Infobulle « PrimaPorts — 3 ports actifs », mise à jour seulement quand le nombre change
pub fn update_tooltip(app: &AppHandle, n: usize) {
    if LAST_COUNT.swap(n, Ordering::SeqCst) == n {
        return;
    }
    let Some(tray) = app.tray_by_id(ID) else {
        return;
    };
    let s = app.state::<SharedState>();
    let text = s.text.lock().unwrap().t(
        if n > 1 {
            "tray.tooltipMany"
        } else {
            "tray.tooltip"
        },
        &[("n", n.to_string())],
    );
    let _ = tray.set_tooltip(Some(text));
}
