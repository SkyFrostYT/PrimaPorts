//! Petits outils autour des API Windows : chaînes UTF‑16, poignées, registre, liste des périphériques.
#![allow(clippy::missing_safety_doc)]
use std::ffi::c_void;
use windows_sys::core::GUID;
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::*;
use windows_sys::Win32::Devices::Properties::*;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Storage::FileSystem::*;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::IO::DeviceIoControl;

/// Chaîne terminée par un zéro pour les API « W »
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Chaîne UTF‑16 (arrêtée au premier zéro)
pub fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

/// Liste de chaînes UTF‑16 séparées par des zéros (REG_MULTI_SZ, listes d'interfaces)
pub fn multi_wide(buf: &[u16]) -> Vec<String> {
    buf.split(|&c| c == 0)
        .filter(|s| !s.is_empty())
        .map(String::from_utf16_lossy)
        .collect()
}

/// Poignée Windows refermée automatiquement
pub struct Handle(pub HANDLE);
impl Handle {
    /// Ouvre un périphérique sans droit de lecture ni d'écriture (suffisant pour les IOCTL d'information)
    pub fn open(path: &str, access: u32) -> Option<Handle> {
        let p = wide(path);
        let h = unsafe {
            CreateFileW(
                p.as_ptr(),
                access,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                std::ptr::null(),
                OPEN_EXISTING,
                0,
                std::ptr::null_mut(),
            )
        };
        if h == INVALID_HANDLE_VALUE || h.is_null() {
            None
        } else {
            Some(Handle(h))
        }
    }
    /// IOCTL avec tampons bruts ; renvoie le nombre d'octets reçus
    pub fn ioctl(&self, code: u32, input: Option<&[u8]>, output: &mut [u8]) -> Option<usize> {
        let mut ret = 0u32;
        let (ip, il) = match input {
            Some(i) => (i.as_ptr() as *const c_void, i.len() as u32),
            None => (std::ptr::null(), 0),
        };
        let ok = unsafe {
            DeviceIoControl(
                self.0,
                code,
                ip,
                il,
                output.as_mut_ptr() as *mut c_void,
                output.len() as u32,
                &mut ret,
                std::ptr::null_mut(),
            )
        };
        if ok != 0 {
            Some(ret as usize)
        } else {
            None
        }
    }
    /// IOCTL dont l'entrée et la sortie partagent le même tampon (cas des hubs USB)
    pub fn ioctl_inout(&self, code: u32, buf: &mut [u8]) -> Option<usize> {
        let mut ret = 0u32;
        let p = buf.as_mut_ptr() as *mut c_void;
        let ok = unsafe {
            DeviceIoControl(
                self.0,
                code,
                p,
                buf.len() as u32,
                p,
                buf.len() as u32,
                &mut ret,
                std::ptr::null_mut(),
            )
        };
        if ok != 0 {
            Some(ret as usize)
        } else {
            None
        }
    }
}
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

pub fn u16_at(b: &[u8], i: usize) -> u16 {
    b.get(i..i + 2)
        .map(|x| u16::from_le_bytes([x[0], x[1]]))
        .unwrap_or(0)
}
pub fn u32_at(b: &[u8], i: usize) -> u32 {
    b.get(i..i + 4)
        .map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]))
        .unwrap_or(0)
}
pub fn i32_at(b: &[u8], i: usize) -> i32 {
    u32_at(b, i) as i32
}
pub fn u64_at(b: &[u8], i: usize) -> u64 {
    b.get(i..i + 8)
        .map(|x| u64::from_le_bytes(x.try_into().unwrap()))
        .unwrap_or(0)
}

// ------------------------------------------------------------------ registre
pub struct Key(pub HKEY);
impl Key {
    /// `root` : une clé racine prédéfinie (HKEY_LOCAL_MACHINE…)
    #[allow(clippy::not_unsafe_ptr_arg_deref)]
    pub fn open(root: HKEY, path: &str) -> Option<Key> {
        let p = wide(path);
        let mut k: HKEY = std::ptr::null_mut();
        let r = unsafe { RegOpenKeyExW(root, p.as_ptr(), 0, KEY_READ, &mut k) };
        if r == ERROR_SUCCESS {
            Some(Key(k))
        } else {
            None
        }
    }
    fn raw(&self, name: &str) -> Option<(u32, Vec<u8>)> {
        let n = wide(name);
        let mut ty = 0u32;
        let mut len = 0u32;
        unsafe {
            if RegQueryValueExW(
                self.0,
                n.as_ptr(),
                std::ptr::null(),
                &mut ty,
                std::ptr::null_mut(),
                &mut len,
            ) != ERROR_SUCCESS
                || len > 1 << 20
            {
                return None;
            }
            let mut buf = vec![0u8; len as usize];
            if RegQueryValueExW(
                self.0,
                n.as_ptr(),
                std::ptr::null(),
                &mut ty,
                buf.as_mut_ptr(),
                &mut len,
            ) != ERROR_SUCCESS
            {
                return None;
            }
            buf.truncate(len as usize);
            Some((ty, buf))
        }
    }
    pub fn string(&self, name: &str) -> Option<String> {
        let (ty, b) = self.raw(name)?;
        if ty != REG_SZ && ty != REG_EXPAND_SZ {
            return None;
        }
        let w: Vec<u16> = b
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        Some(from_wide(&w)).filter(|s| !s.is_empty())
    }
    pub fn dword(&self, name: &str) -> Option<u32> {
        let (ty, b) = self.raw(name)?;
        (ty == REG_DWORD && b.len() >= 4).then(|| u32_at(&b, 0))
    }
    pub fn binary(&self, name: &str) -> Option<Vec<u8>> {
        self.raw(name).map(|(_, b)| b)
    }
}
impl Drop for Key {
    fn drop(&mut self) {
        unsafe { RegCloseKey(self.0) };
    }
}

// ------------------------------------------------------------------ liste des périphériques (SetupAPI)
/// Ensemble de périphériques SetupAPI, détruit automatiquement
pub struct DevInfo(pub HDEVINFO);
impl DevInfo {
    /// Tous les périphériques présents, ou ceux d'une interface (`DIGCF_DEVICEINTERFACE`)
    pub fn present(interface: Option<&GUID>) -> Option<DevInfo> {
        let (g, flags) = match interface {
            Some(g) => (g as *const GUID, DIGCF_PRESENT | DIGCF_DEVICEINTERFACE),
            None => (std::ptr::null(), DIGCF_PRESENT | DIGCF_ALLCLASSES),
        };
        let h = unsafe { SetupDiGetClassDevsW(g, std::ptr::null(), std::ptr::null_mut(), flags) };
        if h == INVALID_HANDLE_VALUE as isize || h == 0 {
            None
        } else {
            Some(DevInfo(h))
        }
    }
    pub fn device(&self, index: u32) -> Option<SP_DEVINFO_DATA> {
        let mut d: SP_DEVINFO_DATA = unsafe { std::mem::zeroed() };
        d.cbSize = std::mem::size_of::<SP_DEVINFO_DATA>() as u32;
        (unsafe { SetupDiEnumDeviceInfo(self.0, index, &mut d) } != 0).then_some(d)
    }
    pub fn instance_id(&self, d: &SP_DEVINFO_DATA) -> Option<String> {
        let mut buf = [0u16; 512];
        let mut req = 0u32;
        (unsafe {
            SetupDiGetDeviceInstanceIdW(self.0, d, buf.as_mut_ptr(), buf.len() as u32, &mut req)
        } != 0)
            .then(|| from_wide(&buf))
    }
    fn prop(&self, d: &SP_DEVINFO_DATA, key: &DEVPROPKEY, buf: &mut [u8]) -> Option<(u32, usize)> {
        let mut ty = 0u32;
        let mut req = 0u32;
        let ok = unsafe {
            SetupDiGetDevicePropertyW(
                self.0,
                d,
                key,
                &mut ty,
                buf.as_mut_ptr(),
                buf.len() as u32,
                &mut req,
                0,
            )
        };
        (ok != 0).then_some((ty, req as usize))
    }
    pub fn prop_string(
        &self,
        d: &SP_DEVINFO_DATA,
        key: &DEVPROPKEY,
        buf: &mut [u8],
    ) -> Option<String> {
        let (ty, len) = self.prop(d, key, buf)?;
        if ty != DEVPROP_TYPE_STRING || len < 2 {
            return None;
        }
        let w: Vec<u16> = buf[..len]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        Some(from_wide(&w))
    }
    pub fn prop_num(&self, d: &SP_DEVINFO_DATA, key: &DEVPROPKEY, buf: &mut [u8]) -> Option<i64> {
        let (ty, _) = self.prop(d, key, buf)?;
        match ty {
            DEVPROP_TYPE_UINT32 => Some(u32_at(buf, 0) as i64),
            DEVPROP_TYPE_BYTE => Some(buf[0] as i64),
            DEVPROP_TYPE_BOOLEAN => Some((buf[0] != 0) as i64),
            _ => None,
        }
    }
    /// Clé de registre du matériel (« Device Parameters ») ou du pilote d'un périphérique
    pub fn reg_key(&self, d: &SP_DEVINFO_DATA, driver: bool) -> Option<Key> {
        let k = unsafe {
            SetupDiOpenDevRegKey(
                self.0,
                d,
                DICS_FLAG_GLOBAL,
                0,
                if driver { DIREG_DRV } else { DIREG_DEV },
                KEY_READ,
            )
        };
        if k.is_null() || std::ptr::eq(k, INVALID_HANDLE_VALUE) {
            None
        } else {
            Some(Key(k))
        }
    }
    /// Chemins des interfaces d'un type (hubs USB, disques, batteries), avec l'identifiant du périphérique
    pub fn interfaces(guid: &GUID) -> Vec<(String, String)> {
        let mut out = vec![];
        let Some(set) = DevInfo::present(Some(guid)) else {
            return out;
        };
        for i in 0.. {
            let mut ifd: SP_DEVICE_INTERFACE_DATA = unsafe { std::mem::zeroed() };
            ifd.cbSize = std::mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as u32;
            if unsafe { SetupDiEnumDeviceInterfaces(set.0, std::ptr::null(), guid, i, &mut ifd) }
                == 0
            {
                break;
            }
            let mut req = 0u32;
            unsafe {
                SetupDiGetDeviceInterfaceDetailW(
                    set.0,
                    &ifd,
                    std::ptr::null_mut(),
                    0,
                    &mut req,
                    std::ptr::null_mut(),
                )
            };
            if !(8..=4096).contains(&req) {
                continue;
            }
            // SP_DEVICE_INTERFACE_DETAIL_DATA_W : cbSize (8 en 64 bits) puis le chemin
            let mut buf = vec![0u64; (req as usize).div_ceil(8)];
            let detail = buf.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W;
            unsafe {
                (*detail).cbSize = std::mem::size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32
            };
            let mut info: SP_DEVINFO_DATA = unsafe { std::mem::zeroed() };
            info.cbSize = std::mem::size_of::<SP_DEVINFO_DATA>() as u32;
            if unsafe {
                SetupDiGetDeviceInterfaceDetailW(
                    set.0,
                    &ifd,
                    detail,
                    req,
                    std::ptr::null_mut(),
                    &mut info,
                )
            } == 0
            {
                continue;
            }
            let path_ptr = unsafe { std::ptr::addr_of!((*detail).DevicePath) as *const u16 };
            let max = (req as usize - 4) / 2;
            let path = from_wide(unsafe { std::slice::from_raw_parts(path_ptr, max) });
            let id = set.instance_id(&info).unwrap_or_default();
            out.push((path, id));
        }
        out
    }
}
impl Drop for DevInfo {
    fn drop(&mut self) {
        unsafe { SetupDiDestroyDeviceInfoList(self.0) };
    }
}

/// Résultat d'une demande d'éjection : code CONFIGRET (0 = réussi), raison du refus et qui bloque
#[derive(Debug, Clone, serde::Serialize)]
pub struct EjectResult {
    pub ok: bool,
    pub code: u32,
    pub veto: i32,
    #[serde(rename = "vetoName")]
    pub veto_name: String,
}

/// Demande à Windows d'arrêter l'appareil pour qu'il puisse être débranché (« Retirer en toute sécurité »).
/// Comme un nom de veto est demandé, Windows n'affiche aucune fenêtre : en cas de refus, il dit pourquoi.
/// Code 13 (CR_NO_SUCH_DEVNODE) : appareil déjà parti.
pub fn eject(instance_id: &str) -> EjectResult {
    let id = wide(instance_id);
    let mut dev = 0u32;
    let code = unsafe { CM_Locate_DevNodeW(&mut dev, id.as_ptr(), CM_LOCATE_DEVNODE_NORMAL) };
    if code != CR_SUCCESS {
        return EjectResult {
            ok: false,
            code,
            veto: 0,
            veto_name: String::new(),
        };
    }
    let mut veto: PNP_VETO_TYPE = 0;
    let mut name = [0u16; 260];
    let code = unsafe {
        CM_Request_Device_EjectW(dev, &mut veto, name.as_mut_ptr(), name.len() as u32, 0)
    };
    EjectResult {
        ok: code == CR_SUCCESS,
        code,
        veto: veto as i32,
        veto_name: from_wide(&name),
    }
}
