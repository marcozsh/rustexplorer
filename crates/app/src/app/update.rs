//! GitHub Releases update checker and self-updater.
//!
//! - Checks `releases/latest` at most once every 24 hours (persisted in
//!   `%LOCALAPPDATA%\RustExplorer\update.json`), plus manual checks from Settings.
//! - Detects whether this copy is installed (`installed.flag` written by the
//!   installer or the default per-user install directory) or portable, and picks
//!   the matching release asset (`RustExplorer-Setup.exe` vs `rustexplorer.exe`).
//! - Installed: downloads the setup and launches it.
//! - Portable: downloads next to the executable, then a copied helper process
//!   waits for this process to exit, replaces the `.exe` and relaunches it.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::{Local, TimeZone};
use serde::{Deserialize, Serialize};

use super::*;

pub(crate) const UPDATE_CHECK_INTERVAL_SECS: i64 = 24 * 60 * 60;
const UPDATE_API_URL: &str = "https://api.github.com/repos/marcozsh/rustexplorer/releases/latest";
const UPDATE_USER_AGENT: &str = "RustExplorer";
const UPDATE_CHECK_TIMEOUT_MS: i32 = 8_000;
const UPDATE_DOWNLOAD_TIMEOUT_MS: i32 = 20_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AppMode {
    Portable,
    Installed,
}

impl AppMode {
    pub(crate) fn label_key(self) -> Key {
        match self {
            AppMode::Portable => Key::UpdateModePortable,
            AppMode::Installed => Key::UpdateModeInstalled,
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) enum UpdateError {
    Check(String),
    Download(String),
    NoAsset,
    Launch(String),
}

impl UpdateError {
    pub(crate) fn message(&self) -> String {
        match self {
            UpdateError::Check(error) => tf(Key::UpdateCheckFailed, &[error]),
            UpdateError::Download(error) => tf(Key::UpdateDownloadFailed, &[error]),
            UpdateError::NoAsset => tr(Key::UpdateNoAsset).to_string(),
            UpdateError::Launch(error) => tf(Key::UpdateLaunchFailed, &[error]),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub(crate) struct UpdateAsset {
    #[serde(default)]
    pub(crate) name: String,
    pub(crate) url: String,
    #[serde(default)]
    pub(crate) size: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub(crate) struct UpdateRelease {
    pub(crate) tag: String,
    pub(crate) version: String,
    #[serde(default)]
    pub(crate) html_url: String,
    #[serde(default)]
    pub(crate) body: String,
    #[serde(default)]
    pub(crate) published_at: String,
    #[serde(default)]
    pub(crate) portable: Option<UpdateAsset>,
    #[serde(default)]
    pub(crate) installer: Option<UpdateAsset>,
    #[serde(default)]
    pub(crate) checksums_url: Option<String>,
}

impl UpdateRelease {
    pub(crate) fn asset_for(&self, mode: AppMode) -> Option<&UpdateAsset> {
        match mode {
            AppMode::Portable => self.portable.as_ref(),
            AppMode::Installed => self.installer.as_ref(),
        }
    }
}

/// Persisted result of the last GitHub Releases check. Keeping the latest
/// release in the cache lets the sidebar show an available update even when
/// the app is reopened before the next 24-hour check is due.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub(crate) struct UpdateCache {
    #[serde(default)]
    pub(crate) last_checked: i64,
    #[serde(default)]
    pub(crate) latest: Option<UpdateRelease>,
}

pub(crate) fn current_version() -> &'static str {
    option_env!("RUSTEXPLORER_VERSION").unwrap_or(env!("CARGO_PKG_VERSION"))
}

pub(crate) fn now_unix() -> i64 {
    chrono::Utc::now().timestamp()
}

pub(crate) fn is_update_check_due(last_checked: i64, now: i64) -> bool {
    if last_checked <= 0 {
        return true;
    }
    if last_checked > now + 300 {
        // Clock moved backwards noticeably; don't wait indefinitely.
        return true;
    }
    now.saturating_sub(last_checked) >= UPDATE_CHECK_INTERVAL_SECS
}

pub(crate) fn update_cache_path() -> PathBuf {
    app_data_dir().join("update.json")
}

pub(crate) fn load_update_cache() -> UpdateCache {
    std::fs::read_to_string(update_cache_path())
        .ok()
        .and_then(|content| serde_json::from_str(&content).ok())
        .unwrap_or_default()
}

pub(crate) fn save_update_cache(cache: &UpdateCache) {
    if let Ok(content) = serde_json::to_string_pretty(cache) {
        let _ = std::fs::write(update_cache_path(), content);
    }
}

pub(crate) fn format_last_checked(ts: i64) -> String {
    if ts <= 0 {
        return "-".to_string();
    }
    Local
        .timestamp_opt(ts, 0)
        .single()
        .map(|dt| dt.format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_else(|| "-".to_string())
}

/// Map a GitHub release tag to a display/comparable version:
/// `release-8` -> `1.8.0`, `release-10` -> `2.0.0` (same scheme as the
/// installer workflow), other tags like `v2.0.0` drop their leading `v`.
pub(crate) fn tag_to_version(tag: &str) -> String {
    if let Some(rest) = tag.strip_prefix("release-") {
        if let Ok(number) = rest.parse::<u64>() {
            return if number >= 10 {
                format!("2.{}.0", number - 10)
            } else {
                format!("1.{}.0", number)
            };
        }
    }
    tag.trim_start_matches(|c| c == 'v' || c == 'V').to_string()
}

fn parse_version(input: &str) -> Option<(u64, u64, u64)> {
    let input = input.trim();
    let normalized = tag_to_version(input);
    let core = normalized.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch))
}

pub(crate) fn is_newer_version(latest: &str, current: &str) -> bool {
    match (parse_version(latest), parse_version(current)) {
        (Some(latest), Some(current)) => latest > current,
        _ => false,
    }
}

/// Parse the JSON returned by GitHub's `releases/latest` API.
pub(crate) fn parse_release_json(text: &str) -> Result<UpdateRelease, String> {
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|error| format!("invalid JSON: {}", error))?;
    if value.get("draft").and_then(|v| v.as_bool()) == Some(true) {
        return Err("latest release is a draft".to_string());
    }
    if value.get("prerelease").and_then(|v| v.as_bool()) == Some(true) {
        return Err("latest release is a prerelease".to_string());
    }
    let tag = value
        .get("tag_name")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "missing tag_name".to_string())?
        .to_string();
    let version = tag_to_version(&tag);
    if parse_version(&version).is_none() {
        return Err(format!("unrecognized release tag: {}", tag));
    }
    let html_url = value
        .get("html_url")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let body = value
        .get("body")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let published_at = value
        .get("published_at")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let mut portable = None;
    let mut installer = None;
    let mut checksums_url = None;
    if let Some(assets) = value.get("assets").and_then(|v| v.as_array()) {
        for asset in assets {
            let Some(name) = asset.get("name").and_then(|v| v.as_str()) else {
                continue;
            };
            let Some(url) = asset.get("browser_download_url").and_then(|v| v.as_str()) else {
                continue;
            };
            let size = asset.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
            let lower = name.to_ascii_lowercase();
            let info = UpdateAsset {
                name: name.to_string(),
                url: url.to_string(),
                size,
            };
            if lower == "rustexplorer.exe" || lower == "portable-rustexplorer.exe" {
                portable = Some(info);
            } else if lower == "rustexplorer-setup.exe" {
                installer = Some(info);
            } else if lower == "sha256sums.txt" {
                checksums_url = Some(url.to_string());
            }
        }
    }

    Ok(UpdateRelease {
        tag,
        version,
        html_url,
        body,
        published_at,
        portable,
        installer,
        checksums_url,
    })
}

fn normalize_path_key(path: &Path) -> String {
    path.to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_ascii_lowercase()
}

/// `installed.flag` is written by the Inno Setup installer; the default install
/// directory fallback also recognizes copies installed before the flag existed.
pub(crate) fn detect_app_mode_for_exe(exe: &Path) -> AppMode {
    if let Some(parent) = exe.parent() {
        if parent.join("installed.flag").is_file() {
            return AppMode::Installed;
        }
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            let default_dir = PathBuf::from(local).join("Programs").join("RustExplorer");
            if normalize_path_key(parent) == normalize_path_key(&default_dir) {
                return AppMode::Installed;
            }
        }
    }
    AppMode::Portable
}

pub(crate) fn current_app_mode() -> AppMode {
    std::env::current_exe()
        .ok()
        .map(|exe| detect_app_mode_for_exe(&exe))
        .unwrap_or(AppMode::Portable)
}

/// Where to save the downloaded update for the current install mode.
/// Portable updates are written next to the running `.exe` so the helper can
/// atomically rename them over the old executable on the same volume.
pub(crate) fn portable_download_path_for(exe: &Path) -> Result<PathBuf, String> {
    let parent = exe
        .parent()
        .ok_or_else(|| "executable has no parent directory".to_string())?;
    let name = exe
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "rustexplorer.exe".to_string());
    Ok(parent.join(format!("{}.download", name)))
}

pub(crate) fn update_download_path(mode: AppMode, tag: &str) -> Result<PathBuf, String> {
    match mode {
        AppMode::Installed => {
            let dir = std::env::temp_dir().join("RustExplorer").join("updates");
            std::fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
            let safe_tag: String = tag
                .chars()
                .map(|c| {
                    if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                        c
                    } else {
                        '_'
                    }
                })
                .collect();
            Ok(dir.join(format!("RustExplorer-Setup-{}.exe", safe_tag)))
        }
        AppMode::Portable => {
            let exe = std::env::current_exe().map_err(|error| error.to_string())?;
            portable_download_path_for(&exe)
        }
    }
}

pub(crate) fn fetch_latest_release() -> Result<UpdateRelease, String> {
    let mut body = Vec::new();
    let (status, _) = http_get(
        UPDATE_API_URL,
        "application/vnd.github+json",
        UPDATE_CHECK_TIMEOUT_MS,
        &mut |chunk| {
            if body.len() + chunk.len() > 2 * 1024 * 1024 {
                return Err("response too large".to_string());
            }
            body.extend_from_slice(chunk);
            Ok(())
        },
    )?;
    if status != 200 {
        return Err(format!("HTTP {}", status));
    }
    let text = String::from_utf8(body).map_err(|error| error.to_string())?;
    parse_release_json(&text)
}

pub(crate) fn download_update_asset(
    url: &str,
    destination: &Path,
    received: Arc<AtomicU64>,
) -> Result<(), String> {
    use std::io::Write;

    if let Some(parent) = destination.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let mut file = std::fs::File::create(destination).map_err(|error| error.to_string())?;
    let mut total_written = 0u64;
    let result = http_get(
        url,
        "application/octet-stream",
        UPDATE_DOWNLOAD_TIMEOUT_MS,
        &mut |chunk| {
            file.write_all(chunk).map_err(|error| error.to_string())?;
            total_written += chunk.len() as u64;
            received.store(total_written, Ordering::Relaxed);
            Ok(())
        },
    );
    match result {
        Ok((status, _)) if (200..300).contains(&status) => {
            let _ = file.flush();
            Ok(())
        }
        Ok((status, _)) => {
            drop(file);
            let _ = std::fs::remove_file(destination);
            Err(format!("HTTP {}", status))
        }
        Err(error) => {
            drop(file);
            let _ = std::fs::remove_file(destination);
            Err(error)
        }
    }
}

pub(crate) fn launch_installer(path: &Path) -> Result<(), String> {
    Command::new(path)
        .arg("/CLOSEAPPLICATIONS")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

/// Copy the current executable to a temporary helper and start it in
/// `--apply-update` mode. The helper waits for this process to exit, replaces
/// the executable at `target`, and relaunches it with the original arguments.
pub(crate) fn spawn_portable_updater(downloaded: &Path, target: &Path) -> Result<(), String> {
    let current = std::env::current_exe().map_err(|error| error.to_string())?;
    let helper_dir = std::env::temp_dir().join("RustExplorer").join("updater");
    std::fs::create_dir_all(&helper_dir).map_err(|error| error.to_string())?;
    let helper = helper_dir.join(format!("rustexplorer-updater-{}.exe", std::process::id()));
    let _ = std::fs::remove_file(&helper);
    std::fs::copy(&current, &helper).map_err(|error| error.to_string())?;
    let mut command = Command::new(&helper);
    command.arg("--apply-update");
    command.arg(downloaded);
    command.arg(target);
    for arg in std::env::args_os().skip(1) {
        command.arg(arg);
    }
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Ok(cwd) = std::env::current_dir() {
        command.current_dir(cwd);
    }
    command
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

pub(crate) fn cleanup_update_temp() {
    let helper_dir = std::env::temp_dir().join("RustExplorer").join("updater");
    if let Ok(entries) = std::fs::read_dir(&helper_dir) {
        for entry in entries.flatten() {
            let is_old = entry
                .metadata()
                .ok()
                .and_then(|meta| meta.modified().ok())
                .and_then(|modified| modified.elapsed().ok())
                .is_some_and(|age| age > Duration::from_secs(3600));
            if is_old {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }
}

/// Entry point for `--apply-update`; returns true when the process was only a
/// short-lived portable update helper.
pub(crate) fn maybe_run_updater_from_args() -> bool {
    let mut args = std::env::args_os().skip(1);
    let is_helper = args
        .next()
        .and_then(|arg| arg.to_str().map(|s| s == "--apply-update"))
        .unwrap_or(false);
    if !is_helper {
        return false;
    }
    let downloaded = match args.next() {
        Some(path) => PathBuf::from(path),
        None => return true,
    };
    let target = match args.next() {
        Some(path) => PathBuf::from(path),
        None => return true,
    };
    let relaunch_args: Vec<OsString> = args.collect();
    apply_update_and_relaunch(&downloaded, &target, &relaunch_args);
    true
}

pub(crate) fn apply_update_and_relaunch(
    downloaded: &Path,
    target: &Path,
    relaunch_args: &[OsString],
) {
    let started = Instant::now();
    let mut replaced = false;
    while started.elapsed() < Duration::from_secs(60) {
        if std::fs::rename(downloaded, target).is_ok() {
            replaced = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(120));
    }
    if !replaced {
        // Leave the old executable usable if replacement never succeeded.
        let _ = std::fs::remove_file(downloaded);
    }
    let mut command = Command::new(target);
    command.args(relaunch_args);
    if let Some(parent) = target.parent() {
        command.current_dir(parent);
    }
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let _ = command.spawn();
}

#[cfg(target_os = "windows")]
fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(target_os = "windows")]
fn http_error(step: &str) -> String {
    let code = unsafe { windows_sys::Win32::Foundation::GetLastError() };
    format!("{} (error {})", step, code)
}

#[cfg(target_os = "windows")]
struct ParsedHttpUrl {
    host: String,
    port: u16,
    path: String,
    secure: bool,
}

#[cfg(target_os = "windows")]
fn parse_http_url(url: &str) -> Result<ParsedHttpUrl, String> {
    let (secure, rest) = if let Some(rest) = url.strip_prefix("https://") {
        (true, rest)
    } else if let Some(rest) = url.strip_prefix("http://") {
        (false, rest)
    } else {
        return Err("unsupported URL".to_string());
    };
    let (authority, path) = match rest.find('/') {
        Some(index) => (&rest[..index], rest[index..].to_string()),
        None => (rest, "/".to_string()),
    };
    let (host, port) = if let Some((host, port)) = authority.rsplit_once(':') {
        let port = port
            .parse::<u16>()
            .map_err(|_| "invalid URL port".to_string())?;
        (host.to_string(), port)
    } else {
        (authority.to_string(), if secure { 443 } else { 80 })
    };
    if host.is_empty() {
        return Err("invalid URL host".to_string());
    }
    Ok(ParsedHttpUrl {
        host,
        port,
        path,
        secure,
    })
}

#[cfg(target_os = "windows")]
struct WinHttpHandle(*mut std::ffi::c_void);

#[cfg(target_os = "windows")]
impl Drop for WinHttpHandle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                windows_sys::Win32::Networking::WinHttp::WinHttpCloseHandle(self.0);
            }
        }
    }
}

/// Blocking HTTPS GET using WinHTTP (native Windows TLS, no extra crates).
#[cfg(target_os = "windows")]
fn http_get(
    url: &str,
    accept: &str,
    timeout_ms: i32,
    on_chunk: &mut dyn FnMut(&[u8]) -> Result<(), String>,
) -> Result<(u32, u64), String> {
    use std::ffi::c_void;
    use std::ptr;
    use windows_sys::Win32::Networking::WinHttp::{
        WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryDataAvailable,
        WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
        WinHttpSetOption, WinHttpSetTimeouts, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
        WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, WINHTTP_FLAG_SECURE, WINHTTP_OPTION_REDIRECT_POLICY,
        WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS, WINHTTP_QUERY_CONTENT_LENGTH,
        WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
    };

    let parsed = parse_http_url(url)?;
    let agent = wide(&format!("{}/{}", UPDATE_USER_AGENT, current_version()));
    let mut session_raw = unsafe {
        WinHttpOpen(
            agent.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            ptr::null(),
            ptr::null(),
            0,
        )
    };
    if session_raw.is_null() {
        session_raw = unsafe {
            WinHttpOpen(
                agent.as_ptr(),
                WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
                ptr::null(),
                ptr::null(),
                0,
            )
        };
    }
    if session_raw.is_null() {
        return Err(http_error("WinHttpOpen"));
    }
    let session = WinHttpHandle(session_raw);
    unsafe {
        WinHttpSetTimeouts(
            session.0,
            timeout_ms,
            timeout_ms,
            timeout_ms,
            timeout_ms.max(15_000),
        );
    }

    let host = wide(&parsed.host);
    let connect_raw = unsafe { WinHttpConnect(session.0, host.as_ptr(), parsed.port, 0) };
    if connect_raw.is_null() {
        return Err(http_error("WinHttpConnect"));
    }
    let connect = WinHttpHandle(connect_raw);

    let verb = wide("GET");
    let path = wide(&parsed.path);
    let flags = if parsed.secure {
        WINHTTP_FLAG_SECURE
    } else {
        0
    };
    let request_raw = unsafe {
        WinHttpOpenRequest(
            connect.0,
            verb.as_ptr(),
            path.as_ptr(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            flags,
        )
    };
    if request_raw.is_null() {
        return Err(http_error("WinHttpOpenRequest"));
    }
    let request = WinHttpHandle(request_raw);
    let redirect_policy: u32 = WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS;
    unsafe {
        WinHttpSetOption(
            request.0 as *const c_void,
            WINHTTP_OPTION_REDIRECT_POLICY,
            &redirect_policy as *const u32 as *const c_void,
            4,
        );
    }

    let headers = wide(&format!(
        "User-Agent: {}/{}\r\nAccept: {}\r\nX-GitHub-Api-Version: 2022-11-28\r\n",
        UPDATE_USER_AGENT,
        current_version(),
        accept
    ));
    if unsafe { WinHttpSendRequest(request.0, headers.as_ptr(), u32::MAX, ptr::null(), 0, 0, 0) }
        == 0
    {
        return Err(http_error("WinHttpSendRequest"));
    }
    if unsafe { WinHttpReceiveResponse(request.0, ptr::null_mut()) } == 0 {
        return Err(http_error("WinHttpReceiveResponse"));
    }

    let mut status: u32 = 0;
    let mut status_len = std::mem::size_of::<u32>() as u32;
    if unsafe {
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            ptr::null(),
            &mut status as *mut u32 as *mut c_void,
            &mut status_len,
            ptr::null_mut(),
        )
    } == 0
    {
        return Err(http_error("WinHttpQueryHeaders(status)"));
    }

    let mut content_length: u32 = 0;
    let mut content_length_len = std::mem::size_of::<u32>() as u32;
    let has_content_length = unsafe {
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_CONTENT_LENGTH | WINHTTP_QUERY_FLAG_NUMBER,
            ptr::null(),
            &mut content_length as *mut u32 as *mut c_void,
            &mut content_length_len,
            ptr::null_mut(),
        )
    } != 0;
    let content_length = if has_content_length {
        content_length as u64
    } else {
        0
    };

    if !(200..300).contains(&status) {
        return Ok((status, content_length));
    }

    let mut buffer = vec![0u8; 32 * 1024];
    loop {
        let mut available: u32 = 0;
        if unsafe { WinHttpQueryDataAvailable(request.0, &mut available) } == 0 {
            return Err(http_error("WinHttpQueryDataAvailable"));
        }
        if available == 0 {
            break;
        }
        let to_read = available.min(buffer.len() as u32);
        let mut read: u32 = 0;
        if unsafe {
            WinHttpReadData(
                request.0,
                buffer.as_mut_ptr() as *mut c_void,
                to_read,
                &mut read,
            )
        } == 0
        {
            return Err(http_error("WinHttpReadData"));
        }
        if read == 0 {
            break;
        }
        on_chunk(&buffer[..read as usize])?;
    }
    Ok((status, content_length))
}

#[cfg(not(target_os = "windows"))]
fn http_get(
    _url: &str,
    _accept: &str,
    _timeout_ms: i32,
    _on_chunk: &mut dyn FnMut(&[u8]) -> Result<(), String>,
) -> Result<(u32, u64), String> {
    Err("updates are only supported on Windows".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_release_versions() {
        assert_eq!(tag_to_version("release-8"), "1.8.0");
        assert_eq!(tag_to_version("release-9"), "1.9.0");
        assert_eq!(tag_to_version("release-10"), "2.0.0");
        assert_eq!(tag_to_version("release-11"), "2.1.0");
        assert_eq!(tag_to_version("v2.0.0"), "2.0.0");
        assert_eq!(tag_to_version("v1.9.2"), "1.9.2");
        assert!(is_newer_version("2.0.0", "1.9.0"));
        assert!(is_newer_version("release-10", "release-9"));
        assert!(is_newer_version("1.9.0", "1.8.0"));
        assert!(!is_newer_version("1.8.0", "1.8.0"));
        assert!(!is_newer_version("1.7.0", "1.8.0"));
        assert!(!is_newer_version("garbage", "1.8.0"));
    }

    #[test]
    fn schedules_checks_every_24_hours() {
        let now = 1_700_000_000;
        assert!(is_update_check_due(0, now));
        assert!(is_update_check_due(now - UPDATE_CHECK_INTERVAL_SECS, now));
        assert!(!is_update_check_due(
            now - UPDATE_CHECK_INTERVAL_SECS + 1,
            now
        ));
        assert!(is_update_check_due(now + 1000, now));
    }

    #[test]
    fn parses_release_assets_for_both_modes() {
        let json = r#"{
            "tag_name": "release-8",
            "draft": false,
            "prerelease": false,
            "html_url": "https://github.com/marcozsh/rustexplorer/releases/tag/release-8",
            "body": "notes",
            "published_at": "2026-12-18T18:51:54Z",
            "assets": [
                {"name": "RustExplorer-Setup.exe", "size": 5235800, "browser_download_url": "https://example.test/setup.exe"},
                {"name": "rustexplorer.exe", "size": 11196048, "browser_download_url": "https://example.test/rustexplorer.exe"},
                {"name": "SHA256SUMS.txt", "size": 174, "browser_download_url": "https://example.test/SHA256SUMS.txt"}
            ]
        }"#;
        let release = parse_release_json(json).unwrap();
        assert_eq!(release.tag, "release-8");
        assert_eq!(release.version, "1.8.0");
        assert_eq!(release.portable.as_ref().unwrap().size, 11_196_048);
        assert_eq!(release.installer.as_ref().unwrap().size, 5_235_800);
        assert!(release.checksums_url.is_some());
        assert_eq!(
            release.asset_for(AppMode::Portable).unwrap().url,
            "https://example.test/rustexplorer.exe"
        );
        assert_eq!(
            release.asset_for(AppMode::Installed).unwrap().url,
            "https://example.test/setup.exe"
        );
    }

    #[test]
    fn portable_download_sits_next_to_executable() {
        let path = portable_download_path_for(Path::new("C:\\Tools\\rustexplorer.exe")).unwrap();
        assert_eq!(path, PathBuf::from("C:\\Tools\\rustexplorer.exe.download"));
    }

    #[test]
    fn detects_installed_marker_and_portable_layout() {
        let base = std::env::temp_dir().join(format!(
            "rustexplorer_update_mode_test_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&base);
        let installed_dir = base.join("installed");
        std::fs::create_dir_all(&installed_dir).unwrap();
        let installed_exe = installed_dir.join("rustexplorer.exe");
        assert_eq!(detect_app_mode_for_exe(&installed_exe), AppMode::Portable);
        std::fs::write(installed_dir.join("installed.flag"), "installed").unwrap();
        assert_eq!(detect_app_mode_for_exe(&installed_exe), AppMode::Installed);
        let portable_exe = base.join("portable").join("rustexplorer.exe");
        assert_eq!(detect_app_mode_for_exe(&portable_exe), AppMode::Portable);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    #[ignore = "requires network access"]
    fn live_fetches_and_downloads_release_asset() {
        let release = fetch_latest_release().expect("fetch latest release");
        assert!(!release.tag.is_empty());
        let asset = release
            .asset_for(AppMode::Portable)
            .expect("portable asset");
        let destination = std::env::temp_dir().join(format!(
            "rustexplorer_live_download_test_{}.exe",
            std::process::id()
        ));
        let received = Arc::new(AtomicU64::new(0));
        download_update_asset(&asset.url, &destination, Arc::clone(&received))
            .expect("download asset");
        let metadata = std::fs::metadata(&destination).expect("downloaded file");
        assert!(metadata.len() > 1_000_000, "downloaded file too small");
        if asset.size > 0 {
            assert_eq!(metadata.len(), asset.size);
        }
        assert_eq!(received.load(Ordering::Relaxed), metadata.len());
        let _ = std::fs::remove_file(&destination);
    }

    #[test]
    fn applies_downloaded_file_over_target() {
        let base = std::env::temp_dir().join(format!(
            "rustexplorer_update_apply_test_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let downloaded = base.join("rustexplorer.exe.download");
        let target = base.join("rustexplorer.exe");
        std::fs::write(&downloaded, b"new-binary").unwrap();
        std::fs::write(&target, b"old-binary").unwrap();
        let started = Instant::now();
        while started.elapsed() < Duration::from_secs(5) {
            if std::fs::rename(&downloaded, &target).is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(std::fs::read(&target).unwrap(), b"new-binary");
        assert!(!downloaded.exists());
        let _ = std::fs::remove_dir_all(&base);
    }
}
