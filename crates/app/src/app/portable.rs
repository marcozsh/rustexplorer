//! Virtual browsing of portable shell folders (MTP phones, etc.).
//!
//! These items live in the Windows Shell namespace, not on a filesystem, so
//! they are addressed by absolute PIDL bytes (kept in the tab location crumbs
//! and per-entry cache) and their files are streamed to a local cache before
//! opening or previewing them.

use std::path::{Path, PathBuf};

use crate::app::app_data_dir;

#[derive(Clone)]
pub(crate) struct ShellEntry {
    pub(crate) name: String,
    /// Absolute shell parsing name (`SIGDN_DESKTOPABSOLUTEPARSING`), used as the
    /// entry `path` string in the UI lists.
    pub(crate) target: String,
    /// Absolute PIDL bytes for this item.
    pub(crate) pidl: Vec<u8>,
    pub(crate) is_dir: bool,
    pub(crate) size: u64,
    pub(crate) modified: i64,
    pub(crate) created: i64,
    pub(crate) extension: String,
}

#[cfg(target_os = "windows")]
mod imp {
    use super::*;
    use std::ffi::c_void;
    use windows::core::{Interface, PCWSTR};
    use windows::Win32::Foundation::{FILETIME, HWND, PROPERTYKEY};
    use windows::Win32::Storage::EnhancedStorage::{PKEY_DateModified, PKEY_Size};
    use windows::Win32::System::Com::{
        CoInitializeEx, CoTaskMemAlloc, CoTaskMemFree, CoUninitialize, IStream,
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
    };
    use windows::Win32::System::SystemServices::{SFGAO_FLAGS, SFGAO_FOLDER, SFGAO_HIDDEN};
    use windows::Win32::UI::Shell::Common::ITEMIDLIST;
    use windows::Win32::UI::Shell::{
        ILCombine, ILFree, ILGetSize, IShellFolder, IShellItem, IShellItem2,
        SHCreateItemFromIDList, SHCreateShellItem, SHGetDesktopFolder, SHParseDisplayName,
        SHCONTF_FOLDERS, SHCONTF_NONFOLDERS, SIGDN_DESKTOPABSOLUTEPARSING, SIGDN_NORMALDISPLAY,
    };

    pub(super) struct PidlMem(*mut ITEMIDLIST);

    impl PidlMem {
        pub(super) fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
            if bytes.is_empty() {
                return Err("empty PIDL".to_string());
            }
            unsafe {
                let pointer = CoTaskMemAlloc(bytes.len()) as *mut ITEMIDLIST;
                if pointer.is_null() {
                    return Err("CoTaskMemAlloc failed".to_string());
                }
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), pointer as *mut u8, bytes.len());
                Ok(Self(pointer))
            }
        }

        pub(super) fn as_ptr(&self) -> *const ITEMIDLIST {
            self.0 as *const ITEMIDLIST
        }

        pub(super) fn as_mut_ptr(&self) -> *mut ITEMIDLIST {
            self.0
        }
    }

    impl Drop for PidlMem {
        fn drop(&mut self) {
            unsafe {
                CoTaskMemFree(Some(self.0 as *const c_void));
            }
        }
    }

    unsafe fn pidl_bytes(pointer: *const ITEMIDLIST) -> Vec<u8> {
        let size = ILGetSize(Some(pointer));
        if size == 0 {
            return Vec::new();
        }
        std::slice::from_raw_parts(pointer as *const u8, size as usize).to_vec()
    }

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

    fn filetime_to_unix(time: FILETIME) -> i64 {
        let ticks = ((time.dwHighDateTime as u64) << 32) | time.dwLowDateTime as u64;
        const EPOCH: u64 = 116_444_736_000_000_000;
        if ticks > EPOCH {
            ((ticks - EPOCH) / 10_000_000) as i64
        } else {
            0
        }
    }

    /// Resolve a parsing name (e.g. sidebar device root) to absolute PIDL bytes.
    pub(crate) fn pidl_from_target(target: &str) -> Result<Vec<u8>, String> {
        let wide: Vec<u16> = target.encode_utf16().chain(std::iter::once(0)).collect();
        let mut pidl: *mut ITEMIDLIST = std::ptr::null_mut();
        let result = unsafe {
            SHParseDisplayName(PCWSTR(wide.as_ptr()), None, &mut pidl, 0, None)
                .map_err(|error| format!("SHParseDisplayName: {}", error))
        };
        if let Err(error) = result {
            return Err(error);
        }
        if pidl.is_null() {
            return Err("SHParseDisplayName returned no PIDL".to_string());
        }
        let bytes = unsafe { pidl_bytes(pidl as *const ITEMIDLIST) };
        unsafe {
            CoTaskMemFree(Some(pidl as *const c_void));
        }
        if bytes.is_empty() {
            Err("Empty PIDL".to_string())
        } else {
            Ok(bytes)
        }
    }

    /// Enumerate a shell folder (device root, storage, subfolder) by absolute PIDL.
    pub(crate) fn list_shell_folder(parent_pidl: &[u8]) -> Result<Vec<ShellEntry>, String> {
        let parent = PidlMem::from_bytes(parent_pidl)?;
        unsafe {
            let desktop =
                SHGetDesktopFolder().map_err(|error| format!("SHGetDesktopFolder: {}", error))?;
            let folder: IShellFolder = desktop
                .BindToObject(parent.as_ptr(), None)
                .map_err(|error| format!("BindToObject: {}", error))?;
            let mut enum_opt = None;
            let hr = folder.EnumObjects(
                HWND(std::ptr::null_mut()),
                (SHCONTF_FOLDERS.0 | SHCONTF_NONFOLDERS.0) as u32,
                &mut enum_opt,
            );
            if hr.0 < 0 {
                return Err(format!("EnumObjects: {:?}", hr));
            }
            let enumerator =
                enum_opt.ok_or_else(|| "EnumObjects returned no enumerator".to_string())?;
            let mask = SFGAO_FLAGS(SFGAO_FOLDER.0 | SFGAO_HIDDEN.0);
            let mut entries = Vec::new();
            loop {
                let mut children: [*mut ITEMIDLIST; 1] = [std::ptr::null_mut()];
                let mut fetched = 0u32;
                let hr = enumerator.Next(&mut children, Some(&mut fetched));
                let child = children[0];
                if hr.0 < 0 || fetched == 0 || child.is_null() {
                    break;
                }
                let item_result = SHCreateShellItem(
                    Some(parent.as_ptr()),
                    Some(&folder),
                    child as *const ITEMIDLIST,
                );
                if let Ok(item) = item_result {
                    if let Ok(attributes) = item.GetAttributes(mask) {
                        let hidden = attributes.0 & SFGAO_HIDDEN.0 != 0;
                        if !hidden {
                            if let (Ok(display), Ok(parsing)) = (
                                item.GetDisplayName(SIGDN_NORMALDISPLAY),
                                item.GetDisplayName(SIGDN_DESKTOPABSOLUTEPARSING),
                            ) {
                                let name = pwstr_to_string(display);
                                let target = pwstr_to_string(parsing);
                                CoTaskMemFree(Some(display.0 as *const c_void));
                                CoTaskMemFree(Some(parsing.0 as *const c_void));
                                let combined = ILCombine(
                                    Some(parent.as_ptr()),
                                    Some(child as *const ITEMIDLIST),
                                );
                                let pidl = if combined.is_null() {
                                    Vec::new()
                                } else {
                                    let bytes = pidl_bytes(combined as *const ITEMIDLIST);
                                    ILFree(Some(combined as *const ITEMIDLIST));
                                    bytes
                                };
                                if !name.is_empty() && !target.is_empty() && !pidl.is_empty() {
                                    let is_dir = attributes.0 & SFGAO_FOLDER.0 != 0;
                                    let mut size = 0u64;
                                    let mut modified = 0i64;
                                    let created = 0i64;
                                    if let Ok(item2) = item.cast::<IShellItem2>() {
                                        if let Ok(value) =
                                            item2.GetUInt64(&PKEY_Size as *const PROPERTYKEY)
                                        {
                                            size = value;
                                        }
                                        if let Ok(time) = item2
                                            .GetFileTime(&PKEY_DateModified as *const PROPERTYKEY)
                                        {
                                            modified = filetime_to_unix(time);
                                        }
                                    }
                                    let extension = if is_dir {
                                        String::new()
                                    } else {
                                        Path::new(&name)
                                            .extension()
                                            .and_then(|ext| ext.to_str())
                                            .unwrap_or("")
                                            .to_string()
                                    };
                                    let _ = created;
                                    entries.push(ShellEntry {
                                        name,
                                        target,
                                        pidl,
                                        is_dir,
                                        size,
                                        modified,
                                        created,
                                        extension,
                                    });
                                }
                            }
                        }
                    }
                }
                CoTaskMemFree(Some(child as *const c_void));
            }
            Ok(entries)
        }
    }

    fn ensure_com() -> bool {
        let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) };
        hr.0 >= 0
    }

    fn stream_to_file(entry: &ShellEntry, destination: &Path) -> Result<u64, String> {
        let pidl = PidlMem::from_bytes(&entry.pidl)?;
        let item: IShellItem = unsafe {
            SHCreateItemFromIDList(pidl.as_ptr())
                .map_err(|error| format!("SHCreateItemFromIDList: {}", error))?
        };
        let stream: IStream = unsafe {
            item.BindToHandler(None, &windows::Win32::UI::Shell::BHID_Stream)
                .map_err(|error| format!("BindToHandler(BHID_Stream): {}", error))?
        };
        let mut file = std::fs::File::create(destination)
            .map_err(|error| format!("create {}: {}", destination.display(), error))?;
        use std::io::Write;
        let mut buffer = vec![0u8; 64 * 1024];
        let mut total = 0u64;
        loop {
            let mut read = 0u32;
            let hr = unsafe {
                stream.Read(
                    buffer.as_mut_ptr() as *mut c_void,
                    buffer.len() as u32,
                    Some(&mut read),
                )
            };
            if hr.0 < 0 {
                return Err(format!("IStream::Read failed: {:?}", hr));
            }
            if read == 0 {
                break;
            }
            file.write_all(&buffer[..read as usize])
                .map_err(|error| format!("write {}: {}", destination.display(), error))?;
            total += read as u64;
        }
        Ok(total)
    }

    /// Extract a portable shell item to a local cache file (same directory name
    /// keeps the original file name for previews and default apps).
    pub(crate) fn extract_to_cache(entry: &ShellEntry) -> Result<PathBuf, String> {
        let com = ensure_com();
        let result = (|| -> Result<PathBuf, String> {
            let cache_root = app_data_dir().join("portable_cache");
            let hash = fnv1a(entry.target.as_bytes());
            let folder = cache_root.join(format!("{:016x}", hash));
            std::fs::create_dir_all(&folder)
                .map_err(|error| format!("create cache dir: {}", error))?;
            let file_name = sanitize_file_name(&entry.name);
            let destination = folder.join(file_name);
            if entry.size > 0
                && destination
                    .metadata()
                    .map(|metadata| metadata.len() == entry.size)
                    .unwrap_or(false)
            {
                return Ok(destination);
            }
            let temp = destination.with_extension("part");
            stream_to_file(entry, &temp)?;
            if destination.exists() {
                let _ = std::fs::remove_file(&destination);
            }
            std::fs::rename(&temp, &destination)
                .map_err(|error| format!("rename cache file: {}", error))?;
            Ok(destination)
        })();
        if com {
            unsafe {
                CoUninitialize();
            }
        }
        result
    }

    /// Open a shell item by PIDL with the given verb (`open`, `properties`).
    pub(crate) fn open_pidl_with_verb(pidl_bytes: &[u8], verb: &str) -> Result<(), String> {
        let com = ensure_com();
        let result = (|| -> Result<(), String> {
            let pidl = PidlMem::from_bytes(pidl_bytes)?;
            let mut info: windows::Win32::UI::Shell::SHELLEXECUTEINFOW =
                unsafe { std::mem::zeroed() };
            info.cbSize =
                std::mem::size_of::<windows::Win32::UI::Shell::SHELLEXECUTEINFOW>() as u32;
            info.fMask = windows::Win32::UI::Shell::SEE_MASK_IDLIST;
            let verb_wide: Vec<u16> = verb.encode_utf16().chain(std::iter::once(0)).collect();
            info.lpVerb = PCWSTR(verb_wide.as_ptr());
            info.lpIDList = pidl.as_mut_ptr() as *mut c_void;
            info.nShow = 1;
            let _ = CLSCTX_INPROC_SERVER;
            unsafe { windows::Win32::UI::Shell::ShellExecuteExW(&mut info) }
                .map_err(|error| format!("ShellExecuteExW({}): {}", verb, error))?;
            Ok(())
        })();
        if com {
            unsafe {
                CoUninitialize();
            }
        }
        result
    }

    fn sanitize_file_name(name: &str) -> String {
        let cleaned: String = name
            .chars()
            .map(|ch| {
                if ch.is_control()
                    || matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
                {
                    '_'
                } else {
                    ch
                }
            })
            .collect();
        let trimmed = cleaned.trim().trim_end_matches('.');
        if trimmed.is_empty() || trimmed == "." || trimmed == ".." {
            "file".to_string()
        } else {
            trimmed.to_string()
        }
    }

    fn fnv1a(bytes: &[u8]) -> u64 {
        let mut hash: u64 = 0xcbf29ce484222325;
        for byte in bytes {
            hash ^= *byte as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
        hash
    }
}

#[cfg(target_os = "windows")]
pub(crate) use imp::{extract_to_cache, list_shell_folder, open_pidl_with_verb, pidl_from_target};

#[cfg(not(target_os = "windows"))]
pub(crate) fn pidl_from_target(_target: &str) -> Result<Vec<u8>, String> {
    Err("Portable shell browsing is only supported on Windows".to_string())
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn list_shell_folder(_parent_pidl: &[u8]) -> Result<Vec<ShellEntry>, String> {
    Err("Portable shell browsing is only supported on Windows".to_string())
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn extract_to_cache(_entry: &ShellEntry) -> Result<PathBuf, String> {
    Err("Portable shell browsing is only supported on Windows".to_string())
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn open_pidl_with_verb(_pidl_bytes: &[u8], _verb: &str) -> Result<(), String> {
    Err("Portable shell browsing is only supported on Windows".to_string())
}
