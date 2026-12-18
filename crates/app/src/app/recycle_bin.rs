//! Windows Recycle Bin support: enumerate `$I`/`$R` pairs in `$Recycle.Bin`,
//! restore or permanently delete entries, and send local files to the Recycle Bin.

use std::path::{Path, PathBuf};

use super::*;

#[derive(Clone)]
pub(crate) struct RecycleBinEntry {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) original_path: String,
    pub(crate) deleted_at: i64,
    pub(crate) size: u64,
    pub(crate) is_dir: bool,
    pub(crate) metadata_path: PathBuf,
    pub(crate) content_path: PathBuf,
}

#[derive(Clone)]
pub(crate) enum RecycleConfirm {
    EmptyAll,
    DeleteSelected(Vec<String>),
}

#[derive(Default)]
pub(crate) struct RecycleResult {
    pub(crate) affected: usize,
    pub(crate) errors: Vec<String>,
}

fn decode_utf16_z(bytes: &[u8]) -> String {
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
        .collect();
    let end = units
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(units.len());
    String::from_utf16_lossy(&units[..end])
}

/// Parse a Windows `$I` metadata file: version, original size, deletion time, original path.
fn parse_i_file(path: &Path) -> Option<(String, u64, i64)> {
    let data = std::fs::read(path).ok()?;
    if data.len() < 24 {
        return None;
    }
    let version = u64::from_le_bytes(data[0..8].try_into().ok()?);
    let size = u64::from_le_bytes(data[8..16].try_into().ok()?);
    let filetime = u64::from_le_bytes(data[16..24].try_into().ok()?);
    let original = if version >= 2 && data.len() >= 28 {
        let chars = u32::from_le_bytes(data[24..28].try_into().ok()?) as usize;
        let remaining = (data.len() - 28) / 2;
        let count = chars.min(remaining).max(1);
        decode_utf16_z(&data[28..28 + (count * 2).min(data.len() - 28)])
    } else {
        let end = data.len().min(24 + 520);
        decode_utf16_z(&data[24..end])
    };
    let original = original.trim_end_matches('\0').trim().to_string();
    if original.is_empty() {
        return None;
    }
    let unix_secs = (filetime / 10_000_000) as i64 - 11_644_473_600;
    Some((original, size, unix_secs))
}

#[cfg(target_os = "windows")]
fn is_local_drive(letter: u8) -> bool {
    use windows_sys::Win32::Storage::FileSystem::GetDriveTypeW;
    let root: Vec<u16> = format!("{}:\\", letter as char)
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    // DRIVE_REMOVABLE = 2, DRIVE_FIXED = 3, DRIVE_RAMDISK = 6.
    matches!(unsafe { GetDriveTypeW(root.as_ptr()) }, 2 | 3 | 6)
}

#[cfg(not(target_os = "windows"))]
fn is_local_drive(_letter: u8) -> bool {
    false
}

/// Enumerate Recycle Bin entries for the current user's accessible SID folders on local drives.
pub(crate) fn list_recycle_bin() -> Vec<RecycleBinEntry> {
    let mut entries = Vec::new();
    for letter in b'A'..=b'Z' {
        if !is_local_drive(letter) {
            continue;
        }
        let recycle_root = PathBuf::from(format!("{}:\\$Recycle.Bin", letter as char));
        let Ok(sid_dirs) = std::fs::read_dir(&recycle_root) else {
            continue;
        };
        for sid_entry in sid_dirs.flatten() {
            let sid_dir = sid_entry.path();
            if !sid_dir.is_dir() {
                continue;
            }
            let Ok(files) = std::fs::read_dir(&sid_dir) else {
                continue;
            };
            for file in files.flatten() {
                let metadata_path = file.path();
                let Some(file_name) = metadata_path.file_name().and_then(|name| name.to_str())
                else {
                    continue;
                };
                if !file_name.starts_with("$I") || file_name.len() <= 2 {
                    continue;
                }
                let Some((original_path, metadata_size, deleted_at)) = parse_i_file(&metadata_path)
                else {
                    continue;
                };
                let content_path = sid_dir.join(format!("$R{}", &file_name[2..]));
                if !content_path.exists() {
                    continue;
                }
                let is_dir = content_path.is_dir();
                let size = if is_dir {
                    metadata_size
                } else {
                    std::fs::metadata(&content_path)
                        .map(|meta| meta.len())
                        .unwrap_or(metadata_size)
                };
                let name = Path::new(&original_path)
                    .file_name()
                    .map(|part| part.to_string_lossy().to_string())
                    .filter(|part| !part.is_empty())
                    .unwrap_or_else(|| original_path.clone());
                let id = metadata_path.to_string_lossy().to_string();
                entries.push(RecycleBinEntry {
                    id,
                    name,
                    original_path,
                    deleted_at,
                    size,
                    is_dir,
                    metadata_path,
                    content_path,
                });
            }
        }
    }
    entries.sort_by(|a, b| {
        b.deleted_at
            .cmp(&a.deleted_at)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    entries
}

pub(crate) fn format_deleted_timestamp(unix_secs: i64) -> String {
    use chrono::{Local, TimeZone, Utc};
    Utc.timestamp_opt(unix_secs, 0)
        .single()
        .map(|dt| {
            dt.with_timezone(&Local)
                .format("%Y-%m-%d %H:%M")
                .to_string()
        })
        .unwrap_or_else(|| "-".to_string())
}

pub(crate) fn restore_entries(entries: &[RecycleBinEntry]) -> RecycleResult {
    let mut result = RecycleResult::default();
    for entry in entries {
        let destination = PathBuf::from(&entry.original_path);
        if destination.exists() {
            result.errors.push(tf(
                Key::RecycleRestoreExists,
                &[&entry.name, &entry.original_path],
            ));
            continue;
        }
        if let Some(parent) = destination.parent() {
            if !parent.as_os_str().is_empty() {
                if let Err(error) = std::fs::create_dir_all(parent) {
                    result.errors.push(tf(
                        Key::RecycleRestoreFailed,
                        &[&entry.name, &error.to_string()],
                    ));
                    continue;
                }
            }
        }
        match std::fs::rename(&entry.content_path, &destination) {
            Ok(()) => {
                let _ = std::fs::remove_file(&entry.metadata_path);
                result.affected += 1;
            }
            Err(error) => {
                result.errors.push(tf(
                    Key::RecycleRestoreFailed,
                    &[&entry.name, &error.to_string()],
                ));
            }
        }
    }
    result
}

pub(crate) fn delete_entries_permanently(entries: &[RecycleBinEntry]) -> RecycleResult {
    let mut result = RecycleResult::default();
    for entry in entries {
        let remove_result = if entry.content_path.is_dir() {
            std::fs::remove_dir_all(&entry.content_path)
        } else {
            std::fs::remove_file(&entry.content_path)
        };
        match remove_result {
            Ok(()) => {
                let _ = std::fs::remove_file(&entry.metadata_path);
                result.affected += 1;
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let _ = std::fs::remove_file(&entry.metadata_path);
                result.affected += 1;
            }
            Err(error) => {
                result.errors.push(tf(
                    Key::RecycleDeleteFailed,
                    &[&entry.name, &error.to_string()],
                ));
            }
        }
    }
    result
}

pub(crate) fn empty_recycle_bin() -> RecycleResult {
    let entries = list_recycle_bin();
    delete_entries_permanently(&entries)
}

/// Move local filesystem paths to the Windows Recycle Bin using `SHFileOperationW`.
#[cfg(target_os = "windows")]
pub(crate) fn send_paths_to_recycle_bin(paths: &[PathBuf]) -> Result<usize, String> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::{
        SHFileOperationW, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FO_DELETE,
        SHFILEOPSTRUCTW,
    };

    if paths.is_empty() {
        return Ok(0);
    }
    let mut wide: Vec<u16> = Vec::new();
    for path in paths {
        wide.extend(path.as_os_str().encode_wide());
        wide.push(0);
    }
    wide.push(0);
    let mut operation = SHFILEOPSTRUCTW {
        wFunc: FO_DELETE,
        pFrom: PCWSTR(wide.as_ptr()),
        fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_SILENT).0 as u16,
        ..Default::default()
    };
    let code = unsafe { SHFileOperationW(&mut operation) };
    if code != 0 {
        return Err(format!("SHFileOperationW error {}", code));
    }
    if operation.fAnyOperationsAborted.as_bool() {
        return Err("operation aborted".to_string());
    }
    Ok(paths.len())
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn send_paths_to_recycle_bin(_paths: &[PathBuf]) -> Result<usize, String> {
    Err("Recycle Bin is only supported on Windows".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_file(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join("rustexplorer_recycle_test");
        let _ = std::fs::create_dir_all(&dir);
        dir.join(name)
    }

    #[test]
    fn parses_v2_metadata_and_restores() {
        let meta = temp_file("$Irestore_test.txt");
        let content = temp_file("$Rrestore_test.txt");
        let original = std::env::temp_dir()
            .join("rustexplorer_recycle_restore_dir")
            .join("restore_test.txt");
        let _ = std::fs::remove_file(&original);
        let _ = std::fs::remove_dir_all(original.parent().unwrap());
        let path = original.to_string_lossy().to_string();
        let units: Vec<u16> = path.encode_utf16().collect();
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&2u64.to_le_bytes());
        bytes.extend_from_slice(&5u64.to_le_bytes());
        bytes.extend_from_slice(&0u64.to_le_bytes());
        bytes.extend_from_slice(&(units.len() as u32).to_le_bytes());
        for unit in &units {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
        std::fs::write(&meta, &bytes).unwrap();
        std::fs::write(&content, b"hello").unwrap();
        let parsed = parse_i_file(&meta).unwrap();
        assert_eq!(parsed.0, path);
        assert_eq!(parsed.1, 5);
        let entry = RecycleBinEntry {
            id: meta.to_string_lossy().to_string(),
            name: "restore_test.txt".to_string(),
            original_path: path.clone(),
            deleted_at: parsed.2,
            size: 5,
            is_dir: false,
            metadata_path: meta.clone(),
            content_path: content.clone(),
        };
        let result = restore_entries(&[entry]);
        assert_eq!(result.affected, 1);
        assert!(result.errors.is_empty());
        assert_eq!(std::fs::read(&original).unwrap(), b"hello");
        assert!(!meta.exists());
        assert!(!content.exists());
        let _ = std::fs::remove_file(&original);
        let _ = std::fs::remove_dir_all(original.parent().unwrap());
    }

    #[test]
    fn restores_refuses_existing_destination() {
        let meta = temp_file("$Iexists_test.txt");
        let content = temp_file("$Rexists_test.txt");
        let original = temp_file("exists_test.txt");
        std::fs::write(&original, b"existing").unwrap();
        std::fs::write(&content, b"deleted").unwrap();
        let entry = RecycleBinEntry {
            id: meta.to_string_lossy().to_string(),
            name: "exists_test.txt".to_string(),
            original_path: original.to_string_lossy().to_string(),
            deleted_at: 0,
            size: 7,
            is_dir: false,
            metadata_path: meta.clone(),
            content_path: content.clone(),
        };
        let result = restore_entries(&[entry]);
        assert_eq!(result.affected, 0);
        assert_eq!(result.errors.len(), 1);
        assert!(content.exists());
        let _ = std::fs::remove_file(&original);
        let _ = std::fs::remove_file(&content);
    }
}
