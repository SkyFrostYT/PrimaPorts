//! Rapprochement des écrans et des prises, puissance par prise, conseils.
//! Le collecteur remonte des faits bruts ; ce module en déduit quelle prise USB‑C porte un écran DisplayPort,
//! ce que chaque prise fournit comme courant, et ce qui ralentit un appareil.
use crate::model::{Advice, Device, Snapshot};

/// Fabricant d'un écran (code EDID à 3 lettres) → identifiant USB du même fabricant (hub intégré à l'écran)
pub fn edid_to_usb(vendor: &str) -> Option<&'static str> {
    Some(match vendor.to_ascii_uppercase().as_str() {
        "DEL" => "413C",
        "LEN" => "17EF",
        "HWP" | "HPN" => "03F0",
        "SAM" | "SEC" => "04E8",
        "GSM" => "043E",
        "AUS" => "0B05",
        "APP" => "05AC",
        "PHL" => "0471",
        "ACR" => "0502",
        "BNQ" => "04A5",
        "MSI" => "1462",
        "HUW" => "12D1",
        "HKC" => "2C7C",
        "VSC" => "0543",
        _ => return None,
    })
}
const DISPLAYLINK_VID: &str = "17E9";

fn via_hub(d: &Device) -> bool {
    d.has_info("via")
}
fn vid_of(d: &Device) -> Option<String> {
    let s = d.info_str("usbId")?;
    let rest = s.strip_prefix("VID ")?;
    rest.get(..4).map(|v| v.to_ascii_uppercase())
}
fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}
fn hub_watts(p: &crate::model::Port) -> f64 {
    match &p.link {
        Some(l) if l.hub && !l.self_powered && l.milliamps.unwrap_or(0) > 0 => round2(l.milliamps.unwrap_or(0) as f64 * 5.0 / 1000.0),
        _ => 0.0,
    }
}

/// Prises USB‑C qui peuvent porter un écran : quelque chose y est branché directement et ce n'est pas un appareil
/// ordinaire (clé, souris…) : un hub (celui de l'écran ou d'une station), un appareil « Billboard », ou un appareil
/// que l'application ne liste pas.
pub fn usbc_candidates(s: &Snapshot) -> Vec<usize> {
    s.ports
        .iter()
        .enumerate()
        .filter(|(_, p)| {
            let Some(link) = &p.link else { return false };
            if p.kind != "usb-c" || p.display.is_some() {
                return false;
            }
            let occupant = p.device_id.as_deref().and_then(|id| s.device(id));
            if let Some(o) = occupant {
                if !via_hub(o) {
                    return false; // appareil ordinaire branché directement
                }
            }
            link.hub || link.billboard || occupant.is_none()
        })
        .map(|(i, _)| i)
        .collect()
}

fn attach_display(s: &mut Snapshot, di: usize, pi: usize, note: &str) {
    let (pid, ptype) = (s.ports[pi].id.clone(), s.ports[pi].kind.clone());
    let d = &mut s.devices[di];
    d.port_ref = Some(pid);
    d.port_type = Some(ptype);
    d.info.retain(|(k, v)| !(k == "note" && v == "usbc-dp"));
    d.info.push(("note".into(), note.into()));
    d.info.push(("supply".into(), "usbc-pd".into()));
    let id = d.id.clone();
    // L'écran devient l'appareil principal de la prise ; ceux de son hub y restent rattachés
    s.ports[pi].display = Some(id.clone());
    s.ports[pi].device_id = Some(id);
}

/// Relie les écrans DisplayPort / USB4 à la prise USB‑C qui les porte, et les écrans DisplayLink à leur prise USB.
pub fn link_displays(s: &mut Snapshot) {
    let displays: Vec<usize> = (0..s.devices.len()).filter(|&i| s.devices[i].category == "display" && s.devices[i].port_ref.is_none()).collect();

    // USB4 / Thunderbolt : le type de liaison dit déjà que l'écran passe par une prise USB‑C
    for &di in &displays {
        if s.devices[di].connection == "dp-usb4" {
            if let Some(&pi) = usbc_candidates(s).first() {
                attach_display(s, di, pi, "usbc-usb4");
            }
        }
    }
    // DisplayPort : relié quand un indice le confirme (Billboard, ou hub du même fabricant que l'écran)
    let dp: Vec<usize> = displays.iter().copied().filter(|&i| s.devices[i].connection == "dp" && s.devices[i].port_ref.is_none()).collect();
    for &di in &dp {
        let vid = edid_to_usb(s.devices[di].vendor.as_deref().unwrap_or(""));
        let found = usbc_candidates(s).into_iter().find(|&pi| {
            let l = s.ports[pi].link.as_ref().unwrap();
            l.billboard || vid.is_some_and(|v| l.vid.eq_ignore_ascii_case(v))
        });
        if let Some(pi) = found {
            attach_display(s, di, pi, "usbc-dp-alt");
        }
    }
    // Sinon, un seul écran DisplayPort et une seule prise USB‑C occupée par un hub : très probablement lui
    let left: Vec<usize> = dp.iter().copied().filter(|&i| s.devices[i].port_ref.is_none()).collect();
    let hubs: Vec<usize> = usbc_candidates(s).into_iter().filter(|&pi| s.ports[pi].link.as_ref().unwrap().hub).collect();
    if left.len() == 1 && hubs.len() == 1 {
        attach_display(s, left[0], hubs[0], "usbc-dp-probable");
    }

    // DisplayLink : l'écran est piloté par un adaptateur USB, branché sur une prise connue
    let mut adapters: Vec<(String, Option<String>, String)> = s
        .devices
        .iter()
        .filter(|d| vid_of(d).as_deref() == Some(DISPLAYLINK_VID) && d.port_ref.is_some())
        .map(|d| (d.port_ref.clone().unwrap(), d.port_type.clone(), d.name.clone()))
        .collect();
    adapters.reverse();
    for &di in &displays {
        let d = &mut s.devices[di];
        if d.connection != "usb-display" || d.port_ref.is_some() {
            continue;
        }
        let Some((port_ref, port_type, name)) = adapters.pop() else { break };
        d.port_ref = Some(port_ref);
        d.port_type = port_type;
        d.info.push(("via".into(), name.into()));
    }
}

/// Puissance que chaque prise fournit (maximum déclaré par les appareils USB) et total USB du PC.
/// Un appareil branché derrière un hub qui a sa propre alimentation ne compte pas ; un hub alimenté par le PC compte.
pub fn compute_power(s: &mut Snapshot) {
    let mut total = 0.0;
    for i in 0..s.ports.len() {
        let mut w = hub_watts(&s.ports[i]);
        let id = s.ports[i].id.clone();
        for d in &s.devices {
            if d.port_ref.as_deref() == Some(&id) && !d.powered_by_hub && d.category != "display" {
                if let Some(dw) = d.watts {
                    w += dw;
                }
            }
        }
        s.ports[i].watts = if w > 0.0 { Some(round2(w)) } else { None };
        total += w;
    }
    // Appareils USB sans prise connue (derrière un contrôleur non accessible…) : comptés quand même
    for d in &s.devices {
        if d.port_ref.is_none() && !d.powered_by_hub && d.connection == "usb" {
            if let Some(dw) = d.watts {
                total += dw;
            }
        }
    }
    s.power.usb_w = (total * 10.0).round() / 10.0;
}

/// Puissance qu'une prise garantit sans négociation : 500 mA en USB 2, 900 mA en USB 3, 1,5 A en USB‑C
/// (la plupart des prises USB‑C donnent au moins 1,5 A ; Windows ne dit pas si elles vont jusqu'à 3 A).
pub fn budget_w(p: &crate::model::Port) -> f64 {
    if p.kind == "usb-c" {
        7.5
    } else if p.usb3 {
        4.5
    } else {
        2.5
    }
}

fn better_port(s: &Snapshot, d: &Device) -> Option<String> {
    let free: Vec<&crate::model::Port> = s
        .ports
        .iter()
        .filter(|p| p.device_id.is_none() && p.link.is_none() && p.usb3 && Some(&p.id) != d.port_ref.as_ref())
        .collect();
    let pick = if d.capable_mbps.unwrap_or(0.0) >= 10000.0 {
        free.iter().find(|p| p.kind == "usb-c").copied()
    } else {
        free.iter().find(|p| Some(&p.kind) == d.port_type.as_ref()).or(free.first()).copied()
    };
    pick.map(|p| p.id.clone())
}

/// Conseils : appareil plus lent que ce dont il est capable (prise USB 2, hub, câble), prise qui doit fournir plus
/// que ce qu'elle garantit. Chaque conseil a une clé stable : l'utilisateur peut le masquer.
pub fn compute_advice(s: &mut Snapshot) {
    let mut advice = Vec::new();
    for d in &s.devices {
        let (Some(cap), Some(speed)) = (d.capable_mbps, d.speed_mbps) else { continue };
        if !(cap > 0.0 && speed > 0.0 && cap > speed) {
            continue;
        }
        let port = d.port_ref.as_deref().and_then(|id| s.port(id));
        let cause = if speed >= 5000.0 {
            "gen1"
        } else if port.is_some_and(|p| !p.usb3) {
            "usb2-port"
        } else if via_hub(d) {
            "hub"
        } else if port.is_some() {
            "cable"
        } else {
            "unknown"
        };
        let better = if cause == "cable" { None } else { better_port(s, d) };
        advice.push(Advice {
            key: format!("speed:{}", d.id),
            kind: "speed".into(),
            device_id: Some(d.id.clone()),
            port_ref: d.port_ref.clone(),
            mbps: Some(speed),
            capable_mbps: Some(cap),
            cause: Some(cause.into()),
            better,
            ..Default::default()
        });
    }
    for p in &s.ports {
        if let Some(w) = p.watts {
            if w > budget_w(p) + 0.01 {
                advice.push(Advice {
                    key: format!("power:{}", p.id),
                    kind: "power".into(),
                    device_id: p.device_id.clone(),
                    port_ref: Some(p.id.clone()),
                    watts: Some(w),
                    budget_w: Some(budget_w(p)),
                    ..Default::default()
                });
            }
        }
    }
    s.advice = advice;
}

/// Complète un instantané du collecteur
pub fn enrich(s: &mut Snapshot) {
    link_displays(s);
    compute_power(s);
    compute_advice(s);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Link, Port};
    use serde_json::json;

    fn port(id: &str, kind: &str, link: Option<Link>, device: Option<&str>) -> Port {
        Port { id: id.into(), kind: kind.into(), usb3: true, link, device_id: device.map(Into::into), ..Default::default() }
    }
    fn hub(vid: &str) -> Link {
        Link { vid: vid.into(), pid: "0001".into(), hub: true, name: Some("USB Hub".into()), self_powered: true, milliamps: Some(0), ..Default::default() }
    }
    fn display(id: &str, vendor: &str, connection: &str) -> Device {
        let mut d = Device::new(id, "display", format!("Écran {vendor}"), connection);
        d.vendor = Some(vendor.into());
        d.port_type = Some(connection.into());
        d.info = vec![("model".into(), json!(format!("{vendor}1234"))), ("note".into(), json!("usbc-dp"))];
        d
    }
    fn usb(id: &str, port_ref: &str, watts: f64) -> Device {
        let mut d = Device::new(id, "usb", id, "usb");
        d.port_type = Some("usb-c".into());
        d.port_ref = Some(port_ref.into());
        d.watts = Some(watts);
        d
    }
    fn snap(ports: Vec<Port>, devices: Vec<Device>) -> Snapshot {
        let mut s = Snapshot { ports, devices, ..Default::default() };
        s.power.usb_w = 99.0;
        enrich(&mut s);
        s
    }
    fn has(d: &Device, v: &str) -> bool {
        d.info.iter().any(|(_, x)| x == v)
    }

    #[test]
    fn ecran_dell_relie_au_hub_dell() {
        let s = snap(vec![port("a1", "usb-a", None, None), port("c1", "usb-c", None, None), port("c2", "usb-c", Some(hub("413C")), None)], vec![display("D", "DEL", "dp")]);
        let d = &s.devices[0];
        assert_eq!(d.port_ref.as_deref(), Some("c2"));
        assert_eq!(d.port_type.as_deref(), Some("usb-c"));
        assert_eq!(s.ports[2].display.as_deref(), Some("D"));
        assert!(has(d, "usbc-dp-alt") && !has(d, "usbc-dp") && d.has_info("supply"));
    }

    #[test]
    fn billboard_et_lien_probable() {
        let bb = Link { vid: "2109".into(), billboard: true, name: Some("USB Billboard Device".into()), self_powered: true, ..Default::default() };
        assert_eq!(snap(vec![port("c1", "usb-c", Some(bb), None)], vec![display("D", "XYZ", "dp")]).devices[0].port_ref.as_deref(), Some("c1"));
        let s = snap(vec![port("c1", "usb-c", Some(hub("05E3")), None)], vec![display("D", "XYZ", "dp")]);
        assert!(has(&s.devices[0], "usbc-dp-probable"));
        let s = snap(vec![port("c1", "usb-c", Some(hub("05E3")), None)], vec![display("D1", "XYZ", "dp"), display("D2", "ABC", "dp")]);
        assert!(s.devices.iter().all(|d| d.port_ref.is_none()), "deux écrans, un hub : pas de devinette");
    }

    #[test]
    fn cle_usb_jamais_confondue_avec_un_ecran() {
        let key = usb("KEY", "c1", 0.5);
        let link = Link { vid: "0781".into(), name: Some("Ultra".into()), milliamps: Some(224), ..Default::default() };
        let s = snap(vec![port("c1", "usb-c", Some(link), Some("KEY"))], vec![display("D", "XYZ", "dp"), key]);
        assert!(s.devices[0].port_ref.is_none());
        assert_eq!(s.ports[0].device_id.as_deref(), Some("KEY"));
    }

    #[test]
    fn hub_ecran_ne_compte_pas_dans_la_consommation() {
        let mut cam = usb("CAM", "c1", 2.5);
        cam.powered_by_hub = true;
        cam.info.push(("via".into(), json!("Dell hub")));
        let s = snap(vec![port("c1", "usb-c", Some(hub("413C")), Some("CAM"))], vec![display("D", "DEL", "dp"), cam]);
        assert_eq!(s.ports[0].device_id.as_deref(), Some("D"));
        assert_eq!(s.ports[0].watts, None);
        assert_eq!(s.power.usb_w, 0.0);
    }

    #[test]
    fn puissance_par_prise() {
        let mut mouse = usb("M", "a1", 0.1);
        mouse.port_type = Some("usb-a".into());
        let mut disk = usb("D", "c1", 4.5);
        disk.info.push(("via".into(), json!("Hub")));
        let bus_hub = Link { hub: true, self_powered: false, milliamps: Some(100), ..hub("05E3") };
        let s = snap(vec![port("a1", "usb-a", None, Some("M")), port("c1", "usb-c", Some(bus_hub), Some("D")), port("a2", "usb-a", None, None)], vec![mouse, disk]);
        assert_eq!(s.ports[0].watts, Some(0.1));
        assert_eq!(s.ports[1].watts, Some(5.0));
        assert_eq!(s.ports[2].watts, None);
        assert_eq!(s.power.usb_w, 5.1);
    }

    #[test]
    fn usb4_et_displaylink() {
        let s = snap(vec![port("a1", "usb-a", None, None), port("c1", "usb-c", Some(hub("8087")), None)], vec![display("D", "XYZ", "dp-usb4")]);
        assert!(has(&s.devices[0], "usbc-usb4"));
        let mut adapter = usb("DL", "a1", 0.5);
        adapter.port_type = Some("usb-a".into());
        adapter.info.push(("usbId".into(), json!("VID 17E9 · PID 436E")));
        let s = snap(vec![port("a1", "usb-a", None, Some("DL"))], vec![display("D", "XYZ", "usb-display"), adapter]);
        assert_eq!(s.devices[0].port_ref.as_deref(), Some("a1"));
        assert_eq!(s.ports[0].device_id.as_deref(), Some("DL"));
    }

    #[test]
    fn conseils_vitesse() {
        let mut ssd = usb("SSD", "a2", 0.9);
        ssd.port_type = Some("usb-a".into());
        ssd.speed_mbps = Some(480.0);
        ssd.capable_mbps = Some(5000.0);
        let mut usb2 = port("a2", "usb-a", None, Some("SSD"));
        usb2.usb3 = false;
        let s = snap(vec![usb2, port("a3", "usb-a", None, None), port("c1", "usb-c", None, None)], vec![ssd]);
        let a = &s.advice[0];
        assert_eq!((a.kind.as_str(), a.cause.as_deref(), a.better.as_deref(), a.key.as_str()), ("speed", Some("usb2-port"), Some("a3"), "speed:SSD"));

        let mut h = usb("A", "a1", 0.1);
        h.speed_mbps = Some(480.0);
        h.capable_mbps = Some(5000.0);
        h.info.push(("via".into(), json!("Hub USB 2")));
        let mut c = usb("B", "c1", 0.1);
        c.speed_mbps = Some(480.0);
        c.capable_mbps = Some(10000.0);
        let mut ok = usb("C", "c2", 0.1);
        ok.speed_mbps = Some(5000.0);
        ok.capable_mbps = Some(5000.0);
        let s = snap(vec![port("a1", "usb-a", None, Some("A")), port("c1", "usb-c", None, Some("B")), port("c2", "usb-c", None, Some("C"))], vec![h, c, ok]);
        let got: Vec<_> = s.advice.iter().map(|a| (a.device_id.clone().unwrap(), a.cause.clone().unwrap(), a.better.clone())).collect();
        assert_eq!(got, vec![("A".into(), "hub".into(), None), ("B".into(), "cable".into(), None)]);

        let mut fast = usb("F", "a1", 0.9);
        fast.port_type = Some("usb-a".into());
        fast.speed_mbps = Some(5000.0);
        fast.capable_mbps = Some(10000.0);
        let s = snap(vec![port("a1", "usb-a", None, Some("F")), port("a2", "usb-a", None, None), port("c1", "usb-c", None, None)], vec![fast]);
        assert_eq!((s.advice[0].cause.as_deref(), s.advice[0].better.as_deref()), (Some("gen1"), Some("c1")));
    }

    #[test]
    fn conseil_puissance() {
        let mut d1 = usb("D1", "a1", 4.5);
        d1.info.push(("via".into(), json!("Hub")));
        let mut d2 = usb("D2", "a1", 4.5);
        d2.info.push(("via".into(), json!("Hub")));
        let bus_hub = Link { hub: true, self_powered: false, milliamps: Some(100), ..hub("05E3") };
        let s = snap(vec![port("a1", "usb-a", Some(bus_hub), Some("D1")), port("c1", "usb-c", None, Some("M"))], vec![d1, d2, usb("M", "c1", 0.1)]);
        assert_eq!(s.advice.len(), 1);
        assert_eq!((s.advice[0].watts, s.advice[0].budget_w), (Some(9.5), Some(4.5)));
        let v = serde_json::to_value(&s.advice[0]).unwrap();
        assert_eq!(v["budgetW"], 4.5);
        assert!(v.get("cause").is_none());
    }
}
