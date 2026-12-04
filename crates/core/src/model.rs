//! Instantané du PC tel que l'interface le lit (même format JSON que le collecteur PowerShell 1.x).
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Détail d'un appareil : `["clé", valeur]`, traduit par l'interface.
pub type Info = (String, Value);

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Device {
    pub id: String,
    pub category: String,
    pub name: String,
    pub name_key: Option<String>,
    pub connection: String,
    pub status: String,
    pub vendor: Option<String>,
    pub tags: Vec<String>,
    pub port_type: Option<String>,
    pub port_ref: Option<String>,
    pub speed_mbps: Option<f64>,
    /// Vitesse dont l'appareil est capable, quand Windows la connaît
    pub capable_mbps: Option<f64>,
    /// Appareil USB à éjecter (disques) : jamais fourni par l'interface
    pub eject: Option<String>,
    pub watts: Option<f64>,
    pub milliamps: Option<i64>,
    pub self_powered: bool,
    /// Alimenté par un hub qui a sa propre alimentation (écran, station)
    pub powered_by_hub: bool,
    /// Station d'accueil (ou écran à hub intégré) sur laquelle l'appareil est branché : son identifiant
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dock: Option<String>,
    pub battery: Option<i64>,
    pub usage: Option<i64>,
    pub info: Vec<Info>,
    /// Surnom donné par l'utilisateur
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
}

impl Device {
    pub fn new(
        id: impl Into<String>,
        category: &str,
        name: impl Into<String>,
        connection: &str,
    ) -> Self {
        Device {
            id: id.into(),
            category: category.into(),
            name: name.into().trim().to_string(),
            connection: connection.into(),
            status: "connected".into(),
            ..Default::default()
        }
    }
    /// Ajoute un détail s'il a une valeur (ni nulle, ni texte vide)
    pub fn add_info(&mut self, key: &str, value: impl Into<Value>) {
        let v = value.into();
        let empty = v.is_null() || v.as_str().is_some_and(|s| s.trim().is_empty());
        if !empty {
            self.info.push((key.into(), v));
        }
    }
    pub fn has_info(&self, key: &str) -> bool {
        self.info.iter().any(|(k, _)| k == key)
    }
    pub fn info_str(&self, key: &str) -> Option<&str> {
        self.info
            .iter()
            .find(|(k, _)| k == key)
            .and_then(|(_, v)| v.as_str())
    }
}

/// Ce qui est branché directement sur une prise (hub d'écran, appareil « Billboard »…)
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Link {
    pub vid: String,
    pub pid: String,
    pub hub: bool,
    pub billboard: bool,
    pub name: Option<String>,
    pub vendor: Option<String>,
    pub self_powered: bool,
    pub milliamps: Option<i64>,
    /// Fabricants USB (VID) de tout ce qui est branché derrière (le hub compris) : le hub d'un écran est souvent
    /// une puce générique, mais l'écran y ajoute un appareil à son nom (Billboard, commandes de l'écran…)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub vids: Vec<String>,
    /// Noms de ces appareils (modèle de l'écran ou de la station)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Port {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub usb3: bool,
    pub ss_plus: bool,
    pub n: Option<u32>,
    pub device_id: Option<String>,
    pub link: Option<Link>,
    /// Écran relié à cette prise USB‑C
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
    /// Puissance maximale demandée par ce qui y est branché
    pub watts: Option<f64>,
}

impl Port {
    pub fn new(id: impl Into<String>, kind: &str, usb3: bool) -> Self {
        Port {
            id: id.into(),
            kind: kind.into(),
            usb3,
            ..Default::default()
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Power {
    #[serde(rename = "onAC")]
    pub on_ac: bool,
    pub has_battery: bool,
    pub battery_percent: Option<i64>,
    pub charging: bool,
    /// Énergie qui entre dans la batterie
    pub charge_w: Option<f64>,
    /// Consommation totale du PC (mesurable sur batterie uniquement)
    pub draw_w: Option<f64>,
    pub voltage: Option<f64>,
    pub capacity_wh: Option<f64>,
    pub remaining_wh: Option<f64>,
    pub remaining_minutes: Option<i64>,
    /// Somme des puissances maximales déclarées par les appareils USB
    pub usb_w: f64,
    // Ajoutés par le moteur
    pub charger_w: Option<f64>,
    pub pc_estimate_w: Option<f64>,
    pub pc_estimate_at: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Computer {
    pub name: String,
    pub maker: String,
    pub model: String,
    pub os: String,
}

/// Conseil : appareil ralenti (`speed`) ou prise trop sollicitée (`power`)
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Advice {
    pub key: String,
    pub kind: String,
    pub device_id: Option<String>,
    pub port_ref: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mbps: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capable_mbps: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub better: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub watts: Option<f64>,
    #[serde(rename = "budgetW", skip_serializing_if = "Option::is_none")]
    pub budget_w: Option<f64>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Snapshot {
    pub generated_at: String,
    pub computer: Computer,
    pub devices: Vec<Device>,
    pub ports: Vec<Port>,
    pub power: Power,
    pub advice: Vec<Advice>,
    /// Données brutes pour comprendre un cas non reconnu (export JSON)
    pub diagnostic: Value,
}

impl Snapshot {
    pub fn device(&self, id: &str) -> Option<&Device> {
        self.devices.iter().find(|d| d.id == id)
    }
    pub fn port(&self, id: &str) -> Option<&Port> {
        self.ports.iter().find(|p| p.id == id)
    }
}

/// Date ISO 8601 en UTC (« 2026-12-03T10:00:00.000Z ») d'un instant en millisecondes depuis 1970
pub fn iso_from_ms(ms: i64) -> String {
    let secs = ms.div_euclid(1000);
    let milli = ms.rem_euclid(1000);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    // Algorithme « civil from days » (Howard Hinnant)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
        y,
        m,
        d,
        rem / 3600,
        rem % 3600 / 60,
        rem % 60,
        milli
    )
}

pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn now_iso() -> String {
    iso_from_ms(now_ms())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_iso() {
        assert_eq!(iso_from_ms(0), "1970-01-01T00:00:00.000Z");
        assert_eq!(iso_from_ms(1_796_299_200_123), "2026-12-03T12:00:00.123Z");
        assert_eq!(iso_from_ms(951_782_400_000), "2000-02-29T00:00:00.000Z");
    }

    #[test]
    fn format_json_identique_a_la_version_powershell() {
        let mut d = Device::new("USB\\X", "storage", "  Clé  ", "usb");
        d.add_info("serial", "");
        d.add_info("capacity", 64e9);
        let v = serde_json::to_value(&d).unwrap();
        assert_eq!(v["name"], "Clé");
        assert_eq!(v["nameKey"], Value::Null);
        assert_eq!(v["portRef"], Value::Null);
        assert_eq!(v["info"], serde_json::json!([["capacity", 64e9]]));
        assert!(v.get("alias").is_none());
        let p = serde_json::to_value(Port::new("p", "usb-c", true)).unwrap();
        assert_eq!(p["type"], "usb-c");
        assert_eq!(p["ssPlus"], false);
        let pw = serde_json::to_value(Power {
            on_ac: true,
            ..Default::default()
        })
        .unwrap();
        assert_eq!(pw["onAC"], true);
        assert_eq!(pw["usbW"], 0.0);
    }
}
