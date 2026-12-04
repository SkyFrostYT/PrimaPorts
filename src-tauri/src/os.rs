//! Réglages du système : lancement au démarrage de Windows, langue de l'utilisateur.
use std::path::PathBuf;

#[cfg(windows)]
mod imp {
    use primaports_core::win::{wide, Key};
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::Globalization::GetUserDefaultLocaleName;
    use windows_sys::Win32::System::Registry::*;

    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const VALUE: &str = "PrimaPorts";

    fn command() -> String {
        let exe = std::env::current_exe().unwrap_or_default();
        format!("\"{}\" --hidden", exe.display())
    }

    /// Démarrage avec Windows : la valeur « PrimaPorts » de la clé Run vise ce programme
    pub fn open_at_login() -> bool {
        Key::open(HKEY_CURRENT_USER, RUN)
            .and_then(|k| k.string(VALUE))
            .is_some_and(|v| v.eq_ignore_ascii_case(&command()))
    }

    pub fn set_open_at_login(on: bool) -> bool {
        unsafe {
            let mut key: HKEY = std::ptr::null_mut();
            let path = wide(RUN);
            if RegCreateKeyExW(
                HKEY_CURRENT_USER,
                path.as_ptr(),
                0,
                std::ptr::null(),
                0,
                KEY_SET_VALUE,
                std::ptr::null(),
                &mut key,
                std::ptr::null_mut(),
            ) != ERROR_SUCCESS
            {
                return open_at_login();
            }
            let name = wide(VALUE);
            if on {
                let data = wide(&command());
                RegSetValueExW(
                    key,
                    name.as_ptr(),
                    0,
                    REG_SZ,
                    data.as_ptr() as *const u8,
                    (data.len() * 2) as u32,
                );
            } else {
                RegDeleteValueW(key, name.as_ptr());
            }
            RegCloseKey(key);
        }
        open_at_login()
    }

    pub fn locale() -> String {
        let mut buf = [0u16; 85];
        let n = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
        if n > 0 {
            primaports_core::win::from_wide(&buf)
        } else {
            String::new()
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn open_at_login() -> bool {
        false
    }
    pub fn set_open_at_login(_: bool) -> bool {
        false
    }
    pub fn locale() -> String {
        std::env::var("LANG").unwrap_or_default()
    }
}

pub use imp::{locale, open_at_login, set_open_at_login};

/// Dossier des données : le même que PrimaPorts 1.x (`%APPDATA%\PrimaPorts`), journal et réglages repris
pub fn data_dir() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("PrimaPorts")
}
