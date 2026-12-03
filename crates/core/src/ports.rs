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
/// que l'application ne liste pas. Une station d'accueil peut porter plusieurs écrans ; une autre prise, un seul.
pub fn usbc_candidates(s: &Snapshot, docks: &[String]) -> Vec<usize> {
    s.ports
        .iter()
        .enumerate()
        .filter(|(_, p)| {
            let Some(link) = &p.link else { return false };
            if p.kind != "usb-c" || (p.display.is_some() && !docks.contains(&p.id)) {
                return false;
            }
            let occupant = p.device_id.as_deref().and_then(|id| s.device(id));
            if let Some(o) = occupant {
                if !via_hub(o) && o.category != "display" {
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
    // L'écran devient l'appareil principal de la prise (une station d'accueil le redeviendra ensuite) ;
    // ceux de son hub y restent rattachés
    if s.ports[pi].display.is_none() {
        s.ports[pi].display = Some(id.clone());
        s.ports[pi].device_id = Some(id);
    }
}

/// Relie les écrans DisplayPort / USB4 à la prise USB‑C qui les porte (ou à la station d'accueil), et les écrans
/// DisplayLink à leur adaptateur.
pub fn link_displays(s: &mut Snapshot, docks: &[String]) {
    let displays: Vec<usize> = (0..s.devices.len()).filter(|&i| s.devices[i].category == "display" && s.devices[i].port_ref.is_none() && s.devices[i].dock.is_none()).collect();
    let note = |s: &Snapshot, pi: usize, plain: &'static str| if docks.contains(&s.ports[pi].id) { "usbc-dock" } else { plain };

    // USB4 / Thunderbolt : le type de liaison dit déjà que l'écran passe par une prise USB‑C
    for &di in &displays {
        if s.devices[di].connection == "dp-usb4" {
            if let Some(&pi) = usbc_candidates(s, docks).first() {
                attach_display(s, di, pi, note(s, pi, "usbc-usb4"));
            }
        }
    }
    // DisplayPort : relié quand un indice le confirme. D'abord le hub du même fabricant que l'écran, puis un
    // appareil « Billboard » (il annonce le mode DisplayPort de la prise : écran USB‑C, station d'accueil)
    let dp: Vec<usize> = displays.iter().copied().filter(|&i| s.devices[i].connection == "dp" && s.devices[i].port_ref.is_none()).collect();
    for &di in &dp {
        let vid = edid_to_usb(s.devices[di].vendor.as_deref().unwrap_or(""));
        let cands = usbc_candidates(s, docks);
        let link = |pi: usize| s.ports[pi].link.as_ref().unwrap();
        let found = cands.iter().copied().find(|&pi| vid.is_some_and(|v| link(pi).vid.eq_ignore_ascii_case(v))).or_else(|| cands.iter().copied().find(|&pi| link(pi).billboard));
        if let Some(pi) = found {
            attach_display(s, di, pi, note(s, pi, "usbc-dp-alt"));
        }
    }
    // Sinon, un seul écran DisplayPort et une seule prise USB‑C occupée par un hub : très probablement lui
    let left: Vec<usize> = dp.iter().copied().filter(|&i| s.devices[i].port_ref.is_none()).collect();
    let hubs: Vec<usize> = usbc_candidates(s, docks).into_iter().filter(|&pi| s.ports[pi].link.as_ref().unwrap().hub).collect();
    if left.len() == 1 && hubs.len() == 1 {
        attach_display(s, left[0], hubs[0], note(s, hubs[0], "usbc-dp-probable"));
    }
    // Station Thunderbolt 3 (sans prise connue) : les écrans DisplayPort restants passent par elle
    let tb: Vec<String> = s.devices.iter().filter(|d| d.category == "dock" && d.connection == "thunderbolt").map(|d| d.id.clone()).collect();
    if tb.len() == 1 {
        for &di in &displays {
            let d = &mut s.devices[di];
            if matches!(d.connection.as_str(), "dp" | "dp-usb4") && d.port_ref.is_none() {
                d.dock = Some(tb[0].clone());
                d.info.retain(|(k, v)| !(k == "note" && v == "usbc-dp"));
                d.info.push(("note".into(), "dock-tb".into()));
            }
        }
    }

    // DisplayLink : l'écran est piloté par un adaptateur USB (souvent dans une station d'accueil)
    let mut adapters: Vec<usize> = (0..s.devices.len()).filter(|&i| vid_of(&s.devices[i]).as_deref() == Some(DISPLAYLINK_VID) && (s.devices[i].port_ref.is_some() || s.devices[i].dock.is_some())).collect();
    adapters.reverse();
    for &di in &displays {
        if s.devices[di].connection != "usb-display" || s.devices[di].port_ref.is_some() {
            continue;
        }
        let Some(ai) = adapters.pop() else { break };
        let a = s.devices[ai].clone();
        let d = &mut s.devices[di];
        if a.port_ref.is_some() {
            d.port_type = a.port_type;
        }
        d.port_ref = a.port_ref;
        d.dock = a.dock;
        d.info.push(("via".into(), a.name.into()));
    }
}

/// Station d'accueil (ou adaptateur multiport) : un hub branché directement sur une prise du PC, avec au moins un
/// élément qu'un simple hub n'a pas : appareil « Billboard » (sortie vidéo USB‑C), carte réseau, adaptateur
/// DisplayLink. Le hub d'un écran (même fabricant que l'écran) n'est pas une station : il appartient à l'écran.
/// Renvoie les prises qui portent une station ; la station devient un appareil de la liste.
pub fn detect_docks(s: &mut Snapshot) -> Vec<String> {
    let mut found = Vec::new();
    let mut created: Vec<Device> = Vec::new();
    for p in &s.ports {
        let Some(l) = p.link.as_ref().filter(|l| l.hub) else { continue };
        let monitor = s.devices.iter().any(|d| {
            d.category == "display" && matches!(d.connection.as_str(), "dp" | "dp-usb4") && edid_to_usb(d.vendor.as_deref().unwrap_or("")).is_some_and(|v| l.vid.eq_ignore_ascii_case(v))
        });
        let named = l.name.as_deref().map(dock_model).filter(|n| !n.is_empty());
        if monitor && named.is_none() {
            continue; // sauf si le hub se dit station (« ThinkPad Dock » avec un écran ThinkVision)
        }
        let members: Vec<&Device> = s.devices.iter().filter(|d| d.port_ref.as_deref() == Some(p.id.as_str()) && via_hub(d)).collect();
        let ethernet = members.iter().find(|d| d.connection == "ethernet-usb");
        let displaylink = members.iter().any(|d| vid_of(d).as_deref() == Some(DISPLAYLINK_VID));
        if !(l.billboard || ethernet.is_some() || displaylink) {
            continue;
        }
        found.push(p.id.clone());
        // Identifiant stable d'une prise à l'autre : celui du hub de la station
        let base = format!("DOCK:{}:{}", l.vid, l.pid);
        let mut id = base.clone();
        let mut n = 1;
        while created.iter().any(|d| d.id == id) || s.devices.iter().any(|d| d.id == id && d.port_ref.as_deref() != Some(p.id.as_str())) {
            n += 1;
            id = format!("{base}#{n}");
        }
        if s.devices.iter().any(|d| d.id == id) {
            continue; // déjà détectée (instantané enrichi deux fois)
        }
        let mut d = Device::new(&id, "dock", named.clone().unwrap_or_default(), if p.kind == "usb-c" { "usb-c" } else { "usb" });
        if named.is_none() {
            d.name_key = Some(
                if p.kind != "usb-c" {
                    "dockUsb"
                } else if l.self_powered {
                    "dock"
                } else {
                    "adapter"
                }
                .into(),
            );
        }
        d.vendor = l.vendor.clone().or_else(|| ethernet.and_then(|e| e.vendor.clone()));
        d.port_ref = Some(p.id.clone());
        d.port_type = Some(p.kind.clone());
        d.self_powered = l.self_powered;
        d.add_info("usbId", format!("VID {} · PID {}", l.vid, l.pid));
        created.push(d);
    }
    s.devices.extend(created);
    found
}

/// Nom de modèle d'une station quand son hub le donne (« ThinkPad USB-C Dock Gen2 USB Hub » → « ThinkPad USB-C Dock Gen2 »)
fn dock_model(hub_name: &str) -> String {
    let l = hub_name.to_lowercase();
    if !(l.contains("dock") || l.contains("station")) {
        return String::new();
    }
    let mut name = hub_name.trim().to_string();
    for suffix in ["USB 3.0 Hub", "USB 2.0 Hub", "USB3.0 Hub", "USB2.0 Hub", "USB Hub", "Hub"] {
        if name.to_lowercase().ends_with(&suffix.to_lowercase()) {
            name.truncate(name.len() - suffix.len());
            name = name.trim_end_matches([' ', '-']).to_string();
            break;
        }
    }
    name
}

/// Rattache à leur station (ou à l'écran dont le hub les porte) les appareils branchés dessus.
/// La station devient l'appareil principal de sa prise.
fn attach_to_docks(s: &mut Snapshot, docks: &[String]) {
    for port_id in docks {
        let Some(dock) = s.devices.iter().find(|d| d.category == "dock" && d.port_ref.as_deref() == Some(port_id)).map(|d| d.id.clone()) else { continue };
        for d in s.devices.iter_mut() {
            if d.id != dock && d.port_ref.as_deref() == Some(port_id) {
                d.dock = Some(dock.clone());
            }
        }
        if let Some(p) = s.ports.iter_mut().find(|p| &p.id == port_id) {
            p.device_id = Some(dock);
        }
    }
    // Hub intégré à un écran : ses appareils sont « branchés sur l'écran »
    for pi in 0..s.ports.len() {
        let (Some(display), Some(l)) = (s.ports[pi].display.clone(), s.ports[pi].link.clone()) else { continue };
        if docks.contains(&s.ports[pi].id) || !l.hub {
            continue;
        }
        let vendor = s.device(&display).and_then(|d| d.vendor.clone()).unwrap_or_default();
        if !edid_to_usb(&vendor).is_some_and(|v| l.vid.eq_ignore_ascii_case(v)) {
            continue;
        }
        let port_id = s.ports[pi].id.clone();
        for d in s.devices.iter_mut() {
            if d.id != display && d.port_ref.as_deref() == Some(port_id.as_str()) && via_hub(d) {
                d.dock = Some(display.clone());
            }
        }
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
        } else if d.dock.as_deref().is_some_and(|id| id.starts_with("DOCK:")) {
            "dock"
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
    let docks = detect_docks(s);
    link_displays(s, &docks);
    attach_to_docks(s, &docks);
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

    fn behind(mut d: Device, dock_port: &str) -> Device {
        d.port_ref = Some(dock_port.into());
        d.port_type = Some("usb-c".into());
        d.info.push(("via".into(), json!("USB Hub")));
        d.powered_by_hub = true;
        d
    }
    fn nic(id: &str, port_ref: &str) -> Device {
        let mut d = behind(Device::new(id, "network", "Realtek USB GbE Family Controller", "ethernet-usb"), port_ref);
        d.vendor = Some("Realtek".into());
        d
    }
    fn billboard_hub(vid: &str, name: &str) -> Link {
        Link { billboard: true, name: Some(name.into()), vendor: Some("Lenovo".into()), ..hub(vid) }
    }
    fn dock_of(s: &Snapshot) -> Vec<&Device> {
        s.devices.iter().filter(|d| d.category == "dock").collect()
    }

    #[test]
    fn station_usbc_deux_ecrans_ethernet_clavier() {
        let ports = vec![port("a1", "usb-a", None, None), port("c1", "usb-c", Some(Link { billboard: true, ..hub("2109") }), Some("KB"))];
        let s = snap(ports, vec![display("D1", "DEL", "dp"), display("D2", "SAM", "dp"), nic("NET", "c1"), behind(usb("KB", "c1", 0.5), "c1")]);
        let docks = dock_of(&s);
        assert_eq!(docks.len(), 1);
        let dock = docks[0];
        assert_eq!(dock.id, "DOCK:2109:0001");
        assert_eq!(dock.name_key.as_deref(), Some("dock"));
        assert_eq!(dock.vendor.as_deref(), Some("Realtek"), "fabricant du hub inconnu : celui de la carte réseau");
        assert_eq!(s.ports[1].device_id.as_deref(), Some(dock.id.as_str()), "la station est l'appareil principal de sa prise");
        for id in ["D1", "D2", "NET", "KB"] {
            let d = s.device(id).unwrap();
            assert_eq!(d.dock.as_deref(), Some(dock.id.as_str()), "{id} rattaché à la station");
            assert_eq!(d.port_ref.as_deref(), Some("c1"));
        }
        assert!(has(s.device("D1").unwrap(), "usbc-dock") && has(s.device("D2").unwrap(), "usbc-dock"));
        assert_eq!(s.ports[1].watts, None, "la station alimente ses appareils");
        assert_eq!(s.power.usb_w, 0.0);
    }

    #[test]
    fn station_lenovo_nommee_par_son_hub() {
        let ports = vec![port("c1", "usb-c", Some(billboard_hub("17EF", "ThinkPad USB-C Dock Gen2 USB Hub")), None)];
        let s = snap(ports, vec![display("D", "LEN", "dp")]);
        let dock = dock_of(&s)[0];
        assert_eq!(dock.name, "ThinkPad USB-C Dock Gen2");
        assert_eq!(dock.name_key, None);
        assert_eq!(dock.vendor.as_deref(), Some("Lenovo"));
        // Écran Lenovo sur station Lenovo : le nom du hub (« Dock ») dit que c'est une station, pas le hub de l'écran
        assert_eq!(s.device("D").unwrap().dock.as_deref(), Some(dock.id.as_str()));
    }

    #[test]
    fn hub_d_un_ecran_n_est_pas_une_station() {
        // Écran Dell USB‑C avec hub, Ethernet et une souris branchée dessus
        let ports = vec![port("c1", "usb-c", Some(Link { billboard: true, ..hub("413C") }), Some("M"))];
        let s = snap(ports, vec![display("D", "DEL", "dp"), nic("NET", "c1"), behind(usb("M", "c1", 0.1), "c1")]);
        assert!(dock_of(&s).is_empty());
        assert_eq!(s.device("M").unwrap().dock.as_deref(), Some("D"), "branchée sur l'écran");
        assert_eq!(s.device("NET").unwrap().dock.as_deref(), Some("D"));
        assert_eq!(s.ports[0].device_id.as_deref(), Some("D"));
    }

    #[test]
    fn simple_hub_et_adaptateur_multiport() {
        // Hub USB ordinaire avec un clavier : pas une station
        let s = snap(vec![port("c1", "usb-c", Some(hub("05E3")), Some("KB"))], vec![behind(usb("KB", "c1", 0.5), "c1")]);
        assert!(dock_of(&s).is_empty());
        assert_eq!(s.device("KB").unwrap().dock, None);
        // Adaptateur alimenté par le PC, avec Ethernet : « adaptateur multiport »
        let bus = Link { self_powered: false, milliamps: Some(100), ..hub("2109") };
        let s = snap(vec![port("c1", "usb-c", Some(bus), None)], vec![nic("NET", "c1")]);
        assert_eq!(dock_of(&s)[0].name_key.as_deref(), Some("adapter"));
        // Station DisplayLink sur une prise USB‑A
        let mut dl = behind(usb("DL", "a1", 0.0), "a1");
        dl.info.push(("usbId".into(), json!("VID 17E9 · PID 4301")));
        let mut screen = display("U", "DEL", "usb-display");
        screen.port_type = Some("usb-display".into());
        let s = snap(vec![port("a1", "usb-a", Some(hub("17EF")), None)], vec![dl, screen]);
        let dock = dock_of(&s)[0].id.clone();
        assert_eq!(s.device(&dock).unwrap().name_key.as_deref(), Some("dockUsb"));
        assert_eq!(s.device("U").unwrap().dock.as_deref(), Some(dock.as_str()));
        assert_eq!(s.device("U").unwrap().port_ref.as_deref(), Some("a1"));
    }

    #[test]
    fn station_thunderbolt_et_conseil() {
        // Station Thunderbolt 3 : créée par le collecteur (contrôleur USB de la station), sans prise connue
        let mut tb = Device::new("DOCK:PCI\\VEN_1B21", "dock", "", "thunderbolt");
        tb.name_key = Some("dockTb".into());
        tb.port_type = Some("thunderbolt".into());
        let mut disk = Device::new("SSD", "storage", "SSD", "usb");
        disk.dock = Some(tb.id.clone());
        disk.speed_mbps = Some(480.0);
        disk.capable_mbps = Some(5000.0);
        let s = snap(vec![port("c1", "usb-c", None, None)], vec![tb, display("D", "DEL", "dp"), disk]);
        let d = s.device("D").unwrap();
        assert_eq!(d.dock.as_deref(), Some("DOCK:PCI\\VEN_1B21"));
        assert!(has(d, "dock-tb") && !has(d, "usbc-dp"));
        assert_eq!(s.advice[0].cause.as_deref(), Some("dock"));
    }

    #[test]
    fn enrichi_deux_fois_une_seule_station() {
        let ports = vec![port("c1", "usb-c", Some(Link { billboard: true, ..hub("2109") }), None)];
        let mut s = snap(ports, vec![display("D", "DEL", "dp")]);
        enrich(&mut s);
        assert_eq!(dock_of(&s).len(), 1);
        assert!(serde_json::to_string(&s).unwrap().contains("\"dock\":\"DOCK:2109:0001\""));
    }
}
