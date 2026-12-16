//! ZIP archive browsing and extraction helpers.

use std::collections::HashSet;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use rustexplorer_common::{EntryKind, FileEntry};
use zip::ZipArchive;

/// Returns true when the path looks like a ZIP archive.
pub fn is_zip_path(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("zip"))
}

/// Returns true for compressed archive formats that can be extracted
/// (ZIP internally, the rest through their associated extractor program).
pub fn is_compressed_path(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            matches!(
                ext.to_ascii_lowercase().as_str(),
                "zip" | "zipx" | "rar" | "7z" | "tar" | "gz" | "tgz" | "bz2" | "tbz2"
                    | "xz" | "txz" | "zst" | "lz4" | "cab" | "iso" | "arj" | "lzh" | "lzma"
            )
        })
}

fn find_in_program_files(subdir: &str, exe_name: &str) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    for var in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
        if let Some(base) = std::env::var_os(var) {
            candidates.push(PathBuf::from(base).join(subdir).join(exe_name));
            if var == "LOCALAPPDATA" {
                candidates.push(
                    PathBuf::from(std::env::var_os(var).unwrap())
                        .join("Programs")
                        .join(subdir)
                        .join(exe_name),
                );
            }
        }
    }
    candidates.into_iter().find(|candidate| candidate.is_file())
}

fn find_winrar() -> Option<PathBuf> {
    find_in_program_files("WinRAR", "WinRAR.exe")
}

fn find_7zip_gui() -> Option<PathBuf> {
    find_in_program_files("7-Zip", "7zG.exe")
}

/// Open the archive with its own extractor program GUI (WinRAR / 7-Zip) and wait
/// for it to finish. If no known extractor is installed, open the archive with
/// the default associated application and return `Ok(None)`.
pub fn extract_with_external_program(archive_path: &Path) -> std::io::Result<Option<PathBuf>> {
    let destination = default_extract_dir(archive_path);
    let archive_string = archive_path.to_string_lossy().to_string();
    let parent = archive_path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .map(|parent| parent.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));
    let extension = archive_path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    let prefer_winrar_first = extension == "rar";

    let launch_winrar = || -> std::io::Result<bool> {
        let Some(winrar) = find_winrar() else { return Ok(false) };
        let mut child = std::process::Command::new(winrar)
            .current_dir(&parent)
            .args(["x", "-ad", &archive_string])
            .spawn()?;
        let _ = child.wait();
        Ok(true)
    };
    let launch_7zip = || -> std::io::Result<bool> {
        let Some(seven_zip) = find_7zip_gui() else { return Ok(false) };
        let _ = fs::create_dir_all(&destination);
        let output_arg = format!("-o{}", destination.display());
        let mut child = std::process::Command::new(seven_zip)
            .args(["x", &archive_string, &output_arg])
            .spawn()?;
        let _ = child.wait();
        Ok(true)
    };

    if prefer_winrar_first {
        if launch_winrar()? { return Ok(Some(destination)); }
        if launch_7zip()? { return Ok(Some(destination)); }
    } else {
        if launch_7zip()? { return Ok(Some(destination)); }
        if launch_winrar()? { return Ok(Some(destination)); }
    }

    open::that_detached(archive_string)?;
    Ok(None)
}

fn normalize_inner(inner_dir: &str) -> String {
    inner_dir
        .replace('\\', "/")
        .trim_matches('/')
        .to_string()
}

/// List the immediate children of a directory inside a ZIP archive.
/// Returned entry paths are relative inner paths using `/` separators.
pub fn read_zip_directory(archive_path: &Path, inner_dir: &str) -> Result<Vec<FileEntry>, String> {
    let file = File::open(archive_path)
        .map_err(|err| format!("Could not open {}: {}", archive_path.display(), err))?;
    let mut archive = ZipArchive::new(file)
        .map_err(|err| format!("Invalid ZIP archive {}: {}", archive_path.display(), err))?;

    let inner_dir = normalize_inner(inner_dir);
    let prefix = if inner_dir.is_empty() {
        String::new()
    } else {
        format!("{}/", inner_dir)
    };

    let mut entries = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut next_id = 1u64;

    for index in 0..archive.len() {
        let Ok(entry) = archive.by_index(index) else { continue };
        let raw_name = entry.name().replace('\\', "/");
        let name = raw_name.trim_start_matches("./");
        if name.is_empty() || !name.starts_with(&prefix) {
            continue;
        }
        let rest = &name[prefix.len()..];
        if rest.is_empty() {
            continue;
        }

        let entry_is_dir = entry.is_dir() || name.ends_with('/');
        let rest_trimmed = rest.trim_end_matches('/');
        if rest_trimmed.is_empty() {
            continue;
        }

        if let Some(slash) = rest_trimmed.find('/') {
            // Implicit directory entry.
            let dir_name = &rest_trimmed[..slash];
            if dir_name.is_empty() {
                continue;
            }
            let inner_path = format!("{}{}", prefix, dir_name);
            if !seen.insert(inner_path.clone()) {
                continue;
            }
            entries.push(FileEntry::new(
                next_id,
                dir_name.to_string(),
                inner_path,
                None,
                EntryKind::Directory,
                0,
                0,
                0,
                "",
                0,
            ));
            next_id += 1;
        } else {
            let inner_path = format!("{}{}", prefix, rest_trimmed);
            if !seen.insert(inner_path.clone()) {
                continue;
            }
            let extension = Path::new(rest_trimmed)
                .extension()
                .and_then(|ext| ext.to_str())
                .unwrap_or("")
                .to_string();
            let modified = entry
                .last_modified()
                .map(zip_datetime_to_timestamp)
                .unwrap_or(0);
            entries.push(FileEntry::new(
                next_id,
                rest_trimmed.to_string(),
                inner_path,
                None,
                if entry_is_dir { EntryKind::Directory } else { EntryKind::File },
                if entry_is_dir { 0 } else { entry.size() },
                modified,
                0,
                if entry_is_dir { String::new() } else { extension },
                0,
            ));
            next_id += 1;
        }
    }

    entries.sort_by_cached_key(|entry| (!entry.is_dir(), entry.name.to_lowercase()));
    Ok(entries)
}

fn zip_datetime_to_timestamp(dt: zip::DateTime) -> i64 {
    let year = dt.year() as i64;
    let month = dt.month() as i64;
    let day = dt.day() as i64;
    let adjusted_year = if month <= 2 { year - 1 } else { year };
    let era = if adjusted_year >= 0 { adjusted_year } else { adjusted_year - 399 } / 400;
    let year_of_era = adjusted_year - era * 400;
    let month_prime = (month + 9) % 12;
    let day_of_year = (153 * month_prime + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    let days = era * 146097 + day_of_era - 719468;
    days * 86_400 + dt.hour() as i64 * 3_600 + dt.minute() as i64 * 60 + dt.second() as i64
}

/// Default extraction folder: a sibling folder with the same name as the archive.
pub fn default_extract_dir(archive_path: &Path) -> PathBuf {
    let parent = archive_path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .map(|parent| parent.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));
    let folder_name = archive_path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.is_empty())
        .unwrap_or("archive");
    parent.join(folder_name)
}

/// Extract archive entries into `destination`.
/// If `inner_scope` is given, only that entry (file or directory subtree) is extracted.
pub fn extract_zip(
    archive_path: &Path,
    inner_scope: Option<&str>,
    destination: &Path,
) -> Result<usize, String> {
    let file = File::open(archive_path)
        .map_err(|err| format!("Could not open {}: {}", archive_path.display(), err))?;
    let mut archive = ZipArchive::new(file)
        .map_err(|err| format!("Invalid ZIP archive {}: {}", archive_path.display(), err))?;

    let scope = inner_scope
        .map(normalize_inner)
        .filter(|scope| !scope.is_empty());

    fs::create_dir_all(destination)
        .map_err(|err| format!("Could not create {}: {}", destination.display(), err))?;

    let mut extracted = 0usize;
    let mut errors: Vec<String> = Vec::new();

    for index in 0..archive.len() {
        let mut entry = match archive.by_index(index) {
            Ok(entry) => entry,
            Err(err) => {
                errors.push(format!("entry {}: {}", index, err));
                continue;
            }
        };

        let raw_name = entry.name().replace('\\', "/");
        let normalized = raw_name.trim_start_matches("./").to_string();
        if let Some(scope) = &scope {
            let matches_scope = normalized == *scope
                || normalized
                    .strip_prefix(scope)
                    .is_some_and(|rest| rest.starts_with('/'));
            if !matches_scope {
                continue;
            }
        }

        let Some(enclosed) = entry.enclosed_name() else {
            errors.push(format!("Unsafe entry name skipped: {}", entry.name()));
            continue;
        };

        let relative_path = enclosed;
        if relative_path.as_os_str().is_empty() {
            continue;
        }

        let out_path = destination.join(&relative_path);
        if entry.is_dir() || raw_name.ends_with('/') {
            if let Err(err) = fs::create_dir_all(&out_path) {
                errors.push(format!("{}: {}", out_path.display(), err));
            }
            continue;
        }

        if let Some(parent) = out_path.parent() {
            if let Err(err) = fs::create_dir_all(parent) {
                errors.push(format!("{}: {}", parent.display(), err));
                continue;
            }
        }

        match File::create(&out_path).and_then(|mut out| io::copy(&mut entry, &mut out)) {
            Ok(_) => extracted += 1,
            Err(err) => errors.push(format!("{}: {}", out_path.display(), err)),
        }
    }

    if extracted == 0 && !errors.is_empty() {
        Err(errors.join("; "))
    } else {
        Ok(extracted)
    }
}

/// Extract a single entry from a ZIP archive to a temporary file and return its path.
pub fn extract_zip_entry_to_temp(archive_path: &Path, inner_path: &str) -> Result<PathBuf, String> {
    let file = File::open(archive_path)
        .map_err(|err| format!("Could not open {}: {}", archive_path.display(), err))?;
    let mut archive = ZipArchive::new(file)
        .map_err(|err| format!("Invalid ZIP archive {}: {}", archive_path.display(), err))?;
    let archive_name = archive_path
        .file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or("archive")
        .to_string();
    let safe_inner = inner_path
        .replace('\\', "/")
        .split('/')
        .filter(|part| !part.is_empty() && *part != "." && *part != "..")
        .collect::<Vec<_>>()
        .join("/");
    let dest = std::env::temp_dir()
        .join("finder_zip_open")
        .join(archive_name)
        .join(safe_inner);
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| format!("Could not create temp folder: {}", err))?;
    }
    let mut out = File::create(&dest)
        .map_err(|err| format!("Could not create {}: {}", dest.display(), err))?;

    let mut entry = archive
        .by_name(inner_path)
        .map_err(|err| format!("Could not find {} in archive: {}", inner_path, err))?;
    if entry.is_dir() {
        return Err("Cannot open a directory as a file".to_string());
    }
    io::copy(&mut entry, &mut out)
        .map_err(|err| format!("Could not extract {}: {}", inner_path, err))?;
    Ok(dest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    fn make_test_zip(path: &Path) {
        let file = File::create(path).unwrap();
        let mut writer = ZipWriter::new(file);
        let options = SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        writer.start_file("hello.txt", options).unwrap();
        writer.write_all(b"hello world").unwrap();
        writer.start_file("folder/inside.txt", options).unwrap();
        writer.write_all(b"inside").unwrap();
        writer.finish().unwrap();
    }

    #[test]
    fn lists_and_extracts_zip_entries() {
        let base = std::env::temp_dir().join("finder_zip_test");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        let zip_path = base.join("sample.zip");
        make_test_zip(&zip_path);

        let root_entries = read_zip_directory(&zip_path, "").unwrap();
        let names: Vec<&str> = root_entries.iter().map(|entry| entry.name.as_str()).collect();
        assert!(names.contains(&"hello.txt"));
        assert!(names.contains(&"folder"));

        let folder_entries = read_zip_directory(&zip_path, "folder").unwrap();
        assert_eq!(folder_entries.len(), 1);
        assert_eq!(folder_entries[0].name, "inside.txt");

        let dest = default_extract_dir(&zip_path);
        assert_eq!(dest, base.join("sample"));
        let count = extract_zip(&zip_path, None, &dest).unwrap();
        assert_eq!(count, 2);
        assert_eq!(fs::read_to_string(dest.join("hello.txt")).unwrap(), "hello world");
        assert_eq!(
            fs::read_to_string(dest.join("folder").join("inside.txt")).unwrap(),
            "inside"
        );

        let _ = fs::remove_dir_all(&base);
    }
}
