//! Surveillance sans attente active : Windows prévient lui-même à chaque changement.
//! - branchement ou débranchement de n'importe quel appareil (interfaces de périphériques) ;
//! - passage secteur ↔ batterie ;
//! - câble réseau branché ou débranché ;
//! - prise jack (état des sorties audio, tenu dans le registre).
//!
//! Rien ne tourne entre deux événements : les rappels viennent du système, et le fil du registre dort sur un événement.
use crate::win::Key;
use std::ffi::c_void;
use std::sync::Arc;
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::*;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::NetworkManagement::IpHelper::{
    NotifyIpInterfaceChange, MIB_IPINTERFACE_ROW, MIB_NOTIFICATION_TYPE,
};
use windows_sys::Win32::Networking::WinSock::AF_UNSPEC;
use windows_sys::Win32::System::Power::{
    PowerSettingRegisterNotification, DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS,
};
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::SystemServices::GUID_ACDC_POWER_SOURCE;
use windows_sys::Win32::System::Threading::{CreateEventW, WaitForSingleObject, INFINITE};
use windows_sys::Win32::UI::WindowsAndMessaging::DEVICE_NOTIFY_CALLBACK;

/// Origine d'un changement
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Device,
    Power,
    Network,
    Audio,
}

type Callback = Arc<dyn Fn(Change) + Send + Sync>;

unsafe fn call(context: *const c_void, c: Change) {
    if let Some(cb) = (context as *const Callback).as_ref() {
        cb(c);
    }
}

unsafe extern "system" fn on_device(
    _: HCMNOTIFICATION,
    context: *const c_void,
    action: CM_NOTIFY_ACTION,
    _: *const CM_NOTIFY_EVENT_DATA,
    _: u32,
) -> u32 {
    if action == CM_NOTIFY_ACTION_DEVICEINTERFACEARRIVAL
        || action == CM_NOTIFY_ACTION_DEVICEINTERFACEREMOVAL
    {
        call(context, Change::Device);
    }
    ERROR_SUCCESS
}
unsafe extern "system" fn on_power(context: *const c_void, _: u32, _: *const c_void) -> u32 {
    call(context, Change::Power);
    ERROR_SUCCESS
}
unsafe extern "system" fn on_network(
    context: *const c_void,
    _: *const MIB_IPINTERFACE_ROW,
    _: MIB_NOTIFICATION_TYPE,
) {
    call(context, Change::Network);
}

/// Branche les notifications. Le rappel est appelé depuis des fils du système : il doit rendre la main vite
/// (le moteur se contente de programmer une collecte). Les abonnements durent autant que le programme.
pub fn start(callback: impl Fn(Change) + Send + Sync + 'static) {
    // Contexte partagé par tous les rappels, volontairement conservé jusqu'à la fin du programme
    let ctx: *const Callback = Box::into_raw(Box::new(Arc::new(callback) as Callback));
    unsafe {
        let mut filter: CM_NOTIFY_FILTER = std::mem::zeroed();
        filter.cbSize = std::mem::size_of::<CM_NOTIFY_FILTER>() as u32;
        filter.Flags = CM_NOTIFY_FILTER_FLAG_ALL_INTERFACE_CLASSES;
        filter.FilterType = CM_NOTIFY_FILTER_TYPE_DEVICEINTERFACE;
        let mut h: HCMNOTIFICATION = std::ptr::null_mut();
        CM_Register_Notification(&filter, ctx as *const c_void, Some(on_device), &mut h);

        let params = Box::into_raw(Box::new(DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS {
            Callback: Some(on_power),
            Context: ctx as *mut c_void,
        }));
        let mut reg: *mut c_void = std::ptr::null_mut();
        PowerSettingRegisterNotification(
            &GUID_ACDC_POWER_SOURCE,
            DEVICE_NOTIFY_CALLBACK,
            params as HANDLE,
            &mut reg,
        );

        let mut net: HANDLE = std::ptr::null_mut();
        NotifyIpInterfaceChange(
            AF_UNSPEC,
            Some(on_network),
            ctx as *const c_void,
            false,
            &mut net,
        );
    }

    // Prise jack : Windows met à jour l'état des sorties audio dans le registre
    let audio = unsafe { &*ctx }.clone();
    std::thread::Builder::new()
        .name("primaports-audio".into())
        .stack_size(64 * 1024)
        .spawn(move || {
            watch_registry(
                r"SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio",
                || audio(Change::Audio),
            )
        })
        .ok();
}

fn watch_registry(path: &str, on_change: impl Fn()) {
    let Some(key) = Key::open(HKEY_LOCAL_MACHINE, path) else {
        return;
    };
    let event = unsafe { CreateEventW(std::ptr::null(), 0, 0, std::ptr::null()) };
    if event.is_null() {
        return;
    }
    loop {
        let r = unsafe {
            RegNotifyChangeKeyValue(
                key.0,
                1,
                REG_NOTIFY_CHANGE_LAST_SET | REG_NOTIFY_CHANGE_NAME | REG_NOTIFY_THREAD_AGNOSTIC,
                event,
                1,
            )
        };
        if r != ERROR_SUCCESS {
            return;
        }
        unsafe { WaitForSingleObject(event, INFINITE) };
        on_change();
    }
}
