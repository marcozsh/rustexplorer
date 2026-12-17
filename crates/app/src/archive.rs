//! ZIP archive browsing and extraction helpers.

use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use rustexplorer_common::{EntryKind, FileEntry};
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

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
                "zip"
                    | "zipx"
                    | "rar"
                    | "7z"
                    | "tar"
                    | "gz"
                    | "tgz"
                    | "bz2"
                    | "tbz2"
                    | "xz"
                    | "txz"
                    | "zst"
                    | "lz4"
                    | "cab"
                    | "iso"
                    | "arj"
                    | "lzh"
                    | "lzma"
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
        let Some(winrar) = find_winrar() else {
            return Ok(false);
        };
        let mut child = std::process::Command::new(winrar)
            .current_dir(&parent)
            .args(["x", "-ad", &archive_string])
            .spawn()?;
        let _ = child.wait();
        Ok(true)
    };
    let launch_7zip = || -> std::io::Result<bool> {
        let Some(seven_zip) = find_7zip_gui() else {
            return Ok(false);
        };
        let _ = fs::create_dir_all(&destination);
        let output_arg = format!("-o{}", destination.display());
        let mut child = std::process::Command::new(seven_zip)
            .args(["x", &archive_string, &output_arg])
            .spawn()?;
        let _ = child.wait();
        Ok(true)
    };

    if prefer_winrar_first {
        if launch_winrar()? {
            return Ok(Some(destination));
        }
        if launch_7zip()? {
            return Ok(Some(destination));
        }
    } else {
        if launch_7zip()? {
            return Ok(Some(destination));
        }
        if launch_winrar()? {
            return Ok(Some(destination));
        }
    }

    open::that_detached(archive_string)?;
    Ok(None)
}

/// Archive formats that can be created by RustExplorer on this system.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompressFormat {
    Zip,
    SevenZ,
    Rar,
    Tar,
    TarGz,
}

impl CompressFormat {
    pub fn label(self) -> &'static str {
        match self {
            CompressFormat::Zip => "ZIP",
            CompressFormat::SevenZ => "7Z",
            CompressFormat::Rar => "RAR",
            CompressFormat::Tar => "TAR",
            CompressFormat::TarGz => "TAR.GZ",
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            CompressFormat::Zip => "zip",
            CompressFormat::SevenZ => "7z",
            CompressFormat::Rar => "rar",
            CompressFormat::Tar => "tar",
            CompressFormat::TarGz => "tar.gz",
        }
    }
}

/// Thread-safe progress state shared between a compression worker and the UI.
/// `percent == None` means indeterminate (animated progress bar).
pub struct CompressProgress {
    value: AtomicU32,
}

impl CompressProgress {
    const INDETERMINATE: u32 = u32::MAX;

    pub fn new() -> Self {
        Self {
            value: AtomicU32::new(Self::INDETERMINATE),
        }
    }

    pub fn indeterminate(&self) {
        self.value.store(Self::INDETERMINATE, Ordering::Relaxed);
    }

    pub fn set_percent(&self, fraction: f32) {
        let scaled = (fraction.clamp(0.0, 1.0) * 1000.0).round() as u32;
        self.value.store(scaled.min(1000), Ordering::Relaxed);
    }

    pub fn percent(&self) -> Option<f32> {
        let value = self.value.load(Ordering::Relaxed);
        if value == Self::INDETERMINATE {
            None
        } else {
            Some(value as f32 / 1000.0)
        }
    }
}

impl Default for CompressProgress {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(target_os = "windows")]
fn hide_console(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x08000000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(target_os = "windows"))]
fn hide_console(_command: &mut Command) {}

fn find_in_path(exe_name: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(exe_name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn find_7zip_cli() -> Option<PathBuf> {
    find_in_program_files("7-Zip", "7z.exe")
        .or_else(|| find_in_program_files("7-Zip", "7za.exe"))
        .or_else(|| find_in_path("7z.exe"))
        .or_else(|| find_in_path("7za.exe"))
}

fn find_rar_cli() -> Option<PathBuf> {
    find_in_program_files("WinRAR", "Rar.exe")
        .or_else(|| find_in_path("Rar.exe"))
        .or_else(|| find_in_path("rar.exe"))
}

fn find_tar_cli() -> Option<PathBuf> {
    if let Some(system_root) = std::env::var_os("SystemRoot") {
        let candidate = PathBuf::from(system_root).join("System32").join("tar.exe");
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    find_in_path("tar.exe")
}

fn detect_compress_formats() -> Vec<CompressFormat> {
    let mut formats = vec![CompressFormat::Zip];
    if find_7zip_cli().is_some() {
        formats.push(CompressFormat::SevenZ);
    }
    if find_rar_cli().is_some() {
        formats.push(CompressFormat::Rar);
    }
    if find_tar_cli().is_some() {
        formats.push(CompressFormat::Tar);
        formats.push(CompressFormat::TarGz);
    }
    formats
}

/// Formats available on this system, validated from installed tools:
/// ZIP is built-in; 7Z requires 7-Zip; RAR requires WinRAR (Rar.exe); TAR and
/// TAR.GZ require Windows `tar.exe` (or tar in PATH).
pub fn available_compress_formats() -> Vec<CompressFormat> {
    static CACHE: std::sync::OnceLock<Vec<CompressFormat>> = std::sync::OnceLock::new();
    CACHE.get_or_init(detect_compress_formats).clone()
}

fn clean_archive_stem(stem: &str) -> String {
    let cleaned = stem
        .trim()
        .trim_end_matches([' ', '.'])
        .replace(['/', '\\'], "_");
    if cleaned.is_empty() || cleaned == "." || cleaned == ".." {
        "Archive".to_string()
    } else {
        cleaned
    }
}

fn archive_stem(sources: &[PathBuf], parent: &Path) -> String {
    if sources.len() == 1 {
        let source = &sources[0];
        if source.is_dir() {
            source
                .file_name()
                .and_then(|name| name.to_str())
                .map(clean_archive_stem)
                .unwrap_or_else(|| "Archive".to_string())
        } else {
            source
                .file_stem()
                .and_then(|name| name.to_str())
                .filter(|stem| !stem.is_empty())
                .map(clean_archive_stem)
                .unwrap_or_else(|| "Archive".to_string())
        }
    } else {
        parent
            .file_name()
            .and_then(|name| name.to_str())
            .map(clean_archive_stem)
            .unwrap_or_else(|| "Archive".to_string())
    }
}

fn unique_archive_path(parent: &Path, stem: &str, extension: &str) -> PathBuf {
    let mut attempt = 1u32;
    loop {
        let name = if attempt == 1 {
            format!("{}.{}", stem, extension)
        } else {
            format!("{} ({}).{}", stem, attempt, extension)
        };
        let candidate = parent.join(name);
        if !candidate.exists() {
            return candidate;
        }
        attempt += 1;
    }
}

fn add_zip_path(
    writer: &mut ZipWriter<File>,
    path: &Path,
    archive_name: &str,
    options: SimpleFileOptions,
    progress: &CompressProgress,
    bytes_done: &mut u64,
    total_bytes: u64,
) -> Result<(), String> {
    let metadata = fs::symlink_metadata(path)
        .map_err(|error| format!("Could not inspect {}: {}", path.display(), error))?;
    if metadata.is_dir() {
        let dir_name = format!("{}/", archive_name.trim_end_matches('/'));
        writer
            .add_directory(dir_name, options)
            .map_err(|error| format!("Could not add folder {}: {}", archive_name, error))?;
        let mut children: Vec<(String, PathBuf)> = fs::read_dir(path)
            .map_err(|error| format!("Could not read {}: {}", path.display(), error))?
            .filter_map(|entry| entry.ok())
            .map(|entry| {
                (
                    entry.file_name().to_string_lossy().to_string(),
                    entry.path(),
                )
            })
            .collect();
        children.sort_by_key(|(name, _)| name.to_lowercase());
        for (child_name, child_path) in children {
            let child_archive = format!("{}/{}", archive_name.trim_end_matches('/'), child_name);
            add_zip_path(
                writer,
                &child_path,
                &child_archive,
                options,
                progress,
                bytes_done,
                total_bytes,
            )?;
        }
    } else if metadata.is_file() {
        writer
            .start_file(archive_name.to_string(), options)
            .map_err(|error| format!("Could not add {}: {}", archive_name, error))?;
        let mut input = File::open(path)
            .map_err(|error| format!("Could not open {}: {}", path.display(), error))?;
        let mut buffer = vec![0u8; 256 * 1024];
        loop {
            let read = input
                .read(&mut buffer)
                .map_err(|error| format!("Could not read {}: {}", path.display(), error))?;
            if read == 0 {
                break;
            }
            writer
                .write_all(&buffer[..read])
                .map_err(|error| format!("Could not write {}: {}", archive_name, error))?;
            *bytes_done = bytes_done.saturating_add(read as u64);
            if total_bytes > 0 {
                progress.set_percent(*bytes_done as f32 / total_bytes as f32);
            }
        }
    }
    Ok(())
}

fn total_source_bytes(sources: &[PathBuf]) -> u64 {
    fn walk(path: &Path) -> u64 {
        let Ok(metadata) = fs::symlink_metadata(path) else {
            return 0;
        };
        if metadata.is_file() {
            metadata.len()
        } else if metadata.is_dir() {
            fs::read_dir(path)
                .map(|entries| {
                    entries
                        .filter_map(|entry| entry.ok())
                        .map(|entry| walk(&entry.path()))
                        .sum()
                })
                .unwrap_or(0)
        } else {
            0
        }
    }
    sources.iter().map(|source| walk(source)).sum()
}

fn compress_zip(
    sources: &[PathBuf],
    archive_path: &Path,
    progress: &CompressProgress,
) -> Result<(), String> {
    let total_bytes = total_source_bytes(sources);
    if total_bytes > 0 {
        progress.set_percent(0.0);
    } else {
        progress.indeterminate();
    }
    let mut bytes_done = 0u64;
    let file = File::create(archive_path)
        .map_err(|error| format!("Could not create {}: {}", archive_path.display(), error))?;
    let mut writer = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for source in sources {
        let root_name = source
            .file_name()
            .map(|name| name.to_string_lossy().replace('\\', "/"))
            .filter(|name| !name.is_empty())
            .ok_or_else(|| format!("Invalid source name: {}", source.display()))?;
        add_zip_path(
            &mut writer,
            source,
            &root_name,
            options,
            progress,
            &mut bytes_done,
            total_bytes,
        )?;
    }
    writer
        .finish()
        .map_err(|error| format!("Could not finalize ZIP: {}", error))?;
    progress.set_percent(1.0);
    Ok(())
}

fn relative_arg(source: &Path, parent: &Path) -> PathBuf {
    source
        .strip_prefix(parent)
        .map(|path| path.to_path_buf())
        .unwrap_or_else(|_| source.to_path_buf())
}

fn parse_percentages(chunk: &str, pending: &mut String, progress: &CompressProgress) {
    pending.push_str(chunk);
    while let Some(position) = pending.find('%') {
        let prefix = pending[..position].to_string();
        let digits_start = prefix
            .rfind(|ch: char| !ch.is_ascii_digit())
            .map(|index| index + 1)
            .unwrap_or(0);
        if digits_start < prefix.len() {
            if let Ok(value) = prefix[digits_start..].parse::<u32>() {
                if value <= 100 {
                    progress.set_percent(value as f32 / 100.0);
                }
            }
        }
        *pending = pending[position + 1..].to_string();
    }
    if pending.len() > 64 {
        let keep_from = pending.len() - 32;
        if pending.is_char_boundary(keep_from) {
            pending.drain(..keep_from);
        }
    }
}

fn run_external_command(
    mut command: Command,
    program: &str,
    track_percent: bool,
    progress: &Arc<CompressProgress>,
) -> Result<(), String> {
    hide_console(&mut command);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command
        .spawn()
        .map_err(|error| format!("Could not run {}: {}", program, error))?;
    let stdout_pipe = child.stdout.take();
    let stderr_pipe = child.stderr.take();
    let progress_thread = Arc::clone(progress);
    let stdout_thread = std::thread::spawn(move || {
        let mut captured = Vec::new();
        let Some(mut reader) = stdout_pipe else {
            return captured;
        };
        let mut buffer = [0u8; 4096];
        let mut pending = String::new();
        loop {
            match reader.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(read) => {
                    if captured.len() < 4096 {
                        let take = read.min(4096 - captured.len());
                        captured.extend_from_slice(&buffer[..take]);
                    }
                    if track_percent {
                        let text = String::from_utf8_lossy(&buffer[..read]);
                        parse_percentages(&text, &mut pending, &progress_thread);
                    }
                }
            }
        }
        captured
    });
    let stderr_thread = std::thread::spawn(move || {
        let mut captured = Vec::new();
        if let Some(mut reader) = stderr_pipe {
            let mut buffer = [0u8; 4096];
            loop {
                match reader.read(&mut buffer) {
                    Ok(0) | Err(_) => break,
                    Ok(read) => {
                        if captured.len() < 8192 {
                            let take = read.min(8192 - captured.len());
                            captured.extend_from_slice(&buffer[..take]);
                        }
                    }
                }
            }
        }
        captured
    });
    let status = child.wait();
    let stdout_bytes = stdout_thread.join().unwrap_or_default();
    let stderr_bytes = stderr_thread.join().unwrap_or_default();
    let status = status.map_err(|error| format!("Could not wait for {}: {}", program, error))?;
    if status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&stderr_bytes);
        let stdout = String::from_utf8_lossy(&stdout_bytes);
        let detail = if !stderr.trim().is_empty() {
            stderr.trim().to_string()
        } else {
            stdout.trim().to_string()
        };
        if detail.is_empty() {
            Err(format!(
                "{} failed with exit code {:?}",
                program,
                status.code()
            ))
        } else {
            let short: String = detail.chars().take(300).collect();
            Err(format!("{} failed: {}", program, short))
        }
    }
}

fn compress_7zip(
    sources: &[PathBuf],
    parent: &Path,
    archive_path: &Path,
    progress: &Arc<CompressProgress>,
) -> Result<(), String> {
    let seven_zip = find_7zip_cli().ok_or_else(|| "7-Zip is not installed".to_string())?;
    let archive_name = archive_path
        .file_name()
        .ok_or_else(|| "Invalid archive path".to_string())?;
    let mut command = Command::new(seven_zip);
    command
        .current_dir(parent)
        .arg("a")
        .arg("-y")
        .arg("-t7z")
        .arg("-bso0")
        .arg("-bsp1")
        .arg(archive_name);
    for source in sources {
        command.arg(relative_arg(source, parent));
    }
    run_external_command(command, "7-Zip", true, progress)
}

fn compress_rar(
    sources: &[PathBuf],
    parent: &Path,
    archive_path: &Path,
    progress: &Arc<CompressProgress>,
) -> Result<(), String> {
    let rar = find_rar_cli().ok_or_else(|| "WinRAR is not installed".to_string())?;
    let archive_name = archive_path
        .file_name()
        .ok_or_else(|| "Invalid archive path".to_string())?;
    let mut command = Command::new(rar);
    command
        .current_dir(parent)
        .arg("a")
        .arg("-r")
        .arg("-y")
        .arg("-idq")
        .arg(archive_name);
    for source in sources {
        command.arg(relative_arg(source, parent));
    }
    run_external_command(command, "WinRAR", false, progress)
}

fn compress_tar(
    sources: &[PathBuf],
    parent: &Path,
    archive_path: &Path,
    gzip: bool,
    progress: &Arc<CompressProgress>,
) -> Result<(), String> {
    let tar = find_tar_cli().ok_or_else(|| "tar.exe is not available".to_string())?;
    let archive_name = archive_path
        .file_name()
        .ok_or_else(|| "Invalid archive path".to_string())?;
    let mut command = Command::new(tar);
    command
        .current_dir(parent)
        .arg(if gzip { "-czf" } else { "-cf" })
        .arg(archive_name)
        .arg("--");
    for source in sources {
        command.arg(relative_arg(source, parent));
    }
    run_external_command(command, "tar", false, progress)
}

/// Create an archive of `sources` inside `destination_dir`, reporting progress
/// (indeterminate for tools that do not expose a reliable percentage).
pub fn compress_paths_with_progress(
    sources: &[PathBuf],
    destination_dir: &Path,
    format: CompressFormat,
    progress: &Arc<CompressProgress>,
) -> Result<PathBuf, String> {
    if sources.is_empty() {
        return Err("No items selected to compress".to_string());
    }
    if !destination_dir.is_dir() {
        return Err(format!(
            "Destination folder is not available: {}",
            destination_dir.display()
        ));
    }
    for source in sources {
        if !source.exists() {
            return Err(format!("Source no longer exists: {}", source.display()));
        }
    }
    progress.indeterminate();
    let stem = archive_stem(sources, destination_dir);
    let archive_path = unique_archive_path(destination_dir, &stem, format.extension());
    let result = match format {
        CompressFormat::Zip => compress_zip(sources, &archive_path, progress),
        CompressFormat::SevenZ => compress_7zip(sources, destination_dir, &archive_path, progress),
        CompressFormat::Rar => compress_rar(sources, destination_dir, &archive_path, progress),
        CompressFormat::Tar => {
            compress_tar(sources, destination_dir, &archive_path, false, progress)
        }
        CompressFormat::TarGz => {
            compress_tar(sources, destination_dir, &archive_path, true, progress)
        }
    };
    if let Err(error) = result {
        let _ = fs::remove_file(&archive_path);
        return Err(error);
    }
    progress.set_percent(1.0);
    Ok(archive_path)
}

fn normalize_inner(inner_dir: &str) -> String {
    inner_dir.replace('\\', "/").trim_matches('/').to_string()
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
        let Ok(entry) = archive.by_index(index) else {
            continue;
        };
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
                if entry_is_dir {
                    EntryKind::Directory
                } else {
                    EntryKind::File
                },
                if entry_is_dir { 0 } else { entry.size() },
                modified,
                0,
                if entry_is_dir {
                    String::new()
                } else {
                    extension
                },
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
    let era = if adjusted_year >= 0 {
        adjusted_year
    } else {
        adjusted_year - 399
    } / 400;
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
        let options =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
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
        let names: Vec<&str> = root_entries
            .iter()
            .map(|entry| entry.name.as_str())
            .collect();
        assert!(names.contains(&"hello.txt"));
        assert!(names.contains(&"folder"));

        let folder_entries = read_zip_directory(&zip_path, "folder").unwrap();
        assert_eq!(folder_entries.len(), 1);
        assert_eq!(folder_entries[0].name, "inside.txt");

        let dest = default_extract_dir(&zip_path);
        assert_eq!(dest, base.join("sample"));
        let count = extract_zip(&zip_path, None, &dest).unwrap();
        assert_eq!(count, 2);
        assert_eq!(
            fs::read_to_string(dest.join("hello.txt")).unwrap(),
            "hello world"
        );
        assert_eq!(
            fs::read_to_string(dest.join("folder").join("inside.txt")).unwrap(),
            "inside"
        );

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn compresses_paths_with_available_formats() {
        let formats = available_compress_formats();
        assert!(formats.contains(&CompressFormat::Zip));

        let base = std::env::temp_dir().join("finder_compress_test");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join("sub")).unwrap();
        fs::write(base.join("hello.txt"), b"hello compress").unwrap();
        fs::write(base.join("sub").join("inner.txt"), b"inside").unwrap();
        let sources = vec![base.join("hello.txt"), base.join("sub")];

        for format in formats {
            let progress = Arc::new(CompressProgress::new());
            let archive = compress_paths_with_progress(&sources, &base, format, &progress)
                .unwrap_or_else(|error| panic!("{:?} failed: {}", format, error));
            assert!(
                progress.percent().is_some(),
                "{:?} progress missing",
                format
            );
            let metadata = fs::metadata(&archive)
                .unwrap_or_else(|error| panic!("{:?} archive missing: {}", format, error));
            assert!(metadata.len() > 0, "{:?} archive is empty", format);
        }

        let zip_path = {
            let progress = Arc::new(CompressProgress::new());
            compress_paths_with_progress(&sources, &base, CompressFormat::Zip, &progress).unwrap()
        };
        let names: Vec<String> = read_zip_directory(&zip_path, "")
            .unwrap()
            .into_iter()
            .map(|entry| entry.name)
            .collect();
        assert!(names.contains(&"hello.txt".to_string()));
        assert!(names.contains(&"sub".to_string()));

        let _ = fs::remove_dir_all(&base);
    }
}
