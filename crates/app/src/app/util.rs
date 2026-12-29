use super::*;

/// Carpeta de datos persistentes de la app:
/// - Windows: `%LOCALAPPDATA%\RustExplorer`
/// - Otros: `$XDG_DATA_HOME/RustExplorer` o `~/.local/share/RustExplorer`
/// (y `temp_dir/RustExplorer` como último recurso).
/// Es independiente del directorio de trabajo y de dónde esté el `.exe`.
pub(crate) fn app_data_dir() -> PathBuf {
    let dir = app_data_dir_uncached();
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn app_data_dir_uncached() -> PathBuf {
    #[cfg(target_os = "windows")]
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        if !local.is_empty() {
            return PathBuf::from(local).join("RustExplorer");
        }
    }
    if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join("RustExplorer");
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        if !home.is_empty() {
            return PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("RustExplorer");
        }
    }
    std::env::temp_dir().join("RustExplorer")
}

fn cwd_path(file_name: &str) -> PathBuf {
    let mut path = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    path.push(file_name);
    path
}

/// Migra un archivo de una ubicación anterior al destino actual si el destino
/// todavía no existe. Intenta `rename` y, si falla (p. ej. distinta unidad),
/// copia y borra el original. Devuelve `true` si movió el archivo.
pub(crate) fn migrate_file_if_missing(
    new_path: &std::path::Path,
    legacy_path: &std::path::Path,
) -> bool {
    if new_path.exists() || !legacy_path.exists() {
        return false;
    }
    if let Some(parent) = new_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if std::fs::rename(legacy_path, new_path).is_ok() {
        return true;
    }
    if std::fs::copy(legacy_path, new_path).is_ok() {
        let _ = std::fs::remove_file(legacy_path);
        return true;
    }
    false
}

/// Migra un archivo con nombre legacy que vivía en el directorio de trabajo
/// (p. ej. `.rustexplorer_pinned.json` o `.finder_tags.json`) a la carpeta de datos.
pub(crate) fn migrate_cwd_file(new_path: &std::path::Path, legacy_name: &str) -> bool {
    migrate_file_if_missing(new_path, &cwd_path(legacy_name))
}
/// Delete the legacy recursive index cache files (no longer built by the app;
/// stale caches from older versions can be huge on folders like the Desktop).
pub(crate) fn remove_legacy_index_cache() {
    let dir = app_data_dir();
    let _ = std::fs::remove_file(dir.join("index.cache"));
    let _ = std::fs::remove_file(dir.join("index.root"));
}

pub(crate) fn get_tags_path() -> PathBuf {
    app_data_dir().join("tags.json")
}

pub(crate) fn get_favorites_path() -> PathBuf {
    app_data_dir().join("pinned.json")
}

pub(crate) fn get_settings_path() -> PathBuf {
    app_data_dir().join("settings.json")
}

/// Load persistent UI preferences (missing or invalid files fall back to defaults).
pub(crate) fn load_app_settings() -> AppSettings {
    std::fs::read_to_string(get_settings_path())
        .ok()
        .and_then(|content| serde_json::from_str(&content).ok())
        .unwrap_or_default()
}

pub(crate) fn save_app_settings(settings: &AppSettings) -> std::io::Result<()> {
    let dir = app_data_dir();
    std::fs::create_dir_all(&dir)?;
    let content = serde_json::to_string_pretty(settings)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::Other, error))?;
    std::fs::write(get_settings_path(), content)
}

/// Detect whether Windows is configured to use light colors for apps.
/// Reads `AppsUseLightTheme` from the current user's Personalize registry key.
pub(crate) fn detect_system_theme() -> ResolvedTheme {
    #[cfg(target_os = "windows")]
    {
        use windows::core::w;
        use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
        let mut value: u32 = 0;
        let mut size: u32 = std::mem::size_of::<u32>() as u32;
        let status = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
                w!("AppsUseLightTheme"),
                RRF_RT_REG_DWORD,
                None,
                Some(&mut value as *mut u32 as *mut core::ffi::c_void),
                Some(&mut size),
            )
        };
        if status.0 == 0 && value != 0 {
            ResolvedTheme::Light
        } else {
            ResolvedTheme::Dark
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        ResolvedTheme::Dark
    }
}

pub(crate) fn resolve_theme(preference: ThemePreference) -> ResolvedTheme {
    match preference {
        ThemePreference::Dark => ResolvedTheme::Dark,
        ThemePreference::Light => ResolvedTheme::Light,
        ThemePreference::System => detect_system_theme(),
    }
}

pub(crate) fn palette_for_theme(resolved: ResolvedTheme, effect: WindowEffect) -> ArchDarkTheme {
    match (resolved, effect) {
        (ResolvedTheme::Dark, WindowEffect::Standard) => ArchDarkTheme::dark(),
        (ResolvedTheme::Light, WindowEffect::Standard) => ArchDarkTheme::light(),
        (ResolvedTheme::Dark, WindowEffect::LiquidGlass) => ArchDarkTheme::liquid_glass_dark(),
        (ResolvedTheme::Light, WindowEffect::LiquidGlass) => ArchDarkTheme::liquid_glass_light(),
    }
}

/// Información de una unidad de disco para mostrarla en la sidebar.
#[derive(Clone)]
pub(crate) struct DriveInfo {
    pub(crate) title: String,
    pub(crate) capacity_text: String,
    pub(crate) used_fraction: f32,
}

/// True para raíces de unidad/disco (`C:\`, `\\server\share`), no para subcarpetas.
pub(crate) fn is_drive_root(path: &std::path::Path) -> bool {
    path.has_root() && path.parent().is_none()
}

fn format_drive_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;
    if bytes >= GB {
        format!("{} GB", bytes / GB)
    } else if bytes >= MB {
        format!("{} MB", bytes / MB)
    } else {
        format!("{} KB", bytes / KB)
    }
}

/// Lee espacio libre/total y el label de una unidad (solo Windows).
#[cfg(target_os = "windows")]
pub(crate) fn drive_info_for(root: &std::path::Path, drive_name: &str) -> Option<DriveInfo> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        GetDiskFreeSpaceExW, GetDriveTypeW, GetVolumeInformationW,
    };
    let mut root_text = root.to_string_lossy().to_string();
    if !root_text.ends_with('\\') && !root_text.ends_with('/') {
        root_text.push('\\');
    }
    let wide: Vec<u16> = std::ffi::OsStr::new(&root_text)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let mut free_available: u64 = 0;
    let mut total: u64 = 0;
    let mut total_free: u64 = 0;
    if unsafe {
        GetDiskFreeSpaceExW(
            wide.as_ptr(),
            &mut free_available,
            &mut total,
            &mut total_free,
        )
    } == 0
        || total == 0
    {
        return None;
    }

    let mut volume_name = [0u16; 261];
    let label = if unsafe {
        GetVolumeInformationW(
            wide.as_ptr(),
            volume_name.as_mut_ptr(),
            volume_name.len() as u32,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            0,
        )
    } != 0
    {
        let end = volume_name
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(volume_name.len());
        String::from_utf16_lossy(&volume_name[..end])
            .trim()
            .to_string()
    } else {
        String::new()
    };
    let label = if label.is_empty() {
        // GetDriveTypeW: 2 = removable, 3 = fixed, 4 = remote, 5 = CD-ROM.
        match unsafe { GetDriveTypeW(wide.as_ptr()) } {
            2 => tr(Key::DriveRemovable),
            3 => tr(Key::DriveLocal),
            4 => tr(Key::DriveNetwork),
            5 => tr(Key::DriveCd),
            _ => tr(Key::DriveDisk),
        }
        .to_string()
    } else {
        label
    };
    let letter = drive_name.trim();
    let title = if letter.is_empty() {
        label
    } else {
        format!("{} ({})", label, letter)
    };
    let used_fraction = ((total - total_free) as f64 / total as f64) as f32;
    Some(DriveInfo {
        title,
        capacity_text: tf(
            Key::DriveCapacity,
            &[
                &format_drive_bytes(free_available),
                &format_drive_bytes(total),
            ],
        ),
        used_fraction,
    })
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn drive_info_for(_root: &std::path::Path, _drive_name: &str) -> Option<DriveInfo> {
    None
}

/// `Some(DriveInfo)` si el favorito es una unidad de disco sin anclar
/// (se dibuja como tile con barra de uso y capacidad).
pub(crate) fn favorite_drive_info(fav: &Favorite) -> Option<DriveInfo> {
    if fav.pinned || fav.shell_target.is_some() || !is_drive_root(&fav.path) {
        return None;
    }
    drive_info_for(&fav.path, &fav.name)
}

/// Altura real de la fila de un favorito (las unidades usan un tile más alto).
pub(crate) fn favorite_row_height(fav: &Favorite) -> f32 {
    if favorite_drive_info(fav).is_some() {
        SIDEBAR_DRIVE_ROW_HEIGHT
    } else {
        SIDEBAR_FAVORITE_ROW_HEIGHT
    }
}

/// Índice de inserción (0..=len) más cercano a `drop_y` teniendo en cuenta
/// las alturas variables de las filas de favoritos.
pub(crate) fn favorite_drop_index(
    favorites: &[Favorite],
    drop_y: f32,
    favorites_top: f32,
) -> usize {
    let mut best_index = 0usize;
    let mut best_distance = f32::INFINITY;
    let mut boundary = favorites_top;
    for (i, fav) in favorites.iter().enumerate() {
        let distance = (drop_y - boundary).abs();
        if distance < best_distance {
            best_distance = distance;
            best_index = i;
        }
        boundary += favorite_row_height(fav);
    }
    if (drop_y - boundary).abs() < best_distance {
        best_index = favorites.len();
    }
    best_index
}

/// Posición Y de la línea de inserción para `index` (0..=len).
pub(crate) fn favorite_drop_y(favorites: &[Favorite], index: usize, favorites_top: f32) -> f32 {
    favorites_top
        + favorites[..index.min(favorites.len())]
            .iter()
            .map(favorite_row_height)
            .sum::<f32>()
}

/// Abre el diálogo nativo de Propiedades de Windows para un archivo o carpeta.
pub(crate) fn open_properties_dialog(path: &std::path::Path) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::UI::Shell::{SHObjectProperties, SHOP_FILEPATH};
        let wide: Vec<u16> = path
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let hwnd = current_window_hwnd();
        let ok = unsafe {
            SHObjectProperties(hwnd, SHOP_FILEPATH as u32, wide.as_ptr(), std::ptr::null())
        };
        if ok != 0 {
            Ok(())
        } else {
            Err(std::io::Error::last_os_error())
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = path;
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "Properties dialog is only supported on Windows",
        ))
    }
}

pub(crate) fn spawn_open_with(path: &str) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        let windows_dir = std::env::var_os("WINDIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
        let open_with_exe = windows_dir.join("System32").join("OpenWith.exe");
        if open_with_exe.exists()
            && std::process::Command::new(&open_with_exe)
                .arg(path)
                .spawn()
                .is_ok()
        {
            return Ok(());
        }

        // Fallback compatible with older Windows versions.
        std::process::Command::new("rundll32.exe")
            .args(["shell32.dll,OpenAs_RunDLL", path])
            .spawn()
            .map(|_| ())
    }
    #[cfg(not(target_os = "windows"))]
    {
        open::that_detached(path)
    }
}

pub(crate) fn clamp_char_boundary(text: &str, index: usize) -> usize {
    let mut index = index.min(text.len());
    while index > 0 && !text.is_char_boundary(index) {
        index -= 1;
    }
    index
}

pub(crate) fn prev_char_boundary(text: &str, index: usize) -> usize {
    let index = clamp_char_boundary(text, index);
    text[..index]
        .char_indices()
        .next_back()
        .map(|(i, _)| i)
        .unwrap_or(0)
}

pub(crate) fn next_char_boundary(text: &str, index: usize) -> usize {
    let index = clamp_char_boundary(text, index);
    if index >= text.len() {
        return text.len();
    }
    index
        + text[index..]
            .chars()
            .next()
            .map(|c| c.len_utf8())
            .unwrap_or(1)
}

/// Lay out a single-line editable text value with the exact font used by inputs.
pub(crate) fn text_input_layout(
    window: &Window,
    text: &str,
    font_size: f32,
) -> Arc<gpui::LineLayout> {
    let run = gpui::TextRun {
        len: text.len(),
        font: gpui::font(X_UI_FONT),
        color: gpui::hsla(0.0, 0.0, 0.0, 1.0),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    window
        .text_system()
        .layout_line(text, px(font_size), &[run], None)
}

pub(crate) fn address_word_left(text: &str, cursor: usize) -> usize {
    let mut idx = clamp_char_boundary(text, cursor);
    while idx > 0 {
        let prev = prev_char_boundary(text, idx);
        let ch = text[prev..idx].chars().next().unwrap_or(' ');
        if matches!(ch, '\\' | '/' | ' ') {
            idx = prev;
        } else {
            break;
        }
    }
    while idx > 0 {
        let prev = prev_char_boundary(text, idx);
        let ch = text[prev..idx].chars().next().unwrap_or(' ');
        if matches!(ch, '\\' | '/' | ' ') {
            break;
        }
        idx = prev;
    }
    idx
}

pub(crate) fn address_word_right(text: &str, cursor: usize) -> usize {
    let mut idx = clamp_char_boundary(text, cursor);
    let len = text.len();
    while idx < len {
        let next = next_char_boundary(text, idx);
        let ch = text[idx..next].chars().next().unwrap_or(' ');
        if matches!(ch, '\\' | '/' | ' ') {
            idx = next;
        } else {
            break;
        }
    }
    while idx < len {
        let next = next_char_boundary(text, idx);
        let ch = text[idx..next].chars().next().unwrap_or(' ');
        if matches!(ch, '\\' | '/' | ' ') {
            break;
        }
        idx = next;
    }
    idx
}

/// Expand Windows `%VAR%` placeholders using the process environment.
/// Unknown variables are left untouched.
pub(crate) fn expand_environment_variables(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        let Some(end) = after.find('%') else {
            out.push('%');
            rest = after;
            continue;
        };
        let name = &after[..end];
        if !name.is_empty() && !name.contains(|c: char| c == '\\' || c == '/' || c == ' ') {
            if let Ok(value) = std::env::var(name) {
                out.push_str(&value);
                rest = &after[end + 1..];
                continue;
            }
        }
        out.push('%');
        out.push_str(name);
        out.push('%');
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    out
}

pub(crate) fn tag_color_to_rgba(tc: TagColor) -> gpui::Rgba {
    match tc {
        TagColor::Red => gpui::rgb(0xFF4757),
        TagColor::Orange => gpui::rgb(0xFFA502),
        TagColor::Yellow => gpui::rgb(0xFFDD59),
        TagColor::Green => gpui::rgb(0x2ED573),
        TagColor::Blue => gpui::rgb(0x1E90FF),
        TagColor::Purple => gpui::rgb(0xA55EEA),
        TagColor::Gray => gpui::rgb(0xA4B0BE),
    }
}

pub(crate) fn format_size(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;
    if bytes >= GB {
        format!("{:.1} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.1} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.1} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

pub(crate) fn format_timestamp(ts: i64) -> String {
    if ts == 0 {
        return "-".to_string();
    }
    let secs = ts as u64;
    let days = secs / 86400;
    let years = 1970 + days / 365;
    format!(
        "{}-{:02}-{:02}",
        years,
        (days % 365) / 30 + 1,
        (days % 30) + 1
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_file_only_when_destination_missing() {
        let base =
            std::env::temp_dir().join(format!("rustexplorer_migrate_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);

        let old = base.join("old").join("pinned.json");
        let new = base.join("new").join("pinned.json");
        std::fs::create_dir_all(old.parent().unwrap()).unwrap();
        std::fs::write(&old, "old-data").unwrap();

        assert!(migrate_file_if_missing(&new, &old));
        assert!(!old.exists());
        assert_eq!(std::fs::read_to_string(&new).unwrap(), "old-data");

        // Si el destino ya existe no se pisa ni se toca el legacy.
        let old_other = base.join("old_other.json");
        std::fs::write(&old_other, "other-data").unwrap();
        assert!(!migrate_file_if_missing(&new, &old_other));
        assert!(old_other.exists());
        assert_eq!(std::fs::read_to_string(&new).unwrap(), "old-data");

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn expands_environment_variables() {
        std::env::set_var("RX_ADDR_TEST_VAR", "C:\\Temp");
        assert_eq!(
            expand_environment_variables("%RX_ADDR_TEST_VAR%\\file.txt"),
            "C:\\Temp\\file.txt"
        );
        assert_eq!(
            expand_environment_variables("%RX_ADDR_TEST_UNKNOWN%\\x"),
            "%RX_ADDR_TEST_UNKNOWN%\\x"
        );
        assert_eq!(expand_environment_variables("plain\\path"), "plain\\path");
        assert_eq!(expand_environment_variables("100% done"), "100% done");
    }

    #[test]
    fn address_word_navigation() {
        let text = "C:\\Users\\Maily\\My Docs\\file.txt";
        assert_eq!(
            address_word_left(text, text.len()),
            text.find("file.txt").unwrap()
        );
        assert_eq!(
            address_word_left(text, text.find("My Docs").unwrap()),
            "C:\\Users\\".len()
        );
        assert_eq!(address_word_right(text, 0), "C:".len());
        assert_eq!(address_word_right(text, "C:".len()), "C:\\Users".len());
    }

    #[test]
    fn app_settings_roundtrip() {
        let settings = AppSettings {
            view_mode: Some(ViewMode::Grid),
            theme: ThemePreference::Light,
            language: LanguagePreference::Spanish,
            start_folder: Some(PathBuf::from("C:\\Users")),
            sort_mode: Some(SortMode::Size),
            sort_descending: Some(false),
            window_effect: WindowEffect::LiquidGlass,
            liquid_glass: LiquidGlassSettings {
                colors: [
                    [255, 42, 74],
                    [38, 208, 255],
                    [176, 92, 255],
                    [255, 176, 64],
                ],
                intensity: 80.0,
            },
        };
        let json = serde_json::to_string(&settings).unwrap();
        assert!(json.contains("\"grid\""));
        assert!(json.contains("\"light\""));
        assert!(json.contains("start_folder"));
        assert!(json.contains("\"spanish\""));
        assert!(json.contains("\"size\""));
        assert!(json.contains("sort_descending"));
        assert!(json.contains("\"liquid_glass\""));
        let restored: AppSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.view_mode, Some(ViewMode::Grid));
        assert_eq!(restored.theme, ThemePreference::Light);
        assert_eq!(restored.start_folder, Some(PathBuf::from("C:\\Users\\")));
        assert_eq!(restored.language, LanguagePreference::Spanish);
        assert_eq!(restored.sort_mode, Some(SortMode::Size));
        assert_eq!(restored.sort_descending, Some(false));
        assert_eq!(restored.window_effect, WindowEffect::LiquidGlass);
        assert_eq!(restored.liquid_glass, settings.liquid_glass);
        let defaulted: AppSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(defaulted.view_mode, None);
        assert_eq!(defaulted.theme, ThemePreference::System);
        assert_eq!(defaulted.start_folder, None);
        assert_eq!(defaulted.language, LanguagePreference::System);
        assert_eq!(defaulted.sort_mode, None);
        assert_eq!(defaulted.sort_descending, None);
        assert_eq!(
            AppSettings::default()
                .view_mode
                .unwrap_or(ViewMode::Details),
            ViewMode::Details
        );
        assert_eq!(
            defaulted.sort_mode.unwrap_or(SortMode::Modified),
            SortMode::Modified
        );
        assert!(defaulted.sort_descending.unwrap_or(true));
    }
}
