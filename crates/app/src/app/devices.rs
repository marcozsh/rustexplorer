//! Dynamic USB drives / portable device (phone) detection.
//!
//! Explorer shows newly connected drives and MTP devices automatically. We poll
//! in a background thread (COM STA) and expose a snapshot + version counter; the
//! GPUI side syncs the sidebar entries when the version changes.
//!
//! - Drives (letters) are filesystem roots, so the sidebar gets normal drive tiles.
//! - Portable devices (phones/MTP, no drive letter) are enumerated from the
//!   shell "This PC" folder and shown as sidebar shortcuts that open in Explorer
//!   (MTP is a shell namespace, not a normal filesystem path).

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PortableDevice {
    pub(crate) name: String,
    pub(crate) target: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct DeviceSnapshot {
    pub(crate) drives: Vec<char>,
    pub(crate) portable: Vec<PortableDevice>,
}

#[derive(Clone)]
pub(crate) struct DeviceWatcher {
    pub(crate) snapshot: Arc<Mutex<DeviceSnapshot>>,
    pub(crate) version: Arc<AtomicU64>,
}

/// Shared device watcher thread (one per process, reused by every window).
pub(crate) fn device_watcher() -> DeviceWatcher {
    static WATCHER: OnceLock<DeviceWatcher> = OnceLock::new();
    WATCHER
        .get_or_init(|| {
            let snapshot = Arc::new(Mutex::new(DeviceSnapshot::default()));
            let version = Arc::new(AtomicU64::new(0));
            let thread_snapshot = Arc::clone(&snapshot);
            let thread_version = Arc::clone(&version);
            let _ = std::thread::Builder::new()
                .name("rustexplorer-devices".to_string())
                .spawn(move || device_watch_loop(thread_snapshot, thread_version));
            DeviceWatcher { snapshot, version }
        })
        .clone()
}

fn device_watch_loop(snapshot: Arc<Mutex<DeviceSnapshot>>, version: Arc<AtomicU64>) {
    #[cfg(target_os = "windows")]
    unsafe {
        use windows::Win32::System::Com::{
            CoInitializeEx, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
        };
        // This thread lives for the whole process; no CoUninitialize needed.
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
    }

    loop {
        let previous = snapshot
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default();
        let mut next = DeviceSnapshot {
            drives: logical_drive_letters(),
            portable: previous.portable.clone(),
        };
        #[cfg(target_os = "windows")]
        match try_enumerate_portable_devices() {
            Ok(devices) => next.portable = devices,
            Err(error) => {
                // Keep the previous list on a transient shell failure.
                tracing::debug!("Portable device enumeration failed: {}", error);
            }
        }
        if let Ok(mut guard) = snapshot.lock() {
            if *guard != next {
                *guard = next;
                version.fetch_add(1, Ordering::Relaxed);
            }
        }
        std::thread::sleep(Duration::from_millis(1200));
    }
}

/// Existing drive letters (e.g. `C:\`, `D:\`, newly mounted USB drives).
pub(crate) fn logical_drive_letters() -> Vec<char> {
    let mut drives = Vec::new();
    for letter in b'A'..=b'Z' {
        let root = format!("{}:\\", letter as char);
        if Path::new(&root).is_dir() {
            drives.push(letter as char);
        }
    }
    drives
}

#[cfg(target_os = "windows")]
fn pwstr_to_string(pointer: windows::core::PWSTR) -> String {
    if pointer.is_null() {
        return String::new();
    }
    let mut length = 0usize;
    unsafe {
        while *pointer.0.add(length) != 0 {
            length += 1;
        }
        String::from_utf16_lossy(std::slice::from_raw_parts(pointer.0, length))
    }
}

/// Enumerate non-filesystem shell items under "This PC" (phones, MTP devices).
#[cfg(target_os = "windows")]
fn try_enumerate_portable_devices() -> Result<Vec<PortableDevice>, String> {
    use std::ffi::c_void;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::System::SystemServices::{SFGAO_FILESYSTEM, SFGAO_FLAGS, SFGAO_FOLDER};
    use windows::Win32::UI::Shell::{
        IEnumIDList, IShellFolder, SHCreateShellItem, SHGetDesktopFolder,
        SHGetSpecialFolderLocation, CSIDL_DRIVES, SHCONTF_FOLDERS, SHCONTF_NONFOLDERS,
        SIGDN_DESKTOPABSOLUTEPARSING, SIGDN_NORMALDISPLAY,
    };

    struct PidlGuard(*mut windows::Win32::UI::Shell::Common::ITEMIDLIST);
    impl Drop for PidlGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    CoTaskMemFree(Some(self.0 as *const c_void));
                }
            }
        }
    }

    unsafe {
        let root_pidl = SHGetSpecialFolderLocation(None, CSIDL_DRIVES as i32)
            .map_err(|error| format!("SHGetSpecialFolderLocation: {}", error))?;
        let root = PidlGuard(root_pidl);
        let desktop =
            SHGetDesktopFolder().map_err(|error| format!("SHGetDesktopFolder: {}", error))?;
        let folder: IShellFolder = desktop
            .BindToObject(root.0, None)
            .map_err(|error| format!("BindToObject(This PC): {}", error))?;

        let mut enum_opt: Option<IEnumIDList> = None;
        let hr = folder.EnumObjects(
            HWND(std::ptr::null_mut()),
            (SHCONTF_FOLDERS.0 | SHCONTF_NONFOLDERS.0) as u32,
            &mut enum_opt,
        );
        if hr.0 < 0 {
            return Err(format!("EnumObjects(This PC): {:?}", hr));
        }
        let enumerator =
            enum_opt.ok_or_else(|| "EnumObjects returned no enumerator".to_string())?;

        let mask = SFGAO_FLAGS(SFGAO_FILESYSTEM.0 | SFGAO_FOLDER.0);
        let mut devices = Vec::new();
        loop {
            let mut children: [*mut windows::Win32::UI::Shell::Common::ITEMIDLIST; 1] =
                [std::ptr::null_mut()];
            let mut fetched = 0u32;
            let hr = enumerator.Next(&mut children, Some(&mut fetched));
            let child = children[0];
            if hr.0 < 0 || fetched == 0 || child.is_null() {
                break;
            }

            if let Ok(item) = SHCreateShellItem(Some(root.0 as *const _), Some(&folder), child) {
                if let Ok(attributes) = item.GetAttributes(mask) {
                    let is_filesystem = attributes.0 & SFGAO_FILESYSTEM.0 != 0;
                    let is_folder = attributes.0 & SFGAO_FOLDER.0 != 0;
                    // Portable devices are browsable shell folders without a filesystem path.
                    if !is_filesystem && is_folder {
                        if let (Ok(display), Ok(parsing)) = (
                            item.GetDisplayName(SIGDN_NORMALDISPLAY),
                            item.GetDisplayName(SIGDN_DESKTOPABSOLUTEPARSING),
                        ) {
                            let name = pwstr_to_string(display);
                            let target = pwstr_to_string(parsing);
                            let _ = CoTaskMemFree(Some(display.0 as *const c_void));
                            let _ = CoTaskMemFree(Some(parsing.0 as *const c_void));
                            if !name.is_empty()
                                && !target.is_empty()
                                && !devices
                                    .iter()
                                    .any(|device: &PortableDevice| device.target == target)
                            {
                                devices.push(PortableDevice { name, target });
                            }
                        }
                    }
                }
            }
            CoTaskMemFree(Some(child as *const c_void));
        }

        devices.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        Ok(devices)
    }
}

#[cfg(not(target_os = "windows"))]
fn try_enumerate_portable_devices() -> Result<Vec<PortableDevice>, String> {
    Ok(Vec::new())
}

/// Open a shell parsing name (portable device) with the given verb, e.g. `open`
/// or `properties`. Runs on the calling thread; call it from a background task.
#[cfg(target_os = "windows")]
pub(crate) fn open_shell_item(target: &str, verb: &str) -> Result<(), String> {
    use std::ffi::c_void;
    use windows::core::PCWSTR;
    use windows::Win32::System::Com::{
        CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_APARTMENTTHREADED,
        COINIT_DISABLE_OLE1DDE,
    };
    use windows::Win32::UI::Shell::{
        SHParseDisplayName, ShellExecuteExW, SEE_MASK_IDLIST, SHELLEXECUTEINFOW,
    };

    let com_status =
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) };
    let mut pidl: *mut windows::Win32::UI::Shell::Common::ITEMIDLIST = std::ptr::null_mut();
    let result = (|| -> Result<(), String> {
        let parse_wide: Vec<u16> = target.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe { SHParseDisplayName(PCWSTR(parse_wide.as_ptr()), None, &mut pidl, 0, None) }
            .map_err(|error| format!("SHParseDisplayName: {}", error))?;

        let mut info: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
        info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        info.fMask = SEE_MASK_IDLIST;
        let verb_wide: Vec<u16> = verb.encode_utf16().chain(std::iter::once(0)).collect();
        info.lpVerb = PCWSTR(verb_wide.as_ptr());
        info.lpIDList = pidl as *mut c_void;
        info.nShow = 1; // SW_SHOWNORMAL
        unsafe { ShellExecuteExW(&mut info) }
            .map_err(|error| format!("ShellExecuteExW({}): {}", verb, error))?;
        Ok(())
    })();
    if !pidl.is_null() {
        unsafe {
            CoTaskMemFree(Some(pidl as *const c_void));
        }
    }
    if com_status.0 >= 0 {
        unsafe {
            CoUninitialize();
        }
    }
    result
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn open_shell_item(_target: &str, _verb: &str) -> Result<(), String> {
    Err("Shell items are only supported on Windows".to_string())
}

#[cfg(all(test, target_os = "windows"))]
mod tests {
    #[test]
    fn detects_drives_and_enumerates_portable_devices() {
        let drives = super::logical_drive_letters();
        assert!(!drives.is_empty(), "expected at least one drive letter");
        let com = unsafe {
            windows::Win32::System::Com::CoInitializeEx(
                None,
                windows::Win32::System::Com::COINIT_APARTMENTTHREADED
                    | windows::Win32::System::Com::COINIT_DISABLE_OLE1DDE,
            )
        };
        let result = super::try_enumerate_portable_devices();
        assert!(
            result.is_ok(),
            "portable device enumeration failed: {:?}",
            result.err()
        );
        if com.0 >= 0 {
            unsafe {
                windows::Win32::System::Com::CoUninitialize();
            }
        }
    }
}
