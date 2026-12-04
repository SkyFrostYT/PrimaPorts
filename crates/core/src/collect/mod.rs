//! Collecteur natif : ce qui est branché sur le PC, lu directement auprès de Windows.
//! Même résultat que `collect.ps1` (PrimaPorts 1.x), section par section, sans PowerShell ni WMI :
//! une collecte prend quelques dizaines de millisecondes au lieu de ~0,4 s, et rien ne reste chargé entre deux.
pub mod system;
pub mod usb;

use crate::model::{now_iso, Computer, Device, Link, Port, Power, Snapshot};
use crate::win::{DevInfo, Key};
use serde_json::{json, Value};
use std::collections::HashMap;
use usb::Lane;
use windows_sys::core::GUID;
use windows_sys::Win32::Foundation::DEVPROPKEY;
use windows_sys::Win32::System::Registry::HKEY_LOCAL_MACHINE;

const fn key(g: u128, pid: u32) -> DEVPROPKEY {
    DEVPROPKEY {
        fmtid: GUID::from_u128(g),
        pid,
    }
}
const DEVICE_DESC: DEVPROPKEY = key(0xa45c254e_df1c_4efd_8020_67d146a850e0, 2);
const SERVICE: DEVPROPKEY = key(0xa45c254e_df1c_4efd_8020_67d146a850e0, 6);
const CLASS: DEVPROPKEY = key(0xa45c254e_df1c_4efd_8020_67d146a850e0, 9);
const MANUFACTURER: DEVPROPKEY = key(0xa45c254e_df1c_4efd_8020_67d146a850e0, 13);
const FRIENDLY_NAME: DEVPROPKEY = key(0xa45c254e_df1c_4efd_8020_67d146a850e0, 14);
const ADDRESS: DEVPROPKEY = key(0xa45c254e_df1c_4efd_8020_67d146a850e0, 30);
const BUS_DESC: DEVPROPKEY = key(0x540b947e_8b40_45bc_a8a2_6a0b894cbda2, 4);
const PROBLEM: DEVPROPKEY = key(0x4340a6c5_93fa_4706_972c_7b648008a5a7, 3);
const PARENT: DEVPROPKEY = key(0x4340a6c5_93fa_4706_972c_7b648008a5a7, 8);
const IN_LOCAL_MACHINE: DEVPROPKEY = key(0x8c7ed206_3f8a_4827_b3ab_ae9e1faefc6c, 4);
const BT_CONNECTED: DEVPROPKEY = key(0x83da6326_97a6_4088_9453_a1923f573b29, 15);
const BT_COD: DEVPROPKEY = key(0x2bd67d8b_8beb_48d5_87e0_6cda3428040a, 10);
const BT_BATTERY: DEVPROPKEY = key(0x104ea319_6ee2_4701_bd47_8ddbf425bbe5, 2);

/// Un périphérique présent, tel que Windows le décrit
#[derive(Clone, Debug, Default)]
pub struct Node {
    pub id: String,
    pub name: Option<String>,
    pub class: Option<String>,
    pub service: Option<String>,
    pub manufacturer: Option<String>,
    pub bus_desc: Option<String>,
    pub parent: Option<String>,
    pub problem: i64,
    pub address: i64,
    pub in_local_machine: bool,
    /// Windows a dit si le périphérique fait partie du PC (propriété absente sur de vieux pilotes)
    pub local_known: bool,
    pub bt_connected: bool,
    pub bt_cod: i64,
    pub bt_battery: i64,
}

/// Tous les périphériques présents, en un seul passage (SetupAPI)
pub fn nodes() -> Vec<Node> {
    let mut list = Vec::new();
    let Some(set) = DevInfo::present(None) else {
        return list;
    };
    let mut buf = vec![0u8; 2048];
    for i in 0.. {
        let Some(d) = set.device(i) else { break };
        let Some(id) = set.instance_id(&d) else {
            continue;
        };
        let mut n = Node {
            name: set
                .prop_string(&d, &FRIENDLY_NAME, &mut buf)
                .or_else(|| set.prop_string(&d, &DEVICE_DESC, &mut buf)),
            class: set.prop_string(&d, &CLASS, &mut buf),
            service: set.prop_string(&d, &SERVICE, &mut buf),
            manufacturer: set.prop_string(&d, &MANUFACTURER, &mut buf),
            bus_desc: set.prop_string(&d, &BUS_DESC, &mut buf),
            parent: set.prop_string(&d, &PARENT, &mut buf),
            problem: set.prop_num(&d, &PROBLEM, &mut buf).unwrap_or(0),
            address: set.prop_num(&d, &ADDRESS, &mut buf).unwrap_or(-1),
            bt_battery: -1,
            ..Default::default()
        };
        if let Some(v) = set.prop_num(&d, &IN_LOCAL_MACHINE, &mut buf) {
            n.in_local_machine = v != 0;
            n.local_known = true;
        }
        if id.len() >= 3 && id[..3].eq_ignore_ascii_case("BTH") {
            n.bt_connected = set.prop_num(&d, &BT_CONNECTED, &mut buf).unwrap_or(0) != 0;
            n.bt_cod = set.prop_num(&d, &BT_COD, &mut buf).unwrap_or(0);
            n.bt_battery = set.prop_num(&d, &BT_BATTERY, &mut buf).unwrap_or(-1);
        }
        n.id = id;
        list.push(n);
    }
    list
}

fn vendor_name(vid: &str) -> Option<&'static str> {
    Some(match vid {
        "046D" => "Logitech",
        "1532" => "Razer",
        "045E" => "Microsoft",
        "1038" => "SteelSeries",
        "0951" => "Kingston",
        "0781" => "SanDisk",
        "090C" => "Silicon Motion",
        "05AC" => "Apple",
        "04E8" => "Samsung",
        "2717" => "Xiaomi",
        "18D1" => "Google",
        "13D3" => "IMC Networks",
        "0BDA" => "Realtek",
        "8087" => "Intel",
        "1B1C" => "Corsair",
        "3434" => "Keychron",
        "258A" => "Sinowealth",
        "0B05" => "ASUS",
        "17EF" => "Lenovo",
        "413C" => "Dell",
        "03F0" => "HP",
        "04A9" => "Canon",
        "04B8" => "Epson",
        "054C" => "Sony",
        "057E" => "Nintendo",
        "0D8C" => "C-Media",
        "1915" => "Nordic",
        "0E8D" => "MediaTek",
        "322E" => "Sonix",
        "2109" => "VIA Labs",
        "05E3" => "Genesys Logic",
        "152D" => "JMicron",
        "174C" => "ASMedia",
        "1058" => "Western Digital",
        "0BC2" => "Seagate",
        "14CD" => "Super Top",
        "1E7D" => "ROCCAT",
        "0C45" => "Microdia",
        "046A" => "Cherry",
        "20A0" => "Clay Logic",
        "1050" => "Yubico",
        "0A12" => "CSR",
        "2357" => "TP-Link",
        "0846" => "Netgear",
        "2001" => "D-Link",
        "0B95" => "ASIX",
        "1A86" => "QinHeng",
        _ => return None,
    })
}

fn lower(s: &str) -> String {
    s.to_lowercase()
}
fn contains_any(s: &str, words: &[&str]) -> bool {
    let l = lower(s);
    words.iter().any(|w| l.contains(w))
}
/// Nom générique donné par Windows (« Périphérique USB composite », « HID-compliant mouse »…)
fn is_generic(name: &str) -> bool {
    let l = lower(name);
    const PREFIXES: [&str; 12] = [
        "périphérique usb composite",
        "usb composite device",
        "usb input device",
        "périphérique hid",
        "hid-compliant",
        "périphérique conforme aux",
        "périphérique clavier pih",
        "hid keyboard device",
        "souris hid",
        "hid-compliant mouse",
        "périphérique usb",
        "generic usb",
    ];
    if PREFIXES.iter().any(|p| l.starts_with(p)) {
        return true;
    }
    // « Périphérique d'entrée USB » (apostrophe droite ou typographique)
    l.starts_with("périphérique d")
        && l.chars()
            .skip("périphérique d".chars().count() + 1)
            .collect::<String>()
            .starts_with("entrée usb")
}
/// Fabricant USB d'un identifiant Windows (« USB\\VID_17EF&PID_3060\\… », « HID\\VID_17EF&… »)
fn usb_vid(id: &str) -> Option<String> {
    let up = id.to_ascii_uppercase();
    let i = up.find("VID_")?;
    up.get(i + 4..i + 8)
        .filter(|v| v.chars().all(|c| c.is_ascii_hexdigit()))
        .map(String::from)
}
/// Fabricant utile (pas « (Périphériques standard) », « Microsoft »…)
fn useful_maker(m: &Option<String>) -> Option<String> {
    m.as_ref()
        .filter(|m| !(m.starts_with('(') || m.contains("Standard") || m.contains("Microsoft")))
        .cloned()
}

/// Rattachement d'un appareil à une prise du PC
struct Attachment {
    lane: Lane,
    /// L'appareil USB lui-même (celui que Windows éjecte)
    node: String,
    root: Lane,
    connector: Option<usize>,
    hubs: Vec<String>,
    self_hub: bool,
    /// Contrôleur USB d'une station Thunderbolt qui porte l'appareil
    dock: Option<String>,
}

pub struct Collector {
    computer: Option<Computer>,
    edid: HashMap<String, Option<system::Edid>>,
}

impl Default for Collector {
    fn default() -> Self {
        Self::new()
    }
}

impl Collector {
    pub fn new() -> Self {
        Collector {
            computer: None,
            edid: HashMap::new(),
        }
    }

    pub fn collect(&mut self) -> Snapshot {
        let all = nodes();
        let mut by_id: HashMap<String, usize> = HashMap::with_capacity(all.len());
        let mut children: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, n) in all.iter().enumerate() {
            by_id.insert(n.id.to_uppercase(), i);
            if let Some(p) = &n.parent {
                children.entry(p.to_uppercase()).or_default().push(i);
            }
        }
        let node = |id: &str| by_id.get(&id.to_uppercase()).map(|&i| &all[i]);
        let descendants = |root: &Node| {
            let mut out = Vec::new();
            let mut stack = vec![(root.id.to_uppercase(), 3)];
            while let Some((id, depth)) = stack.pop() {
                for &k in children.get(&id).map(Vec::as_slice).unwrap_or(&[]) {
                    out.push(&all[k]);
                    if depth > 1 {
                        stack.push((all[k].id.to_uppercase(), depth - 1));
                    }
                }
            }
            out
        };

        // ------------------------------------------------------------ prises USB physiques
        let lanes = usb::read();
        // Contrôleur USB qui n'appartient pas au PC : celui d'une station Thunderbolt 3, relié en PCI Express.
        // Ses prises sont celles de la station, pas du PC.
        let mut ext_root: HashMap<String, String> = HashMap::new();
        for l in lanes.iter().filter(|l| l.hub_is_root) {
            let ctrl = node(&l.hub)
                .and_then(|h| h.parent.as_deref())
                .and_then(node);
            if let Some(c) = ctrl.filter(|c| c.local_known && !c.in_local_machine) {
                ext_root.insert(l.hub.to_uppercase(), c.id.clone());
            }
        }
        let lane_index: HashMap<String, usize> = lanes
            .iter()
            .enumerate()
            .map(|(i, l)| (format!("{}|{}", l.hub.to_uppercase(), l.port), i))
            .collect();
        let mut ports: Vec<Port> = Vec::new();
        let mut port_lanes: Vec<Vec<usize>> = Vec::new();
        let mut lane_port: HashMap<String, usize> = HashMap::new();
        let mut hubs: Vec<&str> = Vec::new();
        for l in &lanes {
            if l.hub_is_root
                && l.user_connectable
                && !hubs.contains(&l.hub.as_str())
                && !ext_root.contains_key(&l.hub.to_uppercase())
            {
                hubs.push(&l.hub);
            }
        }
        for hub in hubs {
            // Une prise physique = une voie USB 2 + ses voies USB 3 « compagnes » (deux pour l'USB‑C réversible)
            let mut groups: Vec<(String, Vec<usize>)> = Vec::new();
            let mut idx: Vec<usize> = (0..lanes.len())
                .filter(|&i| {
                    lanes[i].hub == hub && lanes[i].hub_is_root && lanes[i].user_connectable
                })
                .collect();
            idx.sort_by_key(|&i| lanes[i].port);
            for &i in idx.iter().filter(|&&i| !lanes[i].usb3) {
                groups.push((lanes[i].port.to_string(), vec![i]));
            }
            for &i in idx.iter().filter(|&&i| lanes[i].usb3) {
                let k = lanes[i].companion.to_string();
                match groups
                    .iter_mut()
                    .find(|(gk, _)| lanes[i].companion != 0 && *gk == k)
                {
                    Some((_, g)) => g.push(i),
                    None => groups.push((format!("ss{}", lanes[i].port), vec![i])),
                }
            }
            for (_, g) in groups {
                let id = format!(
                    "{}|{}",
                    hub,
                    g.iter()
                        .map(|&i| lanes[i].port.to_string())
                        .collect::<Vec<_>>()
                        .join("+")
                );
                let mut p = Port::new(
                    id,
                    if g.iter().any(|&i| lanes[i].type_c) {
                        "usb-c"
                    } else {
                        "usb-a"
                    },
                    g.iter().any(|&i| lanes[i].usb3),
                );
                // 10 Gbit/s ou plus constaté : un appareil branché y fonctionne en SuperSpeedPlus
                p.ss_plus = g
                    .iter()
                    .any(|&i| lanes[i].connected && lanes[i].super_speed_plus);
                for &i in &g {
                    lane_port.insert(
                        format!("{}|{}", lanes[i].hub.to_uppercase(), lanes[i].port),
                        ports.len(),
                    );
                }
                ports.push(p);
                port_lanes.push(g);
            }
        }
        // Numéro d'ordre quand plusieurs prises sont du même type (USB‑A 2.0 n°1, n°2…)
        let mut kinds: Vec<(String, bool)> = Vec::new();
        for p in &ports {
            if !kinds.contains(&(p.kind.clone(), p.usb3)) {
                kinds.push((p.kind.clone(), p.usb3));
            }
        }
        for (k, u) in kinds {
            let same: Vec<usize> = (0..ports.len())
                .filter(|&i| ports[i].kind == k && ports[i].usb3 == u)
                .collect();
            if same.len() > 1 {
                for (n, &i) in same.iter().enumerate() {
                    ports[i].n = Some(n as u32 + 1);
                }
            }
        }

        // Remonte de l'appareil jusqu'à la prise du PC, en traversant d'éventuels hubs externes
        let attach = |instance: &str| -> Option<Attachment> {
            let mut cur = node(instance)?;
            let (mut own, mut own_node, mut hub_names, mut self_hub) =
                (None::<&Lane>, String::new(), Vec::new(), false);
            for _ in 0..8 {
                let parent = cur.parent.as_ref()?.to_uppercase();
                if let Some(&li) = lane_index.get(&format!("{}|{}", parent, cur.address)) {
                    let lane = &lanes[li];
                    if own.is_none() {
                        own = Some(lane);
                        own_node = cur.id.clone();
                    } else if lane.self_powered {
                        // Un hub alimenté séparément (écran, station…) fournit le courant
                        self_hub = true;
                    }
                    if lane.hub_is_root {
                        let dock = ext_root.get(&parent).cloned();
                        let mut root = lane.clone();
                        if dock.is_some() {
                            root.user_connectable = true; // tout ce qui est branché sur la station est externe
                            self_hub = true; // et alimenté par elle
                        }
                        return Some(Attachment {
                            lane: own.unwrap().clone(),
                            node: own_node,
                            root,
                            connector: lane_port.get(&format!("{}|{}", parent, lane.port)).copied(),
                            hubs: hub_names,
                            self_hub,
                            dock,
                        });
                    }
                    if let Some(name) = node(&parent).and_then(|h| h.name.clone()) {
                        hub_names.push(name);
                    }
                }
                cur = node(&parent)?;
            }
            None
        };
        // Ajoute à un appareil sa prise, sa vitesse et sa puissance déclarée
        let set_usb_info = |d: &mut Device, att: &Option<Attachment>, ports: &mut Vec<Port>| {
            let Some(att) = att else { return };
            if let Some(c) = att.connector {
                d.port_type = Some(ports[c].kind.clone());
                d.port_ref = Some(ports[c].id.clone());
                if ports[c].device_id.is_none() {
                    ports[c].device_id = Some(d.id.clone());
                }
            }
            if !att.hubs.is_empty() {
                d.add_info("via", att.hubs.join(" → "));
            }
            if att.self_hub {
                d.powered_by_hub = true;
            }
            if let Some(c) = &att.dock {
                d.dock = Some(format!("DOCK:{c}"));
            }
            let l = &att.lane;
            if l.connected {
                d.speed_mbps = match l.speed {
                    0 => Some(1.5),
                    1 => Some(12.0),
                    2 => Some(480.0),
                    3 => Some(if l.super_speed_plus { 10000.0 } else { 5000.0 }),
                    _ => None,
                };
                // Vitesse dont l'appareil est capable (repère une prise, un câble ou un hub trop lent)
                d.capable_mbps = if l.ssp_capable {
                    Some(10000.0)
                } else if l.ss_capable {
                    Some(5000.0)
                } else {
                    None
                };
                if l.max_power_ma >= 0 {
                    d.milliamps = Some(l.max_power_ma);
                    d.self_powered = l.self_powered && l.max_power_ma == 0;
                    if !d.self_powered {
                        d.watts =
                            Some((l.max_power_ma as f64 * 5.0 / 1000.0 * 100.0).round() / 100.0);
                    }
                }
            }
        };

        let mut devices: Vec<Device> = Vec::new();

        // ------------------------------------------------------------ appareils USB
        for r in &all {
            let up = r.id.to_uppercase();
            let Some(rest) = up.strip_prefix("USB\\VID_") else {
                continue;
            };
            if rest.len() < 14 || &rest[4..9] != "&PID_" || rest.as_bytes().get(13) != Some(&b'\\')
            {
                continue;
            }
            let (vid, pidv) = (r.id[8..12].to_uppercase(), r.id[17..21].to_uppercase());
            if up.contains("&MI_") || up.contains("ROOT_HUB") {
                continue;
            }
            if r.class
                .as_deref()
                .is_some_and(|c| c.eq_ignore_ascii_case("USB"))
                && r.name
                    .as_deref()
                    .is_some_and(|n| contains_any(n, &["hub", "concentrateur"]))
            {
                continue;
            }
            if r.service
                .as_deref()
                .is_some_and(|s| contains_any(s, &["usbstor", "uaspstor"]))
            {
                continue; // traité avec les disques
            }
            let att = attach(&r.id);
            // Intégré : déclaré comme tel par Windows, ou branché sur une voie interne
            if r.in_local_machine || att.as_ref().is_some_and(|a| !a.root.user_connectable) {
                continue;
            }
            let kids = descendants(r);
            let classes: Vec<String> = kids
                .iter()
                .filter_map(|k| k.class.clone())
                .chain(r.class.clone())
                .map(|c| c.to_lowercase())
                .collect();
            let has = |c: &str| classes.iter().any(|x| x == c);
            if has("net") && !has("bluetooth") {
                continue; // traité dans la section Réseau
            }
            let cat = if has("wpd") {
                "phone"
            } else if has("camera") || has("image") {
                "camera"
            } else if has("mouse") || has("keyboard") {
                let mut mk: Vec<&&Node> = kids
                    .iter()
                    .filter(|k| {
                        k.class.as_deref().is_some_and(|c| {
                            c.eq_ignore_ascii_case("mouse") || c.eq_ignore_ascii_case("keyboard")
                        })
                    })
                    .collect();
                mk.sort_by(|a, b| a.id.cmp(&b.id));
                if mk
                    .first()
                    .and_then(|k| k.class.as_deref())
                    .is_some_and(|c| c.eq_ignore_ascii_case("mouse"))
                {
                    "mouse"
                } else {
                    "keyboard"
                }
            } else if classes.iter().any(|c| c == "xnacomposite" || c == "xboxcomposite" || c == "xinput")
                // Manette avant l'audio : beaucoup de manettes ont une prise casque intégrée
                || kids.iter().copied().chain(std::iter::once(r)).any(|k| k.name.as_deref().is_some_and(|n| {
                    contains_any(n, &["game controller", "gamecontroller", "contrôleur de jeu", "gamepad", "manette", "xbox", "dualsense", "dualshock", "wireless controller"])
                }))
            {
                "gamepad"
            } else if has("media") || has("audioendpoint") {
                "audio"
            } else if has("bluetooth") {
                "network"
            } else if has("printer") {
                "printer"
            } else {
                "usb"
            };
            let mut name = if r
                .class
                .as_deref()
                .is_some_and(|c| c.eq_ignore_ascii_case("USB"))
                || r.name.is_none()
            {
                r.bus_desc.clone()
            } else {
                r.name.clone()
            };
            if name
                .as_deref()
                .is_none_or(|n| n.is_empty() || is_generic(n))
            {
                let better = kids.iter().copied().chain(std::iter::once(r)).find(|k| {
                    k.name
                        .as_deref()
                        .is_some_and(|n| !n.is_empty() && !is_generic(n))
                });
                name = better
                    .and_then(|b| b.name.clone())
                    .or_else(|| r.bus_desc.clone())
                    .or_else(|| r.name.clone());
            }
            let name = name.unwrap_or_default();
            let vendor = vendor_name(&vid)
                .map(String::from)
                .or_else(|| useful_maker(&r.manufacturer));
            // Fonctions de l'appareil (les sorties audio ont leur propre ligne « Audio »)
            let mut functions: Vec<String> = Vec::new();
            for k in &kids {
                if let Some(n) = &k.name {
                    let skip = k.class.as_deref().is_some_and(|c| {
                        ["usb", "hidclass", "audioendpoint"].contains(&c.to_lowercase().as_str())
                    });
                    if !n.is_empty() && *n != name && !skip && !functions.contains(n) {
                        functions.push(n.clone());
                    }
                }
            }
            let mut d = Device::new(&r.id, cat, name, "usb");
            d.vendor = vendor;
            d.status = if r.problem == 0 { "connected" } else { "error" }.into();
            d.add_info("usbId", format!("VID {vid} · PID {pidv}"));
            d.add_info("functions", functions.join(", "));
            d.add_info(
                "driver",
                r.service.clone().map(Value::from).unwrap_or(Value::Null),
            );
            d.add_info(
                "state",
                if r.problem == 0 {
                    json!("ok")
                } else {
                    json!(r.problem)
                },
            );
            set_usb_info(&mut d, &att, &mut ports);
            devices.push(d);
        }

        // ------------------------------------------------------------ stockage USB (clés, disques externes)
        let disks: Vec<(system::Disk, Attachment)> = system::disks()
            .into_iter()
            .filter_map(|disk| {
                let att = attach(&disk.instance)?;
                att.root.user_connectable.then_some((disk, att)) // disques internes exclus
            })
            .collect();
        let vols = system::volumes(&disks.iter().map(|(d, _)| d.number).collect::<Vec<_>>());
        for (disk, att) in disks {
            let raw = node(&disk.instance)
                .and_then(|n| n.name.clone())
                .unwrap_or_default();
            let model = ["USB Device", "SCSI Disk Device"]
                .iter()
                .fold(raw.clone(), |m, suffix| {
                    if m.to_lowercase().ends_with(&suffix.to_lowercase()) {
                        m[..m.len() - suffix.len()].trim_end().to_string()
                    } else {
                        m
                    }
                });
            let mut d = Device::new(&disk.instance, "storage", model, "usb");
            d.add_info("capacity", disk.size);
            d.add_info(
                "media",
                if disk.removable {
                    "removable"
                } else if disk.usb_bus {
                    "external"
                } else {
                    "fixed"
                },
            );
            d.add_info("serial", disk.serial.clone());
            let (mut tot, mut free) = (0.0, 0.0);
            for v in vols.get(&disk.number).map(Vec::as_slice).unwrap_or(&[]) {
                d.info.push(("volume".into(), json!({ "letter": v.letter, "label": if v.label.is_empty() { Value::Null } else { json!(v.label) }, "fs": v.fs, "size": v.size, "free": v.free })));
                tot += v.size;
                free += v.free;
            }
            if tot > 0.0 {
                d.usage = Some((100.0 * (1.0 - free / tot)).round() as i64);
            }
            let node_id = att.node.clone();
            set_usb_info(&mut d, &Some(att), &mut ports);
            if node_id.len() > 4 && node_id[..4].eq_ignore_ascii_case("USB\\") {
                d.eject = Some(node_id); // appareil USB à éjecter (pas le disque lui-même)
            }
            devices.push(d);
        }

        // ------------------------------------------------------------ écrans externes
        // Types de liaison (D3DKMDT_VIDEO_OUTPUT_TECHNOLOGY) : 16 écran USB (DisplayLink…), 18 DisplayPort dans USB4
        let has_usbc = ports.iter().any(|p| p.kind == "usb-c");
        let mut raw_displays = Vec::new();
        for t in system::display_targets() {
            let instance = node(&t.instance)
                .map(|n| n.id.clone())
                .unwrap_or(t.instance.clone());
            let id = format!("{instance}_0"); // même identifiant que la version 1.x (nom WMI)
            raw_displays.push(json!({ "instance": id, "tech": t.tech }));
            // Intégré (LVDS, eDP, UDI intégré, 0x80000000), virtuel (17) ou pas encore initialisé (-2) : ignoré
            if t.tech == 0x8000_0000 || t.tech == 0xFFFF_FFFE || matches!(t.tech, 6 | 11 | 13 | 17)
            {
                continue;
            }
            let conn = match t.tech {
                0 => "vga",
                4 => "dvi",
                5 => "hdmi",
                10 => "dp",
                15 => "wireless-display",
                16 => "usb-display",
                18 => "dp-usb4",
                _ => "video",
            };
            let edid = self
                .edid
                .entry(instance.clone())
                .or_insert_with(|| system::read_edid(&instance))
                .clone()
                .unwrap_or_default();
            let name = [
                edid.name.clone(),
                t.friendly.clone(),
                node(&instance)
                    .and_then(|n| n.name.clone())
                    .unwrap_or_default(),
            ]
            .into_iter()
            .find(|n| !n.is_empty())
            .unwrap_or_default();
            let mut d = Device::new(&id, "display", name, conn);
            d.vendor = (!edid.vendor.is_empty()).then(|| edid.vendor.clone());
            d.add_info("model", instance.split('\\').nth(1).unwrap_or(""));
            d.add_info(
                "diagonal",
                edid.diagonal.map(Value::from).unwrap_or(Value::Null),
            );
            d.add_info("serial", edid.serial.clone());
            if edid.year > 1990 {
                d.add_info("made", json!({ "year": edid.year, "week": edid.week }));
            }
            if conn == "dp" && has_usbc {
                d.add_info("note", "usbc-dp");
            }
            d.port_type = Some(conn.into());
            devices.push(d);
        }

        // ------------------------------------------------------------ Bluetooth (appareils connectés)
        let mut bt_hosts: Vec<(String, usize)> = Vec::new();
        for b in &all {
            let up = b.id.to_uppercase();
            let (is_le, rest) = if let Some(r) = up.strip_prefix("BTHENUM\\DEV_") {
                (false, r)
            } else if let Some(r) = up.strip_prefix("BTHLE\\DEV_") {
                (true, r)
            } else {
                continue;
            };
            if !b.bt_connected
                || rest.len() < 12
                || !rest[..12].chars().all(|c| c.is_ascii_hexdigit())
            {
                continue;
            }
            let raw = &rest[..12];
            let (major, minor) = ((b.bt_cod >> 8) & 0x1F, (b.bt_cod >> 6) & 0x3);
            let n = b.name.clone().unwrap_or_default();
            let cat = match major {
                2 => Some("phone"),
                4 => Some("audio"),
                6 => Some("printer"),
                5 if minor == 1 => Some("keyboard"),
                5 if minor == 2 => Some("mouse"),
                _ => None,
            }
            .unwrap_or_else(|| {
                if contains_any(&n, &["key", "clavier", "kb"]) {
                    "keyboard"
                } else if contains_any(
                    &n,
                    &["mouse", "souris", "mx master", "mx anywhere", "trackpad"],
                ) {
                    "mouse"
                } else if contains_any(
                    &n,
                    &[
                        "buds",
                        "pods",
                        "jbl",
                        "bose",
                        "sony wh",
                        "headset",
                        "casque",
                        "speaker",
                        "enceinte",
                        "boom",
                        "charge",
                        "flip",
                        "soundcore",
                        "beats",
                    ],
                ) {
                    "audio"
                } else if contains_any(
                    &n,
                    &[
                        "redmi", "galaxy", "iphone", "pixel", "xiaomi", "oneplus", "phone",
                        "honor", "huawei", "oppo",
                    ],
                ) {
                    "phone"
                } else {
                    "usb"
                }
            });
            // Niveau de batterie : publié sur le nœud de l'appareil ou sur son profil mains-libres
            let batt = if b.bt_battery >= 0 {
                b.bt_battery
            } else {
                all.iter()
                    .find(|x| x.bt_battery >= 0 && x.id.to_uppercase().contains(raw))
                    .map(|x| x.bt_battery)
                    .unwrap_or(-1)
            };
            let mut d = Device::new(
                &b.id,
                cat,
                n.clone(),
                if is_le { "bluetooth-le" } else { "bluetooth" },
            );
            d.tags = vec!["bluetooth".into()];
            d.add_info(
                "btAddress",
                raw.as_bytes()
                    .chunks(2)
                    .map(|c| String::from_utf8_lossy(c).into_owned())
                    .collect::<Vec<_>>()
                    .join(":"),
            );
            d.port_type = Some("bluetooth".into());
            if batt >= 0 {
                d.battery = Some(batt);
            }
            if !n.is_empty() {
                bt_hosts.push((n.to_lowercase(), devices.len())); // sans nom, impossible de lui rattacher une sortie audio
            }
            devices.push(d);
        }

        // ------------------------------------------------------------ audio : sorties des appareils, jack du PC
        let by_device: HashMap<String, usize> = devices
            .iter()
            .enumerate()
            .map(|(i, d)| (d.id.to_uppercase(), i))
            .collect();
        for a in &all {
            if !a
                .class
                .as_deref()
                .is_some_and(|c| c.eq_ignore_ascii_case("AudioEndpoint"))
            {
                continue;
            }
            let Some(n) = a.name.clone().filter(|n| !n.is_empty()) else {
                continue;
            };
            // Comparaison littérale : un nom Bluetooth contenant [ ] * ? n'est pas un motif
            let ln = n.to_lowercase();
            let mut host = bt_hosts
                .iter()
                .filter(|(bn, _)| ln.contains(bn.as_str()))
                .map(|(_, i)| *i)
                .next_back();
            // Audio d'un appareil USB (manette, casque USB…) : rattaché à cet appareil, jamais compté comme jack
            let mut cur = a.parent.as_deref().and_then(node);
            for _ in 0..4 {
                if host.is_some() {
                    break;
                }
                let Some(c) = cur else { break };
                host = by_device.get(&c.id.to_uppercase()).copied();
                cur = c.parent.as_deref().and_then(node);
            }
            if let Some(h) = host {
                devices[h].info.push(("audio".into(), json!(n)));
                continue;
            }
            // Jack du PC : sortie de la carte son intégrée, au nom de casque / ligne, que Windows signale active
            let parent_up = a.parent.clone().unwrap_or_default().to_uppercase();
            let jack_name = [
                "casque",
                "écouteurs",
                "headphone",
                "headset",
                "line",
                "ligne",
                "entrée ligne",
                "sortie ligne",
                "micro externe",
                "external mic",
            ]
            .iter()
            .any(|p| ln.starts_with(p));
            if !a.in_local_machine
                || ["USB", "BTH", "SWD", "ROOT"]
                    .iter()
                    .any(|p| parent_up.starts_with(p))
                || !jack_name
                || !endpoint_active(&a.id)
            {
                continue;
            }
            let role = if contains_any(&n, &["micro", "mic", "entrée", "input", "line in"]) {
                "in"
            } else {
                "out"
            };
            let mut d = Device::new(&a.id, "audio", n, "jack");
            d.status = if a.problem == 0 { "connected" } else { "error" }.into();
            d.add_info("role", role);
            d.port_type = Some("jack".into());
            devices.push(d);
        }

        // ------------------------------------------------------------ stations Thunderbolt 3 (contrôleur USB à part)
        let mut ext_controllers: Vec<String> = ext_root.values().cloned().collect();
        ext_controllers.sort();
        ext_controllers.dedup();
        for c in &ext_controllers {
            let mut d = Device::new(format!("DOCK:{c}"), "dock", "", "thunderbolt");
            d.name_key = Some("dockTb".into());
            d.port_type = Some("thunderbolt".into());
            d.self_powered = true;
            // Fabricant : celui du premier appareil intégré à la station (hub, carte réseau…)
            let inner = lanes
                .iter()
                .find(|l| l.connected && ext_root.get(&l.hub.to_uppercase()) == Some(c));
            d.vendor = inner
                .and_then(|l| vendor_name(&format!("{:04X}", l.vid)))
                .map(String::from);
            d.add_info(
                "controller",
                node(c).and_then(|n| n.name.clone()).unwrap_or_default(),
            );
            devices.push(d);
        }

        // ------------------------------------------------------------ réseau filaire (câble branché)
        for n in system::wired_adapters() {
            let is_usb = n.pnp.len() >= 3 && n.pnp[..3].eq_ignore_ascii_case("USB");
            let mut d = Device::new(
                format!("NET:{}", n.guid),
                "network",
                n.description.clone(),
                if is_usb { "ethernet-usb" } else { "ethernet" },
            );
            d.add_info("iface", n.alias.clone());
            d.add_info("mac", n.mac.clone());
            d.speed_mbps = Some(n.mbps);
            if is_usb {
                let att = attach(&n.pnp);
                set_usb_info(&mut d, &att, &mut ports);
            } else if let (Some(c), 1) = (
                node(&n.pnp)
                    .filter(|c| c.local_known && !c.in_local_machine)
                    .and(ext_controllers.first()),
                ext_controllers.len(),
            ) {
                d.dock = Some(format!("DOCK:{c}")); // carte réseau PCI Express d'une station Thunderbolt
            } else {
                d.port_type = Some("ethernet".into());
            }
            devices.push(d);
        }

        // ------------------------------------------------------------ ce qui est branché directement sur chaque prise
        // Hub d'un écran ou d'une station USB‑C, appareil « Billboard »… : pas listés comme appareils, mais ils
        // occupent la prise. L'application s'en sert pour relier un écran USB‑C à sa prise.
        let by_port: HashMap<String, &Node> = all
            .iter()
            .filter(|n| n.parent.is_some() && n.address >= 0)
            .map(|n| {
                (
                    format!(
                        "{}|{}",
                        n.parent.as_ref().unwrap().to_uppercase(),
                        n.address
                    ),
                    n,
                )
            })
            .collect();
        for (pi, g) in port_lanes.iter().enumerate() {
            let mut connected: Vec<&Lane> = g
                .iter()
                .map(|&i| &lanes[i])
                .filter(|l| l.connected)
                .collect();
            connected.sort_by_key(|l| !l.usb3); // voie USB 3 d'abord
            let Some(l) = connected.first() else { continue };
            let n = by_port.get(&format!("{}|{}", l.hub.to_uppercase(), l.port));
            let lname = n.and_then(|n| n.bus_desc.clone().or_else(|| n.name.clone()));
            // Le hub et ce qui y est branché directement (avec leurs fonctions), sans descendre dans un autre hub :
            // l'écran branché en USB derrière une station ne doit pas faire passer la station pour l'écran
            let kids = |m: &Node| {
                children
                    .get(&m.id.to_uppercase())
                    .map(|v| v.iter().map(|&k| &all[k]).collect::<Vec<&Node>>())
                    .unwrap_or_default()
            };
            let is_hub = |m: &Node| {
                m.bus_desc
                    .as_deref()
                    .or(m.name.as_deref())
                    .is_some_and(|x| contains_any(x, &["hub", "concentrateur"]))
            };
            let tree: Vec<&Node> = n
                .map(|&n| {
                    std::iter::once(n)
                        .chain(
                            kids(n)
                                .into_iter()
                                .filter(|c| !is_hub(c))
                                .flat_map(|c| std::iter::once(c).chain(kids(c))),
                        )
                        .collect()
                })
                .unwrap_or_default();
            let vid = format!("{:04X}", l.vid);
            ports[pi].link = Some(Link {
                vendor: vendor_name(&vid)
                    .map(String::from)
                    .or_else(|| n.and_then(|n| useful_maker(&n.manufacturer))),
                pid: format!("{:04X}", l.pid),
                hub: l.is_hub,
                // Billboard branché directement (écran USB‑C) ou derrière le hub d'une station d'accueil
                billboard: n.is_some_and(|&n| {
                    std::iter::once(n).chain(descendants(n)).any(|k| {
                        k.bus_desc
                            .as_deref()
                            .or(k.name.as_deref())
                            .is_some_and(|x| contains_any(x, &["billboard"]))
                    })
                }),
                vids: {
                    let mut v: Vec<String> = tree.iter().filter_map(|k| usb_vid(&k.id)).collect();
                    v.sort();
                    v.dedup();
                    v
                },
                parts: {
                    let mut v: Vec<String> = tree
                        .iter()
                        .flat_map(|k| [k.bus_desc.clone(), k.name.clone()])
                        .flatten()
                        .filter(|x| !x.trim().is_empty() && !is_generic(x))
                        .take(24)
                        .collect();
                    v.sort();
                    v.dedup();
                    v
                },
                name: lname,
                self_powered: l.self_powered,
                milliamps: (l.max_power_ma >= 0).then_some(l.max_power_ma),
                vid,
            });
        }

        // ------------------------------------------------------------ alimentation
        let sp = system::system_power();
        let on_ac = sp.ACLineStatus == 1;
        let has_battery = sp.BatteryFlag != 255 && sp.BatteryFlag & 128 == 0;
        let bat = if has_battery { system::battery() } else { None };
        let bat = bat.unwrap_or_default();
        let r1 = |v: f64| (v * 10.0).round() / 10.0;
        let charge_w = bat
            .rate
            .filter(|r| bat.charging && *r > 0)
            .map(|r| r1(r as f64 / 1000.0));
        let draw_w = bat
            .rate
            .filter(|r| !on_ac && *r < 0)
            .map(|r| r1(-r as f64 / 1000.0));
        if on_ac {
            let mut d = Device::new("POWER:AC", "power", "", "ac");
            d.add_info(
                "charge",
                match charge_w {
                    Some(w) => json!(w),
                    None if has_battery => json!("full"),
                    None => Value::Null,
                },
            );
            d.name_key = Some("charger".into());
            d.port_type = Some("power".into());
            d.watts = charge_w;
            devices.push(d);
        }
        let power = Power {
            on_ac,
            has_battery,
            battery_percent: (has_battery && sp.BatteryLifePercent <= 100)
                .then_some(sp.BatteryLifePercent as i64),
            charging: bat.charging,
            charge_w,
            draw_w,
            voltage: bat.voltage_mv.map(|v| (v as f64 / 10.0).round() / 100.0),
            capacity_wh: bat.full_mwh.map(|v| r1(v as f64 / 1000.0)),
            remaining_wh: bat.remaining_mwh.map(|v| r1(v as f64 / 1000.0)),
            remaining_minutes: (sp.BatteryLifeTime != u32::MAX && sp.BatteryLifeTime > 0)
                .then_some(sp.BatteryLifeTime as i64 / 60),
            usb_w: r1(devices
                .iter()
                .filter(|d| !d.powered_by_hub)
                .filter_map(|d| d.watts)
                .sum()),
            ..Default::default()
        };

        // ------------------------------------------------------------ ordinateur (ne change pas : mis en cache)
        let computer = self.computer.get_or_insert_with(system::computer).clone();

        Snapshot {
            generated_at: now_iso(),
            computer,
            devices,
            ports,
            power,
            advice: vec![],
            diagnostic: json!({
                "lanes": lanes.iter().map(|l| json!({
                    "hub": l.hub, "root": l.hub_is_root, "port": l.port, "user": l.user_connectable, "typeC": l.type_c,
                    "usb3": l.usb3, "companion": l.companion, "connected": l.connected, "speed": l.speed, "ssPlus": l.super_speed_plus,
                    "ssCap": l.ss_capable, "sspCap": l.ssp_capable, "vid": format!("{:04X}", l.vid), "pid": format!("{:04X}", l.pid),
                    "isHub": l.is_hub, "ma": l.max_power_ma, "self": l.self_powered,
                    "ext": ext_root.contains_key(&l.hub.to_uppercase()),
                })).collect::<Vec<_>>(),
                "displays": raw_displays,
            }),
        }
    }
}

/// État d'une sortie / entrée audio tel que Windows le tient : 1 = active (prise réellement branchée)
fn endpoint_active(instance: &str) -> bool {
    // « SWD\MMDEVAPI\{0.0.0.00000000}.{guid} » : 0.0.0 = sortie (Render), 0.0.1 = entrée (Capture)
    let up = instance.to_uppercase();
    let Some(i) = up.find("{0.0.") else {
        return false;
    };
    let flow = match up.as_bytes().get(i + 5) {
        Some(b'0') => "Render",
        Some(_) => "Capture",
        None => return false,
    };
    let Some(g) = up[i..].find("}.{").map(|j| &up[i + j + 2..]) else {
        return false;
    };
    let guid: String = g
        .chars()
        .take_while(|&c| c != '}')
        .chain(std::iter::once('}'))
        .collect();
    Key::open(
        HKEY_LOCAL_MACHINE,
        &format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\{flow}\{guid}"),
    )
    .and_then(|k| k.dword("DeviceState"))
    .is_some_and(|s| s & 0xF == 1)
}
