//! Virtual browsing of portable shell folders (MTP phones, etc.).
//!
//! These items live in the Windows Shell namespace, not on a filesystem, so
//! they are addressed by absolute PIDL bytes (kept in the tab location crumbs
//! and per-entry cache) and their files are streamed to a local cache before
//! opening or previewing them.

use std::path::{Path, PathBuf};

use crate::app::app_data_dir;

/// One side of a shell file operation: a filesystem path or an absolute PIDL
/// inside a portable device (MTP phone, etc.).
#[derive(Clone)]
pub(crate) enum IoLocation {
    Local(PathBuf),
    Shell(Vec<u8>),
}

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
    use windows::core::GUID;
    use windows::core::{Interface, PCWSTR};
    use windows::Win32::Foundation::{FILETIME, HWND, PROPERTYKEY};
    use windows::Win32::Storage::EnhancedStorage::{PKEY_DateModified, PKEY_Size};
    use windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_DIRECTORY;
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemAlloc, CoTaskMemFree, CoUninitialize, IStream,
        CLSCTX_ALL, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
    };
    use windows::Win32::System::SystemServices::{SFGAO_FLAGS, SFGAO_FOLDER, SFGAO_HIDDEN};
    use windows::Win32::UI::Shell::Common::ITEMIDLIST;
    use windows::Win32::UI::Shell::{
        IFileOperation, IFileOperationProgressSink, ILCombine, ILFree, ILGetSize, IShellFolder,
        IShellItem, IShellItem2, SHCreateItemFromIDList, SHCreateItemFromParsingName,
        SHCreateShellItem, SHGetDesktopFolder, SHParseDisplayName, FILEOPERATION_FLAGS, FOF_NO_UI,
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

    fn stream_pidl_to_file(pidl_bytes: &[u8], destination: &Path) -> Result<u64, String> {
        let pidl = PidlMem::from_bytes(pidl_bytes)?;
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

    fn shell_item_info(pidl_bytes: &[u8]) -> Result<(String, bool, u64), String> {
        let pidl = PidlMem::from_bytes(pidl_bytes)?;
        let item: IShellItem = unsafe {
            SHCreateItemFromIDList(pidl.as_ptr())
                .map_err(|error| format!("SHCreateItemFromIDList: {}", error))?
        };
        let attributes = unsafe {
            item.GetAttributes(SFGAO_FLAGS(SFGAO_FOLDER.0))
                .map_err(|error| format!("GetAttributes: {}", error))?
        };
        let is_dir = attributes.0 & SFGAO_FOLDER.0 != 0;
        let display = unsafe {
            item.GetDisplayName(SIGDN_NORMALDISPLAY)
                .map_err(|error| format!("GetDisplayName: {}", error))?
        };
        let name = pwstr_to_string(display);
        unsafe {
            CoTaskMemFree(Some(display.0 as *const c_void));
        }
        let mut size = 0u64;
        if let Ok(item2) = item.cast::<IShellItem2>() {
            if let Ok(value) = unsafe { item2.GetUInt64(&PKEY_Size as *const PROPERTYKEY) } {
                size = value;
            }
        }
        Ok((name, is_dir, size))
    }

    fn extract_pidl_to_cache(
        pidl_bytes: &[u8],
        name: &str,
        size_hint: u64,
    ) -> Result<PathBuf, String> {
        let cache_root = app_data_dir().join("portable_cache");
        let hash = fnv1a(pidl_bytes);
        let folder = cache_root.join(format!("{:016x}", hash));
        std::fs::create_dir_all(&folder).map_err(|error| format!("create cache dir: {}", error))?;
        let file_name = sanitize_file_name(name);
        let destination = folder.join(file_name);
        if size_hint > 0
            && destination
                .metadata()
                .map(|metadata| metadata.len() == size_hint)
                .unwrap_or(false)
        {
            return Ok(destination);
        }
        let temp = destination.with_extension("part");
        stream_pidl_to_file(pidl_bytes, &temp)?;
        if destination.exists() {
            let _ = std::fs::remove_file(&destination);
        }
        std::fs::rename(&temp, &destination)
            .map_err(|error| format!("rename cache file: {}", error))?;
        Ok(destination)
    }

    /// Extract a portable shell item to a local cache file (same directory name
    /// keeps the original file name for previews and default apps).
    pub(crate) fn extract_to_cache(entry: &ShellEntry) -> Result<PathBuf, String> {
        let com = ensure_com();
        let result = extract_pidl_to_cache(&entry.pidl, &entry.name, entry.size);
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

    const CLSID_FILE_OPERATION: GUID = GUID::from_u128(0x3ad05575_8857_4850_9277_11b85bdb8e09);

    fn wide_terminated(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn item_from_location(location: &IoLocation) -> Result<IShellItem, String> {
        match location {
            IoLocation::Local(path) => {
                let wide = wide_terminated(&path.to_string_lossy());
                unsafe {
                    SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None).map_err(|error| {
                        format!("SHCreateItemFromParsingName({}): {}", path.display(), error)
                    })
                }
            }
            IoLocation::Shell(pidl_bytes) => {
                let pidl = PidlMem::from_bytes(pidl_bytes)?;
                unsafe {
                    SHCreateItemFromIDList(pidl.as_ptr())
                        .map_err(|error| format!("SHCreateItemFromIDList: {}", error))
                }
            }
        }
    }

    /// Run a queued shell operation (`IFileOperation`) on an STA thread with no
    /// confirmation/error UI and wait for it to finish.
    fn run_file_operation<F>(queue: F) -> Result<(), String>
    where
        F: FnOnce(&IFileOperation) -> Result<(), String>,
    {
        static FILE_OP_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let com = ensure_com();
        let _guard = FILE_OP_LOCK
            .lock()
            .map_err(|_| "Shell operation lock poisoned".to_string())?;
        let result = (|| -> Result<(), String> {
            let operation: IFileOperation = unsafe {
                CoCreateInstance(&CLSID_FILE_OPERATION, None, CLSCTX_ALL)
                    .map_err(|error| format!("CoCreateInstance(FileOperation): {}", error))?
            };
            unsafe {
                operation
                    .SetOperationFlags(FILEOPERATION_FLAGS(FOF_NO_UI.0))
                    .map_err(|error| format!("SetOperationFlags: {}", error))?;
            }
            queue(&operation)?;
            unsafe {
                operation
                    .PerformOperations()
                    .map_err(|error| format!("PerformOperations: {}", error))?;
                let aborted = operation
                    .GetAnyOperationsAborted()
                    .map_err(|error| format!("GetAnyOperationsAborted: {}", error))?;
                if aborted.as_bool() {
                    return Err("Operation was aborted or failed".to_string());
                }
            }
            Ok(())
        })();
        if com {
            unsafe {
                CoUninitialize();
            }
        }
        result
    }

    /// Copy or move filesystem paths and/or shell PIDL items into a local
    /// folder or a portable shell folder.
    pub(crate) fn transfer_items(
        sources: &[IoLocation],
        destination: &IoLocation,
        move_items: bool,
    ) -> Result<(), String> {
        if sources.is_empty() {
            return Err("No items to transfer".to_string());
        }
        // MTP folders do not support server-side CopyItem between two locations
        // on the same device. Fall back to streaming the file to the local cache
        // and uploading it into the destination folder.
        if !move_items
            && matches!(destination, IoLocation::Shell(_))
            && sources
                .iter()
                .all(|source| matches!(source, IoLocation::Shell(_)))
        {
            let IoLocation::Shell(destination_pidl) = destination else {
                unreachable!()
            };
            for source in sources {
                let IoLocation::Shell(source_pidl) = source else {
                    unreachable!()
                };
                let (name, is_dir, size) = shell_item_info(source_pidl)?;
                if is_dir {
                    return Err(
                        "Copying folders between locations on the portable device is not supported; move it instead"
                            .to_string(),
                    );
                }
                let com = ensure_com();
                let cached = extract_pidl_to_cache(source_pidl, &name, size);
                if com {
                    unsafe {
                        CoUninitialize();
                    }
                }
                let cached = cached?;
                let local_source = IoLocation::Local(cached);
                let destination_owned = IoLocation::Shell(destination_pidl.clone());
                run_file_operation(|operation| {
                    let source_item = item_from_location(&local_source)?;
                    let destination_item = item_from_location(&destination_owned)?;
                    unsafe {
                        operation
                            .CopyItem(
                                &source_item,
                                &destination_item,
                                PCWSTR::null(),
                                None::<&IFileOperationProgressSink>,
                            )
                            .map_err(|error| format!("CopyItem: {}", error))?;
                    }
                    Ok(())
                })?;
            }
            return Ok(());
        }
        run_file_operation(|operation| {
            let destination_item = item_from_location(destination)?;
            for source in sources {
                let source_item = item_from_location(source)?;
                unsafe {
                    if move_items {
                        operation
                            .MoveItem(
                                &source_item,
                                &destination_item,
                                PCWSTR::null(),
                                None::<&IFileOperationProgressSink>,
                            )
                            .map_err(|error| format!("MoveItem: {}", error))?;
                    } else {
                        operation
                            .CopyItem(
                                &source_item,
                                &destination_item,
                                PCWSTR::null(),
                                None::<&IFileOperationProgressSink>,
                            )
                            .map_err(|error| format!("CopyItem: {}", error))?;
                    }
                }
            }
            Ok(())
        })
    }

    pub(crate) fn delete_shell_items(pidls: &[Vec<u8>]) -> Result<(), String> {
        if pidls.is_empty() {
            return Err("No items to delete".to_string());
        }
        run_file_operation(|operation| {
            for pidl_bytes in pidls {
                let pidl = PidlMem::from_bytes(pidl_bytes)?;
                let item: IShellItem = unsafe {
                    SHCreateItemFromIDList(pidl.as_ptr())
                        .map_err(|error| format!("SHCreateItemFromIDList: {}", error))?
                };
                unsafe {
                    operation
                        .DeleteItem(&item, None::<&IFileOperationProgressSink>)
                        .map_err(|error| format!("DeleteItem: {}", error))?;
                }
            }
            Ok(())
        })
    }

    pub(crate) fn rename_shell_item(pidl_bytes: &[u8], new_name: &str) -> Result<(), String> {
        if new_name.trim().is_empty() || new_name.contains(['\\', '/']) {
            return Err("Invalid name".to_string());
        }
        let wide = wide_terminated(new_name);
        run_file_operation(|operation| {
            let pidl = PidlMem::from_bytes(pidl_bytes)?;
            let item: IShellItem = unsafe {
                SHCreateItemFromIDList(pidl.as_ptr())
                    .map_err(|error| format!("SHCreateItemFromIDList: {}", error))?
            };
            unsafe {
                operation
                    .RenameItem(
                        &item,
                        PCWSTR(wide.as_ptr()),
                        None::<&IFileOperationProgressSink>,
                    )
                    .map_err(|error| format!("RenameItem: {}", error))?;
            }
            Ok(())
        })
    }

    pub(crate) fn new_shell_folder(parent_pidl: &[u8], name: &str) -> Result<(), String> {
        let trimmed = name.trim();
        if trimmed.is_empty() || trimmed.contains(['\\', '/']) {
            return Err("Invalid name".to_string());
        }
        let wide = wide_terminated(trimmed);
        run_file_operation(|operation| {
            let parent = PidlMem::from_bytes(parent_pidl)?;
            let folder: IShellItem = unsafe {
                SHCreateItemFromIDList(parent.as_ptr())
                    .map_err(|error| format!("SHCreateItemFromIDList: {}", error))?
            };
            unsafe {
                operation
                    .NewItem(
                        &folder,
                        FILE_ATTRIBUTE_DIRECTORY.0,
                        PCWSTR(wide.as_ptr()),
                        PCWSTR::null(),
                        None::<&IFileOperationProgressSink>,
                    )
                    .map_err(|error| format!("NewItem: {}", error))?;
            }
            Ok(())
        })
    }

    /// Build a `CFSTR_SHELLIDLIST` (`CIDA`) blob for dragging portable shell
    /// items to other shell targets (Explorer, desktop, etc.). `parent_pidl`
    /// is the absolute PIDL of the folder containing the items; when empty the
    /// desktop root is used. Each item PIDL is converted to a child PIDL
    /// relative to that parent when possible.
    pub(crate) fn build_shell_idlist_array(parent_pidl: &[u8], item_pidls: &[Vec<u8>]) -> Vec<u8> {
        // Parent PIDL: an actual folder PIDL, or the empty desktop root ITEMIDLIST
        // (just the two-byte terminator).
        let parent: Vec<u8> = if parent_pidl.len() > 2 {
            parent_pidl.to_vec()
        } else {
            vec![0, 0]
        };
        let prefix = if parent.len() > 2 {
            &parent[..parent.len() - 2]
        } else {
            &[][..]
        };
        let children: Vec<Vec<u8>> = item_pidls
            .iter()
            .map(|pidl| {
                if !prefix.is_empty() && pidl.starts_with(prefix) && pidl.len() > prefix.len() {
                    pidl[prefix.len()..].to_vec()
                } else {
                    pidl.clone()
                }
            })
            .collect();
        // `cidl` counts only the relative item PIDLs; aoffset has cidl + 1 entries
        // (index 0 is the parent folder PIDL, 1..=cidl are the item PIDLs).
        let cidl = children.len();
        let header_len = 4 + 4 * (cidl + 1);
        let mut offset = header_len;
        let mut offsets = Vec::with_capacity(cidl + 1);
        offsets.push(offset);
        offset += parent.len();
        for pidl in &children {
            offsets.push(offset);
            offset += pidl.len();
        }
        let mut buffer = Vec::with_capacity(offset);
        buffer.extend_from_slice(&(cidl as u32).to_le_bytes());
        for value in offsets {
            buffer.extend_from_slice(&(value as u32).to_le_bytes());
        }
        buffer.extend_from_slice(&parent);
        for pidl in &children {
            buffer.extend_from_slice(pidl);
        }
        buffer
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
pub(crate) use imp::{
    build_shell_idlist_array, delete_shell_items, extract_to_cache, list_shell_folder,
    new_shell_folder, open_pidl_with_verb, pidl_from_target, rename_shell_item, transfer_items,
};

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

#[cfg(not(target_os = "windows"))]
pub(crate) fn transfer_items(
    _sources: &[IoLocation],
    _destination: &IoLocation,
    _move_items: bool,
) -> Result<(), String> {
    Err("Portable shell browsing is only supported on Windows".to_string())
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn delete_shell_items(_pidls: &[Vec<u8>]) -> Result<(), String> {
    Err("Portable shell browsing is only supported on Windows".to_string())
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn rename_shell_item(_pidl_bytes: &[u8], _new_name: &str) -> Result<(), String> {
    Err("Portable shell browsing is only supported on Windows".to_string())
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn new_shell_folder(_parent_pidl: &[u8], _name: &str) -> Result<(), String> {
    Err("Portable shell browsing is only supported on Windows".to_string())
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn build_shell_idlist_array(_parent_pidl: &[u8], _item_pidls: &[Vec<u8>]) -> Vec<u8> {
    Vec::new()
}
