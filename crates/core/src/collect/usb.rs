//! Topologie USB lue auprès des hubs (IOCTL, comme l'outil USBView de Microsoft).
//! Les décalages d'octets sont ceux de la version C# 1.x, vérifiés sur du vrai matériel.
use crate::win::{u16_at, u32_at, DevInfo, Handle};
use windows_sys::Win32::Devices::Usb::GUID_DEVINTERFACE_USB_HUB;

const IOCTL_NODE_INFORMATION: u32 = 0x220408;
const IOCTL_DESCRIPTOR: u32 = 0x220410;
const IOCTL_CONNECTION_EX: u32 = 0x220448;
const IOCTL_CONNECTOR_PROPERTIES: u32 = 0x220458;
const IOCTL_CONNECTION_EX_V2: u32 = 0x22045C;
const GENERIC_WRITE: u32 = 0x4000_0000;

/// Une voie d'un hub USB (une prise physique = une voie USB 2 + ses voies USB 3 « compagnes »)
#[derive(Clone, Debug, Default)]
pub struct Lane {
    pub hub: String,
    pub hub_is_root: bool,
    pub port: u32,
    pub connected: bool,
    /// 0 low, 1 full, 2 high, 3 super
    pub speed: u8,
    pub super_speed_plus: bool,
    /// L'appareil pourrait aller plus vite : 5 Gbit/s, ou 10 Gbit/s et plus
    pub ss_capable: bool,
    pub ssp_capable: bool,
    pub usb3: bool,
    pub user_connectable: bool,
    pub type_c: bool,
    pub companion: u32,
    pub vid: u16,
    pub pid: u16,
    pub is_hub: bool,
    pub max_power_ma: i64,
    pub self_powered: bool,
}

pub fn read() -> Vec<Lane> {
    let mut out = Vec::new();
    for (path, instance) in DevInfo::interfaces(&GUID_DEVINTERFACE_USB_HUB) {
        read_hub(&path, &instance, &mut out);
    }
    out
}

fn read_hub(path: &str, instance: &str, out: &mut Vec<Lane>) {
    let Some(h) = Handle::open(path, GENERIC_WRITE) else {
        return;
    };
    let mut node = [0u8; 256];
    if h.ioctl_inout(IOCTL_NODE_INFORMATION, &mut node).is_none() {
        return;
    }
    // USB_NODE_INFORMATION : NodeType (4) puis USB_HUB_DESCRIPTOR (bLength, bDescriptorType, bNumberOfPorts…)
    let ports = node[6] as u32;
    let is_root = instance.to_ascii_uppercase().contains("ROOT_HUB");
    for p in 1..=ports {
        let mut lane = Lane {
            hub: instance.to_string(),
            hub_is_root: is_root,
            port: p,
            max_power_ma: -1,
            ..Default::default()
        };

        let mut cp = [0u8; 512];
        cp[..4].copy_from_slice(&p.to_le_bytes());
        if h.ioctl_inout(IOCTL_CONNECTOR_PROPERTIES, &mut cp).is_some() {
            let props = u32_at(&cp, 8);
            lane.user_connectable = props & 1 != 0;
            lane.type_c = props & 8 != 0;
            lane.companion = u16_at(&cp, 14) as u32;
        }

        let mut v2 = [0u8; 16];
        v2[..4].copy_from_slice(&p.to_le_bytes());
        v2[4..8].copy_from_slice(&16u32.to_le_bytes());
        v2[8..12].copy_from_slice(&7u32.to_le_bytes()); // USB 1.1 / 2.0 / 3.0 demandés
        if h.ioctl_inout(IOCTL_CONNECTION_EX_V2, &mut v2).is_some() {
            let (protocols, flags) = (u32_at(&v2, 8), u32_at(&v2, 12));
            lane.usb3 = protocols & 4 != 0;
            lane.super_speed_plus = flags & 4 != 0;
            // USB_NODE_CONNECTION_INFORMATION_EX_V2_FLAGS : capable de SuperSpeed (2) ou SuperSpeedPlus (8)
            lane.ss_capable = flags & 2 != 0;
            lane.ssp_capable = flags & 8 != 0;
        }

        let mut ci = [0u8; 512];
        ci[..4].copy_from_slice(&p.to_le_bytes());
        if h.ioctl_inout(IOCTL_CONNECTION_EX, &mut ci).is_some() {
            lane.connected = u32_at(&ci, 31) == 1;
            if lane.connected {
                lane.vid = u16_at(&ci, 12);
                lane.pid = u16_at(&ci, 14);
                lane.speed = ci[23];
                lane.is_hub = ci[24] != 0;
                read_power(&h, &mut lane);
            }
        }
        out.push(lane);
    }
}

fn read_power(h: &Handle, lane: &mut Lane) {
    // USB_DESCRIPTOR_REQUEST : ConnectionIndex (4) + SetupPacket (8) + données
    let mut rq = [0u8; 12 + 9];
    rq[..4].copy_from_slice(&lane.port.to_le_bytes());
    rq[4] = 0x80;
    rq[5] = 6; // GET_DESCRIPTOR
    rq[6..8].copy_from_slice(&(2u16 << 8).to_le_bytes()); // descripteur de configuration n°0
    rq[10..12].copy_from_slice(&9u16.to_le_bytes());
    match h.ioctl_inout(IOCTL_DESCRIPTOR, &mut rq) {
        Some(n) if n >= 12 + 9 => {
            let (attributes, max_power) = (rq[12 + 7], rq[12 + 8] as i64);
            lane.self_powered = attributes & 0x40 != 0;
            lane.max_power_ma = max_power * if lane.speed >= 3 { 8 } else { 2 };
        }
        _ => {}
    }
}
