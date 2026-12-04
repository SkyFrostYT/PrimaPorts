//! Fil de collecte : il dort tant que Windows ne signale rien.
//! - un événement (branchement, secteur, réseau, jack) programme une collecte 0,8 s plus tard, pour regrouper les
//!   rafales (un appareil USB crée souvent plusieurs interfaces d'un coup) ;
//! - après un changement d'alimentation, Windows met quelques secondes à mesurer la puissance : seconde collecte à 8 s ;
//! - filet de sécurité (Bluetooth, batterie) : une collecte toutes les 30 s fenêtre ouverte, toutes les 5 min sinon.
use crate::{tray, window, SharedState};
use primaports_core::model::{Advice, Snapshot};
use serde_json::{json, Value};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;

#[cfg(windows)]
use primaports_core::{collect::Collector, watch, win};

const DEBOUNCE: Duration = Duration::from_millis(800);
const POWER_SETTLE: Duration = Duration::from_secs(8);
const TICK_VISIBLE: Duration = Duration::from_secs(30);
const TICK_HIDDEN: Duration = Duration::from_secs(300);

#[derive(Clone, Debug, serde::Serialize)]
pub struct EjectResult {
    pub ok: bool,
    pub code: u32,
    pub veto: i32,
    #[serde(rename = "vetoName")]
    pub veto_name: String,
}

enum Req {
    Now(Option<Sender<Result<Snapshot, String>>>),
    Changed { power: bool },
    Eject(String, Sender<EjectResult>),
}

pub struct Worker {
    tx: Sender<Req>,
}

impl Worker {
    pub fn start(app: AppHandle) -> Worker {
        let (tx, rx) = channel();
        #[cfg(windows)]
        {
            let w = tx.clone();
            watch::start(move |c| {
                let _ = w.send(Req::Changed {
                    power: c == watch::Change::Power,
                });
            });
        }
        std::thread::Builder::new()
            .name("primaports-collect".into())
            .spawn(move || run(app, rx))
            .expect("fil de collecte");
        Worker { tx }
    }

    /// Collecte dès que possible (sans attendre le résultat)
    pub fn refresh(&self) {
        let _ = self.tx.send(Req::Now(None));
    }

    /// Collecte et attend le résultat (30 s au plus)
    pub fn refresh_wait(&self) -> Result<Snapshot, String> {
        let (tx, rx) = channel();
        self.tx
            .send(Req::Now(Some(tx)))
            .map_err(|_| "collector-stopped".to_string())?;
        rx.recv_timeout(Duration::from_secs(30))
            .map_err(|_| "collector-timeout".to_string())?
    }

    /// Éjecte l'appareil USB indiqué (identifiant venu du collecteur, jamais de l'interface)
    pub fn eject(&self, target: String) -> Result<EjectResult, String> {
        let (tx, rx) = channel();
        self.tx
            .send(Req::Eject(target, tx))
            .map_err(|_| "collector-stopped".to_string())?;
        rx.recv_timeout(Duration::from_secs(30))
            .map_err(|_| "collector-timeout".to_string())
    }
}

#[cfg(windows)]
fn do_eject(target: &str) -> EjectResult {
    let r = win::eject(target);
    EjectResult {
        ok: r.ok,
        code: r.code,
        veto: r.veto,
        veto_name: r.veto_name,
    }
}
#[cfg(not(windows))]
fn do_eject(_: &str) -> EjectResult {
    EjectResult {
        ok: false,
        code: 13,
        veto: 0,
        veto_name: String::new(),
    }
}

#[cfg(windows)]
struct Source(Collector);
#[cfg(windows)]
impl Source {
    fn new() -> Self {
        Source(Collector::new())
    }
    fn collect(&mut self) -> Snapshot {
        self.0.collect()
    }
}
#[cfg(not(windows))]
struct Source;
#[cfg(not(windows))]
impl Source {
    fn new() -> Self {
        Source
    }
    fn collect(&mut self) -> Snapshot {
        Snapshot {
            generated_at: primaports_core::model::now_iso(),
            ..Default::default()
        }
    }
}

fn run(app: AppHandle, rx: Receiver<Req>) {
    let mut source = Source::new();
    let mut waiters: Vec<Sender<Result<Snapshot, String>>> = Vec::new();
    let mut due: Option<Instant> = None;
    let mut recheck: Option<Instant> = None;
    let mut last: Option<Instant> = None;
    loop {
        let tick = if window::visible(&app) {
            TICK_VISIBLE
        } else {
            TICK_HIDDEN
        };
        let fallback = last.map(|l| l + tick);
        let next = [due, recheck, fallback].into_iter().flatten().min();
        let first = match next {
            Some(t) => rx.recv_timeout(t.saturating_duration_since(Instant::now())),
            None => rx.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        let mut now = false;
        let mut msgs = Vec::new();
        match first {
            Ok(m) => msgs.push(m),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        msgs.extend(rx.try_iter());
        for m in msgs {
            match m {
                Req::Now(w) => {
                    now = true;
                    waiters.extend(w);
                }
                Req::Changed { power } => {
                    due.get_or_insert(Instant::now() + DEBOUNCE);
                    if power {
                        recheck = Some(Instant::now() + POWER_SETTLE);
                    }
                }
                Req::Eject(target, reply) => {
                    let r = do_eject(&target);
                    // Le disque disparaît : on n'attend pas l'événement Windows pour mettre l'affichage à jour
                    if r.ok {
                        due = Some(Instant::now() + Duration::from_millis(600));
                    }
                    let _ = reply.send(r);
                }
            }
        }
        let t = Instant::now();
        let fire = now
            || due.is_some_and(|d| d <= t)
            || recheck.is_some_and(|d| d <= t)
            || fallback.is_some_and(|d| d <= t);
        if !fire {
            continue;
        }
        if recheck.is_some_and(|d| d <= t) {
            recheck = None;
        }
        due = None;
        let snap = source.collect();
        last = Some(Instant::now());
        publish(&app, snap, &mut waiters);
    }
}

/// Intègre la collecte, prévient la fenêtre, met à jour l'icône, envoie les notifications
fn publish(app: &AppHandle, snap: Snapshot, waiters: &mut Vec<Sender<Result<Snapshot, String>>>) {
    let Some(shared) = app.try_state::<SharedState>() else {
        for w in waiters.drain(..) {
            let _ = w.send(Err("collector-unavailable".into()));
        }
        return;
    };
    let (snapshot, events) = {
        let mut e = shared.engine.lock().unwrap();
        let events = e.apply(snap);
        (e.snapshot.clone().unwrap_or_default(), events)
    };
    emit(app, &snapshot, &events);
    for w in waiters.drain(..) {
        let _ = w.send(Ok(snapshot.clone()));
    }
    tray::update_tooltip(app, snapshot.devices.len());
    // Notification Windows quand la fenêtre n'est pas sous les yeux
    if !events.is_empty() && !window::foreground(app) {
        notify_events(app, &shared, &snapshot, &events);
    }
}

pub fn emit(app: &AppHandle, snapshot: &Snapshot, events: &[Value]) {
    if app.get_webview_window("main").is_some() {
        let _ = app.emit(
            "snapshot",
            json!({ "snapshot": snapshot, "events": events }),
        );
    }
}

/// Branchements à signaler, selon les réglages : appareils silencieux ignorés ; un appareil ralenti ou une prise
/// trop sollicitée ajoute son conseil (ou le notifie seul si les branchements ne sont pas notifiés).
fn notify_events(app: &AppHandle, shared: &SharedState, s: &Snapshot, events: &[Value]) {
    let messages: Vec<(String, String)> = {
        let e = shared.engine.lock().unwrap();
        let p = &e.settings;
        if !p.notify {
            return;
        }
        let advice: Vec<&Advice> = if p.advice && p.notify_advice {
            s.advice
                .iter()
                .filter(|a| !p.dismissed.contains(&a.key))
                .collect()
        } else {
            vec![]
        };
        let text = shared.text.lock().unwrap();
        // Station d'accueil branchée ou débranchée : une seule notification, pas une par appareil qu'elle porte
        let docks: Vec<(&str, &str)> = events
            .iter()
            .filter(|e| e["category"] == "dock")
            .filter_map(|e| Some((e["id"].as_str()?, e["type"].as_str()?)))
            .collect();
        events
            .iter()
            .filter(|ev| !p.muted.iter().any(|m| ev["id"].as_str() == Some(m)))
            .filter(|ev| {
                !docks.iter().any(|(id, kind)| {
                    ev["dock"].as_str() == Some(id) && ev["type"].as_str() == Some(kind)
                })
            })
            .take(3)
            .filter_map(|ev| {
                let id = ev["id"].as_str().unwrap_or("");
                let d = (ev["type"] == "added").then(|| s.device(id)).flatten();
                let tip = d
                    .and_then(|d| {
                        advice.iter().find(|a| {
                            a.device_id.as_deref() == Some(&d.id)
                                || (a.kind == "power"
                                    && d.port_ref.is_some()
                                    && a.port_ref == d.port_ref)
                        })
                    })
                    .map(|a| text.advice(a, s));
                let name = text.event_name(ev);
                if p.notify_plug {
                    let port = text.event_port(ev);
                    let mut body = text.t(
                        &format!("ev.{}", ev["type"].as_str().unwrap_or("added")),
                        &[],
                    );
                    if !port.is_empty() {
                        body.push_str(&format!(" · {port}"));
                    }
                    if let Some((title, _)) = &tip {
                        body.push_str(&format!("\n{title}"));
                    }
                    Some((name, body))
                } else {
                    tip.map(|(title, text)| (format!("{title} · {name}"), text))
                }
            })
            .collect()
    };
    for (title, body) in messages {
        notify(app, &title, &body);
    }
}

pub fn notify(app: &AppHandle, title: &str, body: &str) {
    let _ = app.notification().builder().title(title).body(body).show();
}
