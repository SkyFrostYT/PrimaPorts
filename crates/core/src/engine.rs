//! Moteur : réglages, préférences, surnoms, journal des branchements, estimation de la consommation.
//! Même format de fichiers que PrimaPorts 1.x (`%APPDATA%\PrimaPorts\settings.json` et `history.json`) :
//! le journal et les réglages sont repris tels quels.
use crate::model::{iso_from_ms, now_ms, Snapshot};
use crate::ports;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

const WEEK_MS: i64 = 7 * 24 * 3600 * 1000;
/// Une mesure de consommation retenue toutes les 2 minutes au plus
const DRAW_EVERY_MS: i64 = 2 * 60 * 1000;
const HISTORY_MAX: usize = 500;
const MAX_NAME: usize = 60;
const MAX_ENTRIES: usize = 500;
/// Raccourcis globaux proposés (format des accélérateurs Electron / Tauri)
pub const SHORTCUTS: [&str; 3] = ["CommandOrControl+Alt+P", "CommandOrControl+Shift+P", "Alt+Shift+P"];
const BOOL_PREFS: [&str; 4] = ["notify", "notifyPlug", "notifyAdvice", "advice"];

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.chars().count() <= 512
}

#[derive(Clone, Debug, PartialEq)]
pub struct Draw {
    pub w: f64,
    pub at: i64,
}

/// Réglages enregistrés. Les clés inconnues (versions futures) sont conservées telles quelles.
#[derive(Clone, Debug)]
pub struct Settings {
    pub charger_w: Option<f64>,
    pub draws: Vec<Draw>,
    pub lang: String,
    pub notify: bool,
    pub notify_plug: bool,
    pub notify_advice: bool,
    pub advice: bool,
    pub shortcut: Option<String>,
    pub names: BTreeMap<String, String>,
    pub muted: Vec<String>,
    pub dismissed: Vec<String>,
    /// Sortie vidéo → (prise, indiquée par l'utilisateur ?) : voir `ports::Memory`
    pub outputs: BTreeMap<String, (String, bool)>,
    /// Modèle d'écran → (consommation mesurée en watts, date)
    pub measured: BTreeMap<String, (f64, String)>,
    extra: Map<String, Value>,
}

fn valid_output(key: &str) -> bool {
    (1..=32).contains(&key.len()) && key.chars().all(|c| c.is_ascii_alphanumeric())
}
fn valid_target(to: &str) -> bool {
    to == "other" || ((to.starts_with("port:") || to.starts_with("dock:")) && to.len() > 5 && valid_id(to))
}
const MAX_SCREEN_W: f64 = 200.0;

impl Default for Settings {
    fn default() -> Self {
        Settings::from_value(Value::Null)
    }
}

impl Settings {
    /// Lit des réglages en ne gardant que ce qui est valide (fichier abîmé ou modifié à la main)
    pub fn from_value(v: Value) -> Self {
        let mut m = match v {
            Value::Object(m) => m,
            _ => Map::new(),
        };
        let flag = |m: &mut Map<String, Value>, k: &str| m.remove(k).and_then(|v| v.as_bool()).unwrap_or(true);
        let ids = |m: &mut Map<String, Value>, k: &str| -> Vec<String> {
            match m.remove(k) {
                Some(Value::Array(a)) => a.into_iter().filter_map(|x| x.as_str().map(String::from)).filter(|s| valid_id(s)).take(MAX_ENTRIES).collect(),
                _ => vec![],
            }
        };
        let charger_w = m.remove("chargerW").and_then(|v| v.as_f64()).filter(|w| (5.0..=300.0).contains(w));
        let draws = match m.remove("draws") {
            Some(Value::Array(a)) => a
                .iter()
                .filter_map(|d| Some(Draw { w: d.get("w")?.as_f64()?, at: d.get("at")?.as_f64()? as i64 }))
                .filter(|d| d.w > 0.0)
                .collect(),
            _ => vec![],
        };
        let lang = match m.remove("lang").as_ref().and_then(|v| v.as_str()) {
            Some(l @ ("fr" | "en")) => l.to_string(),
            _ => "auto".into(),
        };
        let shortcut = m.remove("shortcut").and_then(|v| v.as_str().map(String::from)).filter(|s| SHORTCUTS.contains(&s.as_str()));
        let names = match m.remove("names") {
            Some(Value::Object(n)) => n
                .into_iter()
                .filter_map(|(k, v)| Some((k, v.as_str()?.to_string())))
                .filter(|(k, v)| valid_id(k) && !v.trim().is_empty() && v.chars().count() <= MAX_NAME)
                .take(MAX_ENTRIES)
                .collect(),
            _ => BTreeMap::new(),
        };
        let outputs = match m.remove("outputs") {
            Some(Value::Object(o)) => o
                .into_iter()
                .filter_map(|(k, v)| Some((k, (v.get("to")?.as_str()?.to_string(), v.get("user").and_then(Value::as_bool).unwrap_or(false)))))
                .filter(|(k, (to, _))| valid_output(k) && valid_target(to))
                .take(MAX_ENTRIES)
                .collect(),
            _ => BTreeMap::new(),
        };
        let measured = match m.remove("measured") {
            Some(Value::Object(o)) => o
                .into_iter()
                .filter_map(|(k, v)| Some((k, (v.get("w")?.as_f64()?, v.get("at").and_then(Value::as_str).unwrap_or("").to_string()))))
                .filter(|(k, (w, _))| valid_id(k) && k.len() <= 64 && (0.0..=MAX_SCREEN_W).contains(w))
                .take(MAX_ENTRIES)
                .collect(),
            _ => BTreeMap::new(),
        };
        Settings {
            outputs,
            measured,
            charger_w,
            draws,
            lang,
            notify: flag(&mut m, "notify"),
            notify_plug: flag(&mut m, "notifyPlug"),
            notify_advice: flag(&mut m, "notifyAdvice"),
            advice: flag(&mut m, "advice"),
            shortcut,
            names,
            muted: ids(&mut m, "muted"),
            dismissed: ids(&mut m, "dismissed"),
            extra: m,
        }
    }

    pub fn to_value(&self) -> Value {
        let mut m = self.extra.clone();
        m.insert("chargerW".into(), json!(self.charger_w));
        m.insert("draws".into(), Value::Array(self.draws.iter().map(|d| json!({ "w": d.w, "at": d.at })).collect()));
        m.insert("lang".into(), json!(self.lang));
        m.insert("notify".into(), json!(self.notify));
        m.insert("notifyPlug".into(), json!(self.notify_plug));
        m.insert("notifyAdvice".into(), json!(self.notify_advice));
        m.insert("advice".into(), json!(self.advice));
        m.insert("shortcut".into(), json!(self.shortcut));
        m.insert("names".into(), json!(self.names));
        m.insert("muted".into(), json!(self.muted));
        m.insert("dismissed".into(), json!(self.dismissed));
        m.insert("outputs".into(), Value::Object(self.outputs.iter().map(|(k, (to, user))| (k.clone(), json!({ "to": to, "user": user }))).collect()));
        m.insert("measured".into(), Value::Object(self.measured.iter().map(|(k, (w, at))| (k.clone(), json!({ "w": w, "at": at }))).collect()));
        Value::Object(m)
    }
}

/// Lecture tolérante : fichier, sinon sa copie temporaire (arrêt pendant une écriture), sinon rien
fn read_json(file: &Path) -> Option<Value> {
    for f in [file.to_path_buf(), tmp_path(file)] {
        if let Some(v) = fs::read(&f).ok().and_then(|b| serde_json::from_slice::<Value>(strip_bom(&b)).ok()) {
            return Some(v);
        }
    }
    None
}
fn strip_bom(b: &[u8]) -> &[u8] {
    b.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(b)
}
fn tmp_path(file: &Path) -> PathBuf {
    let mut s = file.as_os_str().to_owned();
    s.push(".tmp");
    PathBuf::from(s)
}

/// Écrit dans un fichier temporaire puis le renomme : un arrêt brutal ne laisse jamais un JSON tronqué
pub fn write_atomic(file: &Path, data: &[u8]) -> std::io::Result<()> {
    let tmp = tmp_path(file);
    fs::write(&tmp, data)?;
    if fs::rename(&tmp, file).is_err() {
        // Renommage refusé (antivirus qui tient le fichier…) : écriture directe
        fs::write(file, data)?;
        let _ = fs::remove_file(&tmp);
    }
    Ok(())
}

pub struct Engine {
    dir: PathBuf,
    pub snapshot: Option<Snapshot>,
    pub history: Vec<Value>,
    pub settings: Settings,
}

impl Engine {
    pub fn open(dir: impl Into<PathBuf>) -> Self {
        let dir = dir.into();
        let _ = fs::create_dir_all(&dir);
        let history = match read_json(&dir.join("history.json")) {
            Some(Value::Array(a)) => a.into_iter().filter(|e| e.is_object()).take(HISTORY_MAX).collect(),
            _ => vec![],
        };
        let settings = Settings::from_value(read_json(&dir.join("settings.json")).unwrap_or(Value::Null));
        Engine { dir, snapshot: None, history, settings }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }
    fn save_settings(&self) {
        let _ = write_atomic(&self.dir.join("settings.json"), serde_json::to_string_pretty(&self.settings.to_value()).unwrap_or_default().as_bytes());
    }
    fn save_history(&self) {
        let _ = write_atomic(&self.dir.join("history.json"), serde_json::to_string(&self.history).unwrap_or_default().as_bytes());
    }

    /// Intègre une nouvelle collecte : prises et conseils, surnoms, consommation estimée, branchements.
    /// Renvoie les événements (branché / débranché) depuis la collecte précédente.
    pub fn apply(&mut self, mut next: Snapshot) -> Vec<Value> {
        // Garde-fou : seuls les appareils réellement connectés et externes
        next.devices.retain(|d| d.status != "paired" && !d.tags.iter().any(|t| t == "internal" || t == "virtual"));
        let learned = ports::enrich_with(&mut next, &self.memory());
        self.learn(learned);
        self.apply_names(&mut next);
        self.enrich_power(&mut next, true);
        let events = match &self.snapshot {
            Some(prev) => diff(prev, &next),
            None => vec![],
        };
        if !events.is_empty() {
            let mut h = events.clone();
            h.append(&mut self.history);
            h.truncate(HISTORY_MAX);
            self.history = h;
            self.save_history();
        }
        self.snapshot = Some(next);
        events
    }

    fn memory(&self) -> ports::Memory {
        ports::Memory { outputs: self.settings.outputs.clone(), measured: self.settings.measured.clone() }
    }

    /// Mémorise les sorties vidéo reconnues sur un indice sûr (jamais à la place d'un choix de l'utilisateur)
    fn learn(&mut self, learned: Vec<(String, String)>) {
        let mut changed = false;
        for (out, to) in learned {
            if !valid_output(&out) || !valid_target(&to) {
                continue;
            }
            match self.settings.outputs.get(&out) {
                Some((_, true)) => continue,
                Some((t, false)) if *t == to => continue,
                None if self.settings.outputs.len() >= MAX_ENTRIES => continue,
                _ => {}
            }
            self.settings.outputs.insert(out, (to, false));
            changed = true;
        }
        if changed {
            self.save_settings();
        }
    }

    /// L'utilisateur indique où passe une sortie vidéo (`None` : laisser PrimaPorts deviner).
    /// Prise d'effet à la collecte suivante.
    pub fn set_output(&mut self, key: &str, to: Option<&str>) -> Result<Value, &'static str> {
        if !valid_output(key) || to.is_some_and(|t| !valid_target(t)) {
            return Err("invalid-output");
        }
        match to {
            None => {
                self.settings.outputs.remove(key);
            }
            Some(t) => {
                if !self.settings.outputs.contains_key(key) && self.settings.outputs.len() >= MAX_ENTRIES {
                    return Err("invalid-output");
                }
                self.settings.outputs.insert(key.into(), (t.into(), true));
            }
        }
        self.save_settings();
        Ok(self.prefs())
    }

    /// Consommation d'un modèle d'écran mesurée sur batterie (`None` : l'oublier). Prise d'effet à la collecte suivante.
    pub fn set_measured(&mut self, model: &str, w: Option<f64>) -> Result<Value, &'static str> {
        if !valid_id(model) || model.len() > 64 || w.is_some_and(|w| !(0.0..=MAX_SCREEN_W).contains(&w)) {
            return Err("invalid-measure");
        }
        match w {
            None => {
                self.settings.measured.remove(model);
            }
            Some(w) => {
                if !self.settings.measured.contains_key(model) && self.settings.measured.len() >= MAX_ENTRIES {
                    return Err("invalid-measure");
                }
                self.settings.measured.insert(model.into(), ((w * 10.0).round() / 10.0, crate::model::now_iso()));
            }
        }
        self.save_settings();
        Ok(self.prefs())
    }

    fn apply_names(&self, s: &mut Snapshot) {
        for d in &mut s.devices {
            d.alias = self.settings.names.get(&d.id).cloned();
        }
    }

    // Windows ne donne ni la puissance du chargeur (saisie par l'utilisateur) ni la consommation du PC sur
    // secteur : les consommations mesurées sur batterie servent à l'estimer.
    fn enrich_power(&mut self, s: &mut Snapshot, record: bool) {
        let p = &mut s.power;
        let now = now_ms();
        if record && !p.on_ac {
            if let Some(w) = p.draw_w.filter(|w| *w > 0.0) {
                if self.settings.draws.last().is_none_or(|l| now - l.at >= DRAW_EVERY_MS) {
                    self.settings.draws.push(Draw { w, at: now });
                    let n = self.settings.draws.len();
                    if n > 20 {
                        self.settings.draws.drain(..n - 20);
                    }
                    self.save_settings();
                }
            }
        }
        let mut recent: Vec<f64> = self.settings.draws.iter().filter(|d| now - d.at < WEEK_MS).map(|d| d.w).collect();
        recent.sort_by(|a, b| a.total_cmp(b));
        p.charger_w = self.settings.charger_w;
        if !recent.is_empty() {
            p.pc_estimate_w = Some((recent[recent.len() / 2] * 10.0).round() / 10.0); // médiane
            p.pc_estimate_at = self.settings.draws.last().map(|d| iso_from_ms(d.at));
        } else {
            p.pc_estimate_w = None;
            p.pc_estimate_at = None;
        }
    }

    /// Republie l'instantané courant après un changement de réglage (surnom, chargeur)
    fn refresh_current(&mut self) {
        if let Some(mut s) = self.snapshot.take() {
            self.apply_names(&mut s);
            self.enrich_power(&mut s, false);
            self.snapshot = Some(s);
        }
    }

    // ---------------------------------------------------------------- préférences
    pub fn prefs(&self) -> Value {
        let s = &self.settings;
        json!({
            "notify": s.notify, "notifyPlug": s.notify_plug, "notifyAdvice": s.notify_advice, "advice": s.advice,
            "shortcut": s.shortcut, "names": s.names, "muted": s.muted, "dismissed": s.dismissed,
            "outputs": s.outputs.iter().filter(|(_, (_, user))| *user).map(|(k, (to, _))| (k.clone(), json!(to))).collect::<Map<String, Value>>(),
        })
    }

    pub fn set_pref(&mut self, key: &str, value: &Value) -> Result<Value, &'static str> {
        if BOOL_PREFS.contains(&key) {
            let b = value.as_bool().ok_or("invalid-pref")?;
            let s = &mut self.settings;
            *match key {
                "notify" => &mut s.notify,
                "notifyPlug" => &mut s.notify_plug,
                "notifyAdvice" => &mut s.notify_advice,
                _ => &mut s.advice,
            } = b;
        } else if key == "shortcut" {
            self.settings.shortcut = match value {
                Value::Null => None,
                Value::String(v) if SHORTCUTS.contains(&v.as_str()) => Some(v.clone()),
                _ => return Err("invalid-pref"),
            };
        } else {
            return Err("invalid-pref");
        }
        self.save_settings();
        Ok(self.prefs())
    }

    /// Surnom d'un appareil (texte vide : nom d'origine)
    pub fn set_name(&mut self, id: &str, name: &str) -> Result<Value, &'static str> {
        if !valid_id(id) {
            return Err("invalid-name");
        }
        let clean: String = name.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
        let n = clean.split_whitespace().collect::<Vec<_>>().join(" ");
        if n.chars().count() > MAX_NAME {
            return Err("invalid-name");
        }
        if n.is_empty() {
            self.settings.names.remove(id);
        } else {
            if !self.settings.names.contains_key(id) && self.settings.names.len() >= MAX_ENTRIES {
                return Err("invalid-name");
            }
            self.settings.names.insert(id.into(), n);
        }
        self.save_settings();
        self.refresh_current();
        Ok(self.prefs())
    }

    fn toggle(&mut self, list: &str, id: &str, on: bool) -> Result<Value, &'static str> {
        if !valid_id(id) {
            return Err("invalid-id");
        }
        let v = if list == "muted" { &mut self.settings.muted } else { &mut self.settings.dismissed };
        v.retain(|x| x != id);
        if on {
            if v.len() >= MAX_ENTRIES {
                return Err("invalid-id");
            }
            v.push(id.into());
        }
        self.save_settings();
        Ok(self.prefs())
    }
    /// Plus de notification pour cet appareil
    pub fn set_muted(&mut self, id: &str, on: bool) -> Result<Value, &'static str> {
        self.toggle("muted", id, on)
    }
    /// Conseil masqué
    pub fn dismiss_advice(&mut self, key: &str) -> Result<Value, &'static str> {
        self.toggle("dismissed", key, true)
    }
    pub fn restore_advice(&mut self) -> Value {
        self.settings.dismissed.clear();
        self.save_settings();
        self.prefs()
    }

    pub fn set_charger(&mut self, w: Option<f64>) -> Result<Option<f64>, &'static str> {
        if let Some(v) = w {
            if !(v.is_finite() && (5.0..=300.0).contains(&v)) {
                return Err("charger-range");
            }
        }
        self.settings.charger_w = w;
        self.save_settings();
        self.refresh_current();
        Ok(w)
    }

    pub fn set_lang(&mut self, lang: &str) -> Result<String, &'static str> {
        if !["auto", "fr", "en"].contains(&lang) {
            return Err("invalid-lang");
        }
        self.settings.lang = lang.into();
        self.save_settings();
        Ok(lang.into())
    }

    pub fn clear_history(&mut self) {
        self.history.clear();
        self.save_history();
    }

    /// Appareil USB à éjecter pour un disque de l'instantané courant. L'interface ne donne que l'identifiant de
    /// l'appareil : l'appareil réellement éjecté vient du collecteur, jamais d'ailleurs.
    pub fn eject_target(&self, id: &str) -> Result<String, &'static str> {
        let d = self.snapshot.as_ref().and_then(|s| s.device(id)).ok_or("eject-unknown")?;
        match &d.eject {
            Some(e) if d.category == "storage" && e.len() > 4 && e.len() <= 512 && e[..4].eq_ignore_ascii_case("USB\\") && !e.contains(['\r', '\n', '\0']) => Ok(e.clone()),
            _ => Err("eject-unknown"),
        }
    }

    /// Conseils encore affichés (réglage « conseils » actif, conseil pas masqué)
    pub fn active_advice(&self) -> Vec<&crate::model::Advice> {
        match &self.snapshot {
            Some(s) if self.settings.advice => s.advice.iter().filter(|a| !self.settings.dismissed.contains(&a.key)).collect(),
            _ => vec![],
        }
    }
}

/// Branchements et débranchements entre deux collectes. L'événement garde de quoi afficher la prise dans
/// n'importe quelle langue, même après débranchement.
/// Connexions sans fil au réseau (Wi‑Fi, 4G/5G) : elles vont et viennent seules (veille, changement de réseau),
/// ce n'est pas un branchement. Ni événement, ni notification, ni ligne dans le journal.
fn quiet(d: &crate::model::Device) -> bool {
    matches!(d.connection.as_str(), "wifi" | "cellular")
}

pub fn diff(prev: &Snapshot, next: &Snapshot) -> Vec<Value> {
    let before: HashSet<&str> = prev.devices.iter().map(|d| d.id.as_str()).collect();
    let after: HashSet<&str> = next.devices.iter().map(|d| d.id.as_str()).collect();
    let mut ports: HashMap<&str, &crate::model::Port> = prev.ports.iter().map(|p| (p.id.as_str(), p)).collect();
    ports.extend(next.ports.iter().map(|p| (p.id.as_str(), p)));
    let ev = |kind: &str, d: &crate::model::Device| {
        let port = match d.port_ref.as_deref().and_then(|r| ports.get(r)) {
            Some(p) => json!({ "type": p.kind, "usb3": p.usb3, "n": p.n }),
            None => match &d.port_type {
                Some(t) => json!({ "type": t }),
                None => Value::Null,
            },
        };
        let mut e = json!({
            "time": next.generated_at, "type": kind, "id": d.id, "name": d.name, "nameKey": d.name_key,
            "category": d.category, "connection": d.connection, "port": port,
        });
        if let Some(a) = &d.alias {
            e["alias"] = json!(a);
        }
        if let Some(dock) = &d.dock {
            e["dock"] = json!(dock);
        }
        e
    };
    let mut out: Vec<Value> = next.devices.iter().filter(|d| !quiet(d) && !before.contains(d.id.as_str())).map(|d| ev("added", d)).collect();
    out.extend(prev.devices.iter().filter(|d| !quiet(d) && !after.contains(d.id.as_str())).map(|d| ev("removed", d)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Device, Power};

    fn tmpdir() -> PathBuf {
        let d = std::env::temp_dir().join(format!("primaports-test-{}-{}", std::process::id(), now_ms() ^ rand_suffix()));
        fs::create_dir_all(&d).unwrap();
        d
    }
    fn rand_suffix() -> i64 {
        use std::sync::atomic::{AtomicI64, Ordering};
        static N: AtomicI64 = AtomicI64::new(1);
        N.fetch_add(7919, Ordering::Relaxed)
    }
    fn snap(devices: Vec<Device>) -> Snapshot {
        Snapshot { generated_at: crate::model::now_iso(), devices, power: Power { on_ac: true, ..Default::default() }, ..Default::default() }
    }
    fn dev(id: &str) -> Device {
        Device::new(id, "usb", id, "usb")
    }

    #[test]
    fn branchements_journal_et_surnoms() {
        let dir = tmpdir();
        let mut e = Engine::open(&dir);
        assert!(e.apply(snap(vec![dev("M")])).is_empty());
        e.set_name("D", "  Clé\nrouge ").unwrap();
        let ev = e.apply(snap(vec![dev("M"), dev("D")]));
        assert_eq!(ev.len(), 1);
        assert_eq!((ev[0]["type"].as_str(), ev[0]["alias"].as_str()), (Some("added"), Some("Clé rouge")));
        let ev = e.apply(snap(vec![dev("D")]));
        assert_eq!(ev[0]["type"], "removed");
        assert_eq!(e.snapshot.as_ref().unwrap().devices[0].alias.as_deref(), Some("Clé rouge"));
        let saved: Value = serde_json::from_slice(&fs::read(dir.join("history.json")).unwrap()).unwrap();
        assert_eq!(saved.as_array().unwrap().len(), 2);
        assert!(!tmp_path(&dir.join("history.json")).exists());
        // Rechargé tel quel
        let e2 = Engine::open(&dir);
        assert_eq!(e2.history.len(), 2);
        assert_eq!(e2.settings.names.get("D").map(String::as_str), Some("Clé rouge"));
    }

    #[test]
    fn preferences_validees() {
        let mut e = Engine::open(tmpdir());
        assert_eq!(e.prefs(), json!({ "notify": true, "notifyPlug": true, "notifyAdvice": true, "advice": true, "shortcut": null, "names": {}, "muted": [], "dismissed": [], "outputs": {} }));
        assert_eq!(e.set_pref("notifyPlug", &json!(false)).unwrap()["notifyPlug"], false);
        assert_eq!(e.set_pref("shortcut", &json!("CommandOrControl+Alt+P")).unwrap()["shortcut"], "CommandOrControl+Alt+P");
        assert_eq!(e.set_pref("shortcut", &json!("Ctrl+Alt+Delete")), Err("invalid-pref"));
        assert_eq!(e.set_pref("notify", &json!("oui")), Err("invalid-pref"));
        assert_eq!(e.set_pref("__proto__", &json!(true)), Err("invalid-pref"));
        assert_eq!(e.set_name("X", &"a".repeat(61)), Err("invalid-name"));
        assert_eq!(e.set_muted("", true), Err("invalid-id"));
        assert_eq!(e.set_charger(Some(1000.0)), Err("charger-range"));
        assert_eq!(e.set_charger(Some(f64::NAN)), Err("charger-range"));
        assert_eq!(e.set_charger(Some(65.0)), Ok(Some(65.0)));
        assert!(e.set_lang("de").is_err());
        e.set_muted("D", true).unwrap();
        e.dismiss_advice("speed:D").unwrap();
        assert_eq!(e.prefs()["muted"], json!(["D"]));
        assert_eq!(e.restore_advice()["dismissed"], json!([]));
    }

    #[test]
    fn reglages_abimes_remplaces_par_des_valeurs_sures() {
        let dir = tmpdir();
        fs::write(dir.join("settings.json"), r#"{"notify":"yes","shortcut":"Alt+F4","names":{"X":42,"Y":" Clé "},"muted":"X","dismissed":[1,"speed:Y"],"futur":{"a":1}}"#).unwrap();
        let e = Engine::open(&dir);
        let p = e.prefs();
        assert_eq!((p["notify"].clone(), p["shortcut"].clone()), (json!(true), Value::Null));
        assert_eq!(p["names"], json!({ "Y": " Clé " }));
        assert_eq!((p["muted"].clone(), p["dismissed"].clone()), (json!([]), json!(["speed:Y"])));
        assert_eq!(e.settings.to_value()["futur"], json!({ "a": 1 }), "clé inconnue conservée");
        // Fichier tronqué : repli sur la copie temporaire
        let dir = tmpdir();
        fs::write(dir.join("history.json"), "[{\"id\":").unwrap();
        fs::write(dir.join("history.json.tmp"), "[{\"id\":\"a\",\"type\":\"added\"}]").unwrap();
        fs::write(dir.join("settings.json"), "null").unwrap();
        let e = Engine::open(&dir);
        assert_eq!(e.history[0]["id"], "a");
        assert_eq!(e.settings.lang, "auto");
    }

    #[test]
    fn consommation_sur_batterie_retenue_toutes_les_2_minutes() {
        let mut e = Engine::open(tmpdir());
        for _ in 0..3 {
            let mut s = snap(vec![]);
            s.power = Power { on_ac: false, draw_w: Some(12.5), ..Default::default() };
            e.apply(s);
        }
        assert_eq!(e.settings.draws.len(), 1);
        assert_eq!(e.snapshot.as_ref().unwrap().power.pc_estimate_w, Some(12.5));
    }

    #[test]
    fn ejection_seulement_pour_un_disque_usb_de_l_instantane() {
        let mut e = Engine::open(tmpdir());
        let mut disk = dev("USBSTOR\\DISK\\1");
        disk.category = "storage".into();
        disk.eject = Some("USB\\VID_0781&PID_5581\\4C53".into());
        let mut mouse = dev("M");
        mouse.eject = Some("USB\\VID_046D".into());
        e.apply(snap(vec![disk, mouse]));
        assert_eq!(e.eject_target("USBSTOR\\DISK\\1").as_deref(), Ok("USB\\VID_0781&PID_5581\\4C53"));
        assert_eq!(e.eject_target("M"), Err("eject-unknown"), "une souris ne s'éjecte pas");
        assert_eq!(e.eject_target("INVENTE"), Err("eject-unknown"));
    }

    #[test]
    fn wifi_et_reseau_mobile_sans_evenement() {
        let mut wifi = dev("NET:{W}");
        wifi.connection = "wifi".into();
        let mut cell = dev("NET:{C}");
        cell.connection = "cellular".into();
        let mut tether = dev("NET:{T}");
        tether.connection = "usb-tether".into();
        let ev = diff(&snap(vec![]), &snap(vec![wifi, cell, tether]));
        assert_eq!(ev.len(), 1, "seul le partage de connexion par câble est un branchement");
        assert_eq!(ev[0]["id"], "NET:{T}");
    }

    #[test]
    fn sorties_video_apprises_et_choix_de_l_utilisateur() {
        let dir = tmpdir();
        let mut e = Engine::open(&dir);
        e.learn(vec![("a1b2c3".into(), "port:HUB|1".into()), ("bad key".into(), "port:X".into()), ("ffff".into(), "nulle part".into())]);
        assert_eq!(e.settings.outputs.len(), 1);
        assert_eq!(e.prefs()["outputs"], json!({}), "appris : pas un choix de l'utilisateur");
        // Choix de l'utilisateur : jamais remplacé par ce que l'application apprend
        assert_eq!(e.set_output("a1b2c3", Some("other")).unwrap()["outputs"]["a1b2c3"], "other");
        e.learn(vec![("a1b2c3".into(), "port:HUB|2".into())]);
        assert_eq!(e.settings.outputs["a1b2c3"], ("other".to_string(), true));
        assert_eq!(e.set_output("a1b2c3", Some("ailleurs")), Err("invalid-output"));
        assert_eq!(e.set_measured("DELA1B2", Some(6.44)).map(|_| ()), Ok(()));
        assert_eq!(e.set_measured("DELA1B2", Some(1000.0)), Err("invalid-measure"));
        let e2 = Engine::open(&dir);
        assert_eq!(e2.settings.outputs["a1b2c3"], ("other".to_string(), true));
        assert_eq!(e2.settings.measured["DELA1B2"].0, 6.4);
        let mut e3 = Engine::open(&dir);
        e3.set_output("a1b2c3", None).unwrap();
        assert!(e3.settings.outputs.is_empty());
    }
}
