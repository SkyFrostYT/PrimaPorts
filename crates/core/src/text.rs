//! Textes affichés hors de la fenêtre : menu de l'icône près de l'horloge et notifications Windows.
//! Ils sont repris tels quels de `ui/i18n.js` (un test de `npm test` vérifie qu'ils restent identiques).
use crate::model::{Advice, Device, Port, Snapshot};

/// (clé, français, anglais)
pub const STRINGS: &[(&str, &str, &str)] = &[
    ("tray.open", "Ouvrir PrimaPorts", "Open PrimaPorts"),
    ("tray.refresh", "Réanalyser", "Rescan"),
    ("tray.login", "Lancer au démarrage de Windows", "Start with Windows"),
    ("tray.quit", "Quitter", "Quit"),
    ("tray.tooltip", "PrimaPorts — {n} port actif", "PrimaPorts — {n} active port"),
    ("tray.tooltipMany", "PrimaPorts — {n} ports actifs", "PrimaPorts — {n} active ports"),
    ("notif.stillRunning", "PrimaPorts reste actif", "PrimaPorts is still running"),
    ("notif.stillRunningBody", "Il continue de surveiller vos ports depuis la zone de notification.", "It keeps watching your ports from the notification area."),
    ("ev.added", "Branché", "Plugged in"),
    ("ev.removed", "Débranché", "Unplugged"),
    ("name.charger", "Chargeur secteur", "AC charger"),
    ("name.dock", "Station d’accueil USB‑C", "USB‑C dock"),
    ("name.dockUsb", "Station d’accueil USB", "USB dock"),
    ("name.dockTb", "Station d’accueil Thunderbolt", "Thunderbolt dock"),
    ("name.adapter", "Adaptateur multiport USB‑C", "USB‑C multiport adapter"),
    ("port.thunderbolt", "Thunderbolt", "Thunderbolt"),
    ("port.n", " n°{n}", " #{n}"),
    ("port.power", "Prise d'alimentation", "Power input"),
    ("port.jack", "Jack 3,5 mm", "3.5 mm jack"),
    ("port.ethernet", "Ethernet (RJ45)", "Ethernet (RJ45)"),
    ("port.ethernet-usb", "Ethernet (USB)", "Ethernet (USB)"),
    ("port.wireless-display", "Écran sans fil", "Wireless display"),
    ("port.video", "Vidéo", "Video"),
    ("port.ac", "Secteur", "Mains power"),
    ("port.dp-usb4", "DisplayPort (USB4 / Thunderbolt)", "DisplayPort (USB4 / Thunderbolt)"),
    ("port.usb-display", "Écran USB (DisplayLink)", "USB display (DisplayLink)"),
    ("adv.speed", "Peut aller plus vite", "Could be faster"),
    ("adv.speed.usb2-port", "{name} fonctionne à {rate} alors qu’il est compatible {cap} : la prise {port} est en USB 2.", "{name} runs at {rate} although it supports {cap}: port {port} is USB 2."),
    ("adv.speed.hub", "{name} fonctionne à {rate} alors qu’il est compatible {cap} : le hub sur lequel il est branché le ralentit.", "{name} runs at {rate} although it supports {cap}: the hub it is plugged into slows it down."),
    ("adv.speed.dock", "{name} fonctionne à {rate} alors qu’il est compatible {cap} : la station d’accueil le limite. Une prise USB 3 du PC lui ferait gagner du temps.", "{name} runs at {rate} although it supports {cap}: the dock limits it. A USB 3 port on the PC would make it faster."),
    ("adv.speed.cable", "{name} fonctionne à {rate} alors qu’il est compatible {cap} : le câble ou l’adaptateur est sans doute en USB 2.", "{name} runs at {rate} although it supports {cap}: the cable or adapter is probably USB 2."),
    ("adv.speed.gen1", "{name} fonctionne à {rate} alors qu’il est compatible {cap} : la prise ou le câble le limitent.", "{name} runs at {rate} although it supports {cap}: the port or the cable limits it."),
    ("adv.speed.unknown", "{name} fonctionne à {rate} alors qu’il est compatible {cap}.", "{name} runs at {rate} although it supports {cap}."),
    ("adv.speed.better", "À brancher plutôt sur la prise {port}.", "Better plug it into port {port}."),
    ("adv.power", "Prise très sollicitée", "Port under strain"),
    ("adv.power.text", "Les appareils branchés sur {port} demandent jusqu’à {w} W, plus que les {max} W qu’elle garantit. Si l’un d’eux se déconnecte tout seul, utilisez un hub alimenté.", "The devices on {port} ask for up to {w} W, more than the {max} W it guarantees. If one of them disconnects by itself, use a powered hub."),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Fr,
    En,
}

impl Lang {
    /// Réglage explicite, sinon langue du système (français si elle commence par « fr », anglais sinon)
    pub fn resolve(pref: &str, system_locale: &str) -> Lang {
        match pref {
            "fr" => Lang::Fr,
            "en" => Lang::En,
            _ if system_locale.to_ascii_lowercase().starts_with("fr") => Lang::Fr,
            _ => Lang::En,
        }
    }
    pub fn code(self) -> &'static str {
        match self {
            Lang::Fr => "fr",
            Lang::En => "en",
        }
    }
}

pub struct Text {
    pub lang: Lang,
}

impl Text {
    pub fn new(lang: Lang) -> Self {
        Text { lang }
    }

    /// Texte d'une clé, avec ses paramètres `{nom}` remplacés
    pub fn t(&self, key: &str, params: &[(&str, String)]) -> String {
        let s = STRINGS
            .iter()
            .find(|(k, _, _)| *k == key)
            .map(|(_, fr, en)| if self.lang == Lang::Fr { *fr } else { *en })
            .unwrap_or(key);
        let mut out = s.to_string();
        for (k, v) in params {
            out = out.replace(&format!("{{{k}}}"), v);
        }
        out
    }

    /// Nombre avec au plus `digits` décimales, à la française (virgule) ou à l'anglaise
    pub fn num(&self, v: f64, digits: usize) -> String {
        let mut s = format!("{:.*}", digits, v);
        if s.contains('.') {
            s = s.trim_end_matches('0').trim_end_matches('.').to_string();
        }
        if s == "-0" {
            s = "0".into();
        }
        if self.lang == Lang::Fr {
            s = s.replace('.', ",");
        }
        s
    }

    pub fn rate(&self, mbps: f64) -> String {
        if mbps >= 1000.0 {
            format!("{} Gbit/s", self.num(mbps / 1000.0, 1))
        } else {
            format!("{} Mbit/s", self.num(mbps, 1))
        }
    }

    /// Nom d'une prise : « USB‑A 2.0 n°1 », « USB‑C », « HDMI »…
    pub fn port_label(&self, kind: &str, usb3: bool, n: Option<u32>) -> String {
        let num = n
            .map(|n| self.t("port.n", &[("n", n.to_string())]))
            .unwrap_or_default();
        match kind {
            "usb-c" => format!("USB‑C{num}"),
            "usb-a" => format!("{}{num}", if usb3 { "USB‑A 3" } else { "USB‑A 2.0" }),
            "hdmi" => "HDMI".into(),
            "dp" => "DisplayPort".into(),
            "dvi" => "DVI".into(),
            "vga" => "VGA".into(),
            "bluetooth" => "Bluetooth".into(),
            "" => String::new(),
            other => self.t(&format!("port.{other}"), &[]),
        }
    }
    pub fn port_of(&self, p: &Port) -> String {
        self.port_label(&p.kind, p.usb3, p.n)
    }
    /// Prise d'un événement du journal (objet `{type, usb3, n}` ou texte des versions 1.0)
    pub fn event_port(&self, e: &serde_json::Value) -> String {
        let label = match &e["port"] {
            serde_json::Value::String(s) => s.clone(),
            serde_json::Value::Object(p) => self.port_label(
                p.get("type").and_then(|v| v.as_str()).unwrap_or(""),
                p.get("usb3").and_then(|v| v.as_bool()).unwrap_or(false),
                p.get("n").and_then(|v| v.as_u64()).map(|n| n as u32),
            ),
            _ => String::new(),
        };
        if !label.is_empty() {
            return label;
        }
        self.conn_label(e["connection"].as_str().unwrap_or(""))
    }
    pub fn conn_label(&self, c: &str) -> String {
        match c {
            "usb" => "USB".into(),
            "bluetooth" => "Bluetooth".into(),
            "bluetooth-le" => "Bluetooth LE".into(),
            "hdmi" => "HDMI".into(),
            "dp" => "DisplayPort".into(),
            "dvi" => "DVI".into(),
            "vga" => "VGA".into(),
            "" => String::new(),
            other => self.t(&format!("port.{other}"), &[]),
        }
    }
    /// Surnom, sinon nom traduit (chargeur…), sinon nom donné par Windows
    pub fn device_name(&self, d: &Device) -> String {
        if let Some(a) = &d.alias {
            return a.clone();
        }
        match &d.name_key {
            Some(k) => self.t(&format!("name.{k}"), &[]),
            None => d.name.clone(),
        }
    }
    pub fn event_name(&self, e: &serde_json::Value) -> String {
        if let Some(a) = e["alias"].as_str() {
            return a.into();
        }
        match e["nameKey"].as_str() {
            Some(k) => self.t(&format!("name.{k}"), &[]),
            None => e["name"].as_str().unwrap_or("").into(),
        }
    }

    /// Conseil lisible : (titre, texte)
    pub fn advice(&self, a: &Advice, s: &Snapshot) -> (String, String) {
        let place = |id: &Option<String>| {
            id.as_deref()
                .and_then(|id| s.port(id))
                .map(|p| self.port_of(p))
                .unwrap_or_default()
        };
        if a.kind == "power" {
            return (
                self.t("adv.power", &[]),
                self.t(
                    "adv.power.text",
                    &[
                        ("port", place(&a.port_ref)),
                        ("w", self.num(a.watts.unwrap_or(0.0), 1)),
                        ("max", self.num(a.budget_w.unwrap_or(0.0), 1)),
                    ],
                ),
            );
        }
        let name = a
            .device_id
            .as_deref()
            .and_then(|id| s.device(id))
            .map(|d| self.device_name(d))
            .unwrap_or_default();
        let mut text = self.t(
            &format!("adv.speed.{}", a.cause.as_deref().unwrap_or("unknown")),
            &[
                ("name", name),
                ("rate", self.rate(a.mbps.unwrap_or(0.0))),
                ("cap", self.rate(a.capable_mbps.unwrap_or(0.0))),
                ("port", place(&a.port_ref)),
            ],
        );
        if a.better.as_deref().and_then(|id| s.port(id)).is_some() {
            text.push(' ');
            text.push_str(&self.t("adv.speed.better", &[("port", place(&a.better))]));
        }
        (self.t("adv.speed", &[]), text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nombres_et_debits() {
        let fr = Text::new(Lang::Fr);
        let en = Text::new(Lang::En);
        assert_eq!(
            (
                fr.num(9.5, 1),
                en.num(9.5, 1),
                fr.num(4.0, 1),
                fr.num(0.04, 1)
            ),
            ("9,5".into(), "9.5".into(), "4".into(), "0".into())
        );
        assert_eq!(
            (fr.rate(480.0), fr.rate(5000.0), en.rate(1.5)),
            ("480 Mbit/s".into(), "5 Gbit/s".into(), "1.5 Mbit/s".into())
        );
        assert_eq!(fr.port_label("usb-a", false, Some(2)), "USB‑A 2.0 n°2");
        assert_eq!(en.port_label("usb-c", true, Some(1)), "USB‑C #1");
        assert_eq!(fr.port_label("power", false, None), "Prise d'alimentation");
    }

    #[test]
    fn texte_d_un_conseil() {
        let fr = Text::new(Lang::Fr);
        let mut s = Snapshot {
            ports: vec![
                Port {
                    id: "a2".into(),
                    kind: "usb-a".into(),
                    n: Some(2),
                    ..Default::default()
                },
                Port {
                    id: "a3".into(),
                    kind: "usb-a".into(),
                    usb3: true,
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let mut d = Device::new("X", "storage", "SSD Samsung", "usb");
        d.alias = Some("Disque photos".into());
        s.devices = vec![d];
        let a = Advice {
            kind: "speed".into(),
            device_id: Some("X".into()),
            port_ref: Some("a2".into()),
            mbps: Some(480.0),
            capable_mbps: Some(5000.0),
            cause: Some("usb2-port".into()),
            better: Some("a3".into()),
            ..Default::default()
        };
        let (title, text) = fr.advice(&a, &s);
        assert_eq!(title, "Peut aller plus vite");
        assert_eq!(text, "Disque photos fonctionne à 480 Mbit/s alors qu’il est compatible 5 Gbit/s : la prise USB‑A 2.0 n°2 est en USB 2. À brancher plutôt sur la prise USB‑A 3.");
        assert_eq!(Lang::resolve("auto", "fr-CA"), Lang::Fr);
        assert_eq!(Lang::resolve("auto", "de-DE"), Lang::En);
    }
}
