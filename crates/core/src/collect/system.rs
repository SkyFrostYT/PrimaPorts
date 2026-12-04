//! Écrans, batterie, réseau filaire, disques et volumes, ordinateur : lus directement auprès de Windows
//! (sans WMI, bien plus rapide et sans service à réveiller).
use crate::win::{from_wide, i32_at, multi_wide, u32_at, u64_at, wide, DevInfo, Handle, Key};
use std::collections::HashMap;
use windows_sys::Win32::Devices::Display::*;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2};
use windows_sys::Win32::NetworkManagement::WiFi::*;
use windows_sys::Win32::Storage::FileSystem::*;
use windows_sys::Win32::System::Ioctl::*;
use windows_sys::Win32::System::Power::*;
use windows_sys::Win32::System::Registry::HKEY_LOCAL_MACHINE;

// ------------------------------------------------------------------ écrans
pub struct Target {
    /// Identifiant du périphérique écran (DISPLAY\DELA1B2\5&…)
    pub instance: String,
    /// D3DKMDT_VIDEO_OUTPUT_TECHNOLOGY (10 DisplayPort, 5 HDMI, 0x80000000 interne…)
    pub tech: u32,
    pub friendly: String,
    /// Sortie vidéo du PC qui porte l'écran (carte graphique + connecteur) : toujours la même prise physique,
    /// quel que soit l'écran branché. Empreinte courte, sans rien d'identifiant.
    pub output: String,
}

/// Empreinte FNV-1a 64 bits (12 caractères hexadécimaux)
pub fn fingerprint(text: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.to_lowercase().bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{:012x}", h & 0xFFFF_FFFF_FFFF)
}

/// Écrans branchés (actifs ou non dans le bureau) et leur type de liaison
pub fn display_targets() -> Vec<Target> {
    let mut out: Vec<Target> = Vec::new();
    unsafe {
        let (mut np, mut nm) = (0u32, 0u32);
        if GetDisplayConfigBufferSizes(QDC_ALL_PATHS, &mut np, &mut nm) != ERROR_SUCCESS {
            return out;
        }
        let mut paths: Vec<DISPLAYCONFIG_PATH_INFO> = vec![std::mem::zeroed(); np as usize];
        let mut modes: Vec<DISPLAYCONFIG_MODE_INFO> = vec![std::mem::zeroed(); nm as usize];
        if QueryDisplayConfig(QDC_ALL_PATHS, &mut np, paths.as_mut_ptr(), &mut nm, modes.as_mut_ptr(), std::ptr::null_mut()) != ERROR_SUCCESS {
            return out;
        }
        paths.truncate(np as usize);
        for p in &paths {
            if p.targetInfo.targetAvailable == 0 {
                continue; // rien de branché sur cette sortie
            }
            let mut name: DISPLAYCONFIG_TARGET_DEVICE_NAME = std::mem::zeroed();
            name.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME;
            name.header.size = std::mem::size_of::<DISPLAYCONFIG_TARGET_DEVICE_NAME>() as u32;
            name.header.adapterId = p.targetInfo.adapterId;
            name.header.id = p.targetInfo.id;
            if DisplayConfigGetDeviceInfo(&mut name.header) != 0 {
                continue;
            }
            let path = from_wide(&name.monitorDevicePath);
            let Some(instance) = instance_from_path(&path) else { continue };
            if out.iter().any(|t| t.instance.eq_ignore_ascii_case(&instance)) {
                continue; // même écran vu par plusieurs chemins
            }
            let mut adapter: DISPLAYCONFIG_ADAPTER_NAME = std::mem::zeroed();
            adapter.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_ADAPTER_NAME;
            adapter.header.size = std::mem::size_of::<DISPLAYCONFIG_ADAPTER_NAME>() as u32;
            adapter.header.adapterId = p.targetInfo.adapterId;
            let adapter_path = if DisplayConfigGetDeviceInfo(&mut adapter.header) == 0 { from_wide(&adapter.adapterDevicePath) } else { String::new() };
            let output = if adapter_path.is_empty() { String::new() } else { fingerprint(&format!("{adapter_path}|{}|{}", name.outputTechnology, name.connectorInstance)) };
            out.push(Target { instance, tech: name.outputTechnology as u32, friendly: from_wide(&name.monitorFriendlyDeviceName), output });
        }
    }
    out
}

pub use crate::edid::{instance_from_path, parse_edid, Edid};

pub fn read_edid(instance: &str) -> Option<Edid> {
    let key = Key::open(HKEY_LOCAL_MACHINE, &format!("SYSTEM\\CurrentControlSet\\Enum\\{instance}\\Device Parameters"))?;
    parse_edid(&key.binary("EDID")?)
}

// ------------------------------------------------------------------ alimentation
#[derive(Default)]
pub struct Battery {
    pub charging: bool,
    /// mW : positif en charge, négatif en décharge
    pub rate: Option<i32>,
    pub voltage_mv: Option<u32>,
    pub remaining_mwh: Option<u32>,
    pub full_mwh: Option<u32>,
}

pub fn system_power() -> SYSTEM_POWER_STATUS {
    let mut s: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
    unsafe { GetSystemPowerStatus(&mut s) };
    s
}

/// Relevé instantané de l'alimentation : sert à mesurer la consommation d'un écran (une lecture par seconde,
/// seulement pendant la mesure demandée par l'utilisateur)
#[derive(serde::Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PowerNow {
    #[serde(rename = "onAC")]
    pub on_ac: bool,
    pub has_battery: bool,
    /// Consommation du PC sur batterie (W)
    pub draw_w: Option<f64>,
}

pub fn power_now() -> PowerNow {
    let sp = system_power();
    let on_ac = sp.ACLineStatus == 1;
    let has_battery = sp.BatteryFlag != 255 && sp.BatteryFlag & 128 == 0;
    let draw_w = if has_battery && !on_ac { battery().and_then(|b| b.rate).filter(|r| *r < 0).map(|r| (-r as f64 / 100.0).round() / 10.0) } else { None };
    PowerNow { on_ac, has_battery, draw_w }
}

const IOCTL_BATTERY_QUERY_TAG_: u32 = 0x294040;
const IOCTL_BATTERY_QUERY_INFORMATION_: u32 = 0x294044;
const IOCTL_BATTERY_QUERY_STATUS_: u32 = 0x29404C;
const UNKNOWN: u32 = 0xFFFF_FFFF;

/// Première batterie du PC (comme l'ancienne version) : état, débit, tension, capacités
pub fn battery() -> Option<Battery> {
    let (path, _) = DevInfo::interfaces(&GUID_DEVICE_BATTERY).into_iter().next()?;
    let h = Handle::open(&path, 0x8000_0000 | 0x4000_0000)?;
    let mut tag = [0u8; 4];
    h.ioctl(IOCTL_BATTERY_QUERY_TAG_, Some(&0u32.to_le_bytes()), &mut tag)?;
    let tag = u32::from_le_bytes(tag);
    if tag == 0 {
        return None;
    }
    let mut b = Battery::default();
    // BATTERY_QUERY_INFORMATION { BatteryTag, InformationLevel = BatteryInformation (0), AtRate }
    let mut q = [0u8; 12];
    q[..4].copy_from_slice(&tag.to_le_bytes());
    let mut info = [0u8; 64];
    if h.ioctl(IOCTL_BATTERY_QUERY_INFORMATION_, Some(&q), &mut info).is_some() {
        let relative = u32_at(&info, 0) & 0x4000_0000 != 0; // capacités en %, pas en mWh
        let full = u32_at(&info, 16);
        if !relative && full != 0 && full != UNKNOWN {
            b.full_mwh = Some(full);
        }
    }
    // BATTERY_WAIT_STATUS { BatteryTag, Timeout, PowerState, LowCapacity, HighCapacity } → BATTERY_STATUS
    let mut w = [0u8; 20];
    w[..4].copy_from_slice(&tag.to_le_bytes());
    let mut st = [0u8; 16];
    h.ioctl(IOCTL_BATTERY_QUERY_STATUS_, Some(&w), &mut st)?;
    let (state, capacity, voltage, rate) = (u32_at(&st, 0), u32_at(&st, 4), u32_at(&st, 8), i32_at(&st, 12));
    b.charging = state & 4 != 0; // BATTERY_CHARGING
    if capacity != UNKNOWN && b.full_mwh.is_some() {
        b.remaining_mwh = Some(capacity);
    }
    if voltage != UNKNOWN && voltage != 0 {
        b.voltage_mv = Some(voltage);
    }
    if rate != i32::MIN && b.full_mwh.is_some() {
        b.rate = Some(rate);
    }
    Some(b)
}

// ------------------------------------------------------------------ réseau (toutes les connexions)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NetKind {
    Wired,
    Wifi,
    Cellular,
    Bluetooth,
}

pub struct Adapter {
    pub guid: String,
    pub alias: String,
    pub description: String,
    pub mac: String,
    pub mbps: f64,
    pub pnp: String,
    pub kind: NetKind,
    pub wifi: Option<Wifi>,
}

/// Connexion Wi‑Fi en cours (API Wi‑Fi de Windows)
#[derive(Clone, Default, Debug)]
pub struct Wifi {
    pub ssid: String,
    /// Qualité du signal, 0 à 100
    pub signal: u32,
    /// Norme : 4 (802.11n), 5 (ac), 6 (ax), 7 (be) ; 0 si plus ancienne
    pub generation: u32,
    pub channel: u32,
    /// Fréquence centrale du canal, en MHz
    pub mhz: u32,
    pub rx_mbps: f64,
    pub tx_mbps: f64,
}

fn guid_string(g: &windows_sys::core::GUID) -> String {
    format!(
        "{{{:08X}-{:04X}-{:04X}-{:02X}{:02X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}}}",
        g.data1, g.data2, g.data3, g.data4[0], g.data4[1], g.data4[2], g.data4[3], g.data4[4], g.data4[5], g.data4[6], g.data4[7]
    )
}

/// Nature d'une interface réseau matérielle connectée, ou None si elle ne compte pas (virtuelle, filtre, débranchée).
/// NdisPhysicalMedium : 1 et 9 Wi‑Fi, 8 réseau mobile, 10 Bluetooth ; IfType 71 Wi‑Fi, 243 et 244 réseau mobile.
fn net_kind(r: &windows_sys::Win32::NetworkManagement::IpHelper::MIB_IF_ROW2) -> Option<NetKind> {
    let flags = r.InterfaceAndOperStatusFlags._bitfield;
    let (hardware, filter, connector) = (flags & 1 != 0, flags & 2 != 0, flags & 4 != 0);
    // MediaConnectStateConnected = 1
    if !hardware || filter || r.MediaConnectState != 1 {
        return None;
    }
    let kind = match (r.PhysicalMediumType, r.Type) {
        (1 | 9, _) | (_, 71) => NetKind::Wifi,
        (8, _) | (_, 243 | 244) => NetKind::Cellular,
        (10, _) => NetKind::Bluetooth,
        _ => NetKind::Wired,
    };
    // Une carte filaire sans prise physique est virtuelle (VPN, machine virtuelle…)
    (connector || kind != NetKind::Wired).then_some(kind)
}

/// Toutes les connexions réseau actives du PC : câble Ethernet (carte du PC, adaptateur USB, partage de connexion
/// d'un téléphone en USB), Wi‑Fi, réseau mobile (4G/5G), partage de connexion Bluetooth
pub fn network_adapters() -> Vec<Adapter> {
    let mut out = Vec::new();
    let wlan = Wlan::open();
    unsafe {
        let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        if GetIfTable2(&mut table) != ERROR_SUCCESS || table.is_null() {
            return out;
        }
        let n = (*table).NumEntries as usize;
        let rows = std::slice::from_raw_parts((*table).Table.as_ptr(), n);
        for r in rows {
            let Some(kind) = net_kind(r) else { continue };
            let guid = guid_string(&r.InterfaceGuid);
            if out.iter().any(|a: &Adapter| a.guid == guid) {
                continue;
            }
            let mac = r.PermanentPhysicalAddress[..(r.PhysicalAddressLength as usize).min(32)].iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(":");
            let pnp = Key::open(HKEY_LOCAL_MACHINE, &format!("SYSTEM\\CurrentControlSet\\Control\\Network\\{{4D36E972-E325-11CE-BFC1-08002BE10318}}\\{guid}\\Connection"))
                .and_then(|k| k.string("PnPInstanceId"))
                .unwrap_or_default();
            let wifi = if kind == NetKind::Wifi { wlan.as_ref().and_then(|w| w.connection(&r.InterfaceGuid, true)) } else { None };
            out.push(Adapter {
                guid,
                alias: from_wide(&r.Alias),
                description: from_wide(&r.Description),
                mac,
                mbps: (r.ReceiveLinkSpeed as f64 / 1e6).round(),
                pnp,
                kind,
                wifi,
            });
        }
        FreeMibTable(table as *const _);
    }
    out
}

/// Relevé instantané d'une connexion : octets reçus et envoyés depuis son activation, vitesse de liaison,
/// signal Wi‑Fi. L'interface en déduit le débit d'une seconde à l'autre.
#[derive(serde::Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct NetSample {
    pub id: String,
    pub rx: u64,
    pub tx: u64,
    pub link_mbps: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signal: Option<u32>,
}

/// Compteurs de toutes les connexions actives (une lecture de table, plus le signal Wi‑Fi : quelques millisecondes)
pub fn net_samples() -> Vec<NetSample> {
    let mut out: Vec<NetSample> = Vec::new();
    let mut wlan: Option<Option<Wlan>> = None;
    unsafe {
        let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        if GetIfTable2(&mut table) != ERROR_SUCCESS || table.is_null() {
            return out;
        }
        let n = (*table).NumEntries as usize;
        let rows = std::slice::from_raw_parts((*table).Table.as_ptr(), n);
        for r in rows {
            let Some(kind) = net_kind(r) else { continue };
            let id = format!("NET:{}", guid_string(&r.InterfaceGuid));
            if out.iter().any(|x| x.id == id) {
                continue;
            }
            let signal = if kind == NetKind::Wifi { wlan.get_or_insert_with(Wlan::open).as_ref().and_then(|w| w.connection(&r.InterfaceGuid, false)).map(|c| c.signal) } else { None };
            out.push(NetSample { id, rx: r.InOctets, tx: r.OutOctets, link_mbps: (r.ReceiveLinkSpeed as f64 / 1e6).round(), signal });
        }
        FreeMibTable(table as *const _);
    }
    out
}

/// Session de l'API Wi‑Fi de Windows (service « Configuration automatique WLAN »)
struct Wlan(HANDLE);

impl Wlan {
    fn open() -> Option<Wlan> {
        let (mut version, mut h) = (0u32, std::ptr::null_mut());
        (unsafe { WlanOpenHandle(2, std::ptr::null(), &mut version, &mut h) } == ERROR_SUCCESS).then_some(Wlan(h))
    }

    /// Connexion en cours sur l'interface ; `details` ajoute canal et fréquence (liste des points d'accès, plus lente)
    fn connection(&self, guid: &windows_sys::core::GUID, details: bool) -> Option<Wifi> {
        unsafe {
            let (mut size, mut data, mut kind) = (0u32, std::ptr::null_mut(), 0);
            if WlanQueryInterface(self.0, guid, wlan_intf_opcode_current_connection, std::ptr::null(), &mut size, &mut data, &mut kind) != ERROR_SUCCESS || data.is_null() {
                return None;
            }
            let c = &*(data as *const WLAN_CONNECTION_ATTRIBUTES);
            let a = &c.wlanAssociationAttributes;
            let ssid = String::from_utf8_lossy(&a.dot11Ssid.ucSSID[..(a.dot11Ssid.uSSIDLength as usize).min(32)]).into_owned();
            let mut w = Wifi {
                ssid: ssid.clone(),
                signal: a.wlanSignalQuality.min(100),
                // dot11_phy_type_ht = 7, vht = 8, he = 10, eht = 11
                generation: match a.dot11PhyType {
                    7 => 4,
                    8 => 5,
                    10 => 6,
                    11 => 7,
                    _ => 0,
                },
                rx_mbps: (a.ulRxRate as f64 / 1000.0).round(),
                tx_mbps: (a.ulTxRate as f64 / 1000.0).round(),
                ..Default::default()
            };
            let bssid = a.dot11Bssid;
            let ssid_raw = a.dot11Ssid;
            WlanFreeMemory(data);
            if details {
                let (mut size, mut data, mut kind) = (0u32, std::ptr::null_mut(), 0);
                if WlanQueryInterface(self.0, guid, wlan_intf_opcode_channel_number, std::ptr::null(), &mut size, &mut data, &mut kind) == ERROR_SUCCESS && !data.is_null() {
                    if size >= 4 {
                        w.channel = *(data as *const u32);
                    }
                    WlanFreeMemory(data);
                }
                // Fréquence du point d'accès auquel le PC est associé : seule façon de distinguer 5 et 6 GHz
                let mut list: *mut WLAN_BSS_LIST = std::ptr::null_mut();
                if WlanGetNetworkBssList(self.0, guid, &ssid_raw, dot11_BSS_type_any, 0, std::ptr::null(), &mut list) == ERROR_SUCCESS && !list.is_null() {
                    let n = (*list).dwNumberOfItems as usize;
                    let entries = std::slice::from_raw_parts((*list).wlanBssEntries.as_ptr(), n);
                    if let Some(e) = entries.iter().find(|e| e.dot11Bssid == bssid) {
                        w.mhz = e.ulChCenterFrequency / 1000;
                    }
                    WlanFreeMemory(list as *const _);
                }
            }
            Some(w)
        }
    }
}

impl Drop for Wlan {
    fn drop(&mut self) {
        unsafe { WlanCloseHandle(self.0, std::ptr::null()) };
    }
}

// ------------------------------------------------------------------ disques et volumes
pub struct Disk {
    pub instance: String,
    pub number: u32,
    pub size: f64,
    pub removable: bool,
    pub usb_bus: bool,
    pub serial: String,
}

pub struct Volume {
    pub letter: String,
    pub label: String,
    pub fs: String,
    pub size: f64,
    pub free: f64,
}

/// Disques présents (numéro, taille, type de support, n° de série)
pub fn disks() -> Vec<Disk> {
    let mut out = Vec::new();
    for (path, instance) in DevInfo::interfaces(&GUID_DEVINTERFACE_DISK) {
        let Some(h) = Handle::open(&path, 0) else { continue };
        let mut num = [0u8; 12];
        if h.ioctl(IOCTL_STORAGE_GET_DEVICE_NUMBER, None, &mut num).is_none() {
            continue;
        }
        let mut geo = [0u8; 256];
        let size = h.ioctl(IOCTL_DISK_GET_DRIVE_GEOMETRY_EX, None, &mut geo).map(|_| u64_at(&geo, 24) as f64).unwrap_or(0.0);
        // STORAGE_PROPERTY_QUERY { StorageDeviceProperty, PropertyStandardQuery }
        let q = [0u8; 12];
        let mut desc = [0u8; 1024];
        let (mut removable, mut usb_bus, mut serial) = (false, false, String::new());
        if h.ioctl(IOCTL_STORAGE_QUERY_PROPERTY, Some(&q), &mut desc).is_some() {
            removable = desc[10] != 0;
            usb_bus = u32_at(&desc, 28) == 7; // BusTypeUsb
            let off = u32_at(&desc, 24) as usize;
            if off > 0 && off < desc.len() {
                serial = desc[off..].iter().take_while(|&&c| c != 0).map(|&c| c as char).collect::<String>().trim().to_string();
            }
        }
        out.push(Disk { instance, number: u32_at(&num, 4), size, removable, usb_bus, serial });
    }
    out
}

/// Volumes avec une lettre, regroupés par numéro de disque. `wanted` : disques qui nous intéressent
/// (les autres volumes ne sont pas interrogés : un lecteur de CD vide peut être lent).
pub fn volumes(wanted: &[u32]) -> HashMap<u32, Vec<Volume>> {
    let mut map: HashMap<u32, Vec<Volume>> = HashMap::new();
    if wanted.is_empty() {
        return map;
    }
    unsafe {
        let mut name = [0u16; 260];
        let find = FindFirstVolumeW(name.as_mut_ptr(), name.len() as u32);
        if find == INVALID_HANDLE_VALUE {
            return map;
        }
        loop {
            let vol = from_wide(&name); // « \\?\Volume{guid}\ »
            if let Some(disk) = volume_disk(&vol).filter(|d| wanted.contains(d)) {
                if let Some(v) = volume_info(&vol) {
                    map.entry(disk).or_default().push(v);
                }
            }
            if FindNextVolumeW(find, name.as_mut_ptr(), name.len() as u32) == 0 {
                break;
            }
        }
        FindVolumeClose(find);
    }
    map
}

fn volume_disk(vol: &str) -> Option<u32> {
    let h = Handle::open(vol.trim_end_matches('\\'), 0)?;
    let mut ext = [0u8; 256];
    h.ioctl(IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS, None, &mut ext)?;
    // VOLUME_DISK_EXTENTS { NumberOfDiskExtents, (alignement), DISK_EXTENT { DiskNumber, … } }
    (u32_at(&ext, 0) >= 1).then(|| u32_at(&ext, 8))
}

fn volume_info(vol: &str) -> Option<Volume> {
    unsafe {
        let v = wide(vol);
        let mut paths = [0u16; 512];
        let mut len = 0u32;
        if GetVolumePathNamesForVolumeNameW(v.as_ptr(), paths.as_mut_ptr(), paths.len() as u32, &mut len) == 0 {
            return None;
        }
        let root = multi_wide(&paths).into_iter().find(|p| p.len() == 3 && p.ends_with(":\\"))?;
        let r = wide(&root);
        let mut label = [0u16; 261];
        let mut fs = [0u16; 64];
        GetVolumeInformationW(r.as_ptr(), label.as_mut_ptr(), label.len() as u32, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), fs.as_mut_ptr(), fs.len() as u32);
        let (mut avail, mut total, mut free) = (0u64, 0u64, 0u64);
        GetDiskFreeSpaceExW(r.as_ptr(), &mut avail, &mut total, &mut free);
        Some(Volume { letter: root[..2].to_string(), label: from_wide(&label), fs: from_wide(&fs), size: total as f64, free: free as f64 })
    }
}

// ------------------------------------------------------------------ ordinateur
pub fn computer() -> crate::model::Computer {
    let bios = Key::open(HKEY_LOCAL_MACHINE, r"HARDWARE\DESCRIPTION\System\BIOS");
    let nt = Key::open(HKEY_LOCAL_MACHINE, r"SOFTWARE\Microsoft\Windows NT\CurrentVersion");
    let mut os = nt.as_ref().and_then(|k| k.string("ProductName")).unwrap_or_else(|| "Windows".into());
    // Windows 11 se déclare encore « Windows 10 » dans ProductName : le numéro de build fait foi
    let build: u32 = nt.as_ref().and_then(|k| k.string("CurrentBuildNumber")).and_then(|b| b.parse().ok()).unwrap_or(0);
    if build >= 22000 {
        os = os.replace("Windows 10", "Windows 11");
    }
    crate::model::Computer {
        name: std::env::var("COMPUTERNAME").unwrap_or_default(),
        maker: bios.as_ref().and_then(|k| k.string("SystemManufacturer")).unwrap_or_default(),
        model: bios.as_ref().and_then(|k| k.string("SystemProductName")).unwrap_or_default(),
        os: format!("Microsoft {os}"),
    }
}
