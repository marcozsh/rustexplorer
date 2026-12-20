//! File icons (Windows shell icons when available) and image thumbnails.

use gpui::RenderImage;
use std::io::Cursor;
use std::path::Path;
use std::sync::Arc;

/// Extensions that can be decoded into raster thumbnails.
pub fn is_thumbnail_ext(ext: &str) -> bool {
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "png"
            | "jpg"
            | "jpeg"
            | "jfif"
            | "jpe"
            | "gif"
            | "bmp"
            | "webp"
            | "ico"
            | "tif"
            | "tiff"
            | "avif"
            | "qoi"
            | "tga"
            | "dds"
            | "hdr"
            | "exr"
    )
}

/// Video containers that can be thumbnailed through the Windows Shell provider.
pub fn is_video_ext(ext: &str) -> bool {
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "mp4"
            | "m4v"
            | "mkv"
            | "avi"
            | "mov"
            | "wmv"
            | "webm"
            | "mpg"
            | "mpeg"
            | "flv"
            | "3gp"
            | "3g2"
            | "ogv"
            | "ts"
            | "mts"
            | "m2ts"
            | "vob"
            | "asf"
    )
}

/// Files whose icon is stored in the file itself, so the cache key must be per-path.
fn uses_own_icon(ext: &str) -> bool {
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "exe" | "lnk" | "msi" | "scr" | "cpl" | "dll" | "url" | "cur" | "ani"
    )
}

/// Cache key for the shell icon of an entry.
pub fn icon_cache_key(path: &str, is_dir: bool, ext: &str) -> String {
    if is_dir {
        "dir".to_string()
    } else if uses_own_icon(ext) {
        format!("path:{}", path.to_lowercase())
    } else {
        format!("ext:{}", ext.to_lowercase())
    }
}

/// Fallback emoji-style icon used when shell icons are unavailable.
pub fn fallback_icon(is_dir: bool, ext: &str) -> &'static str {
    if is_dir {
        return "📁";
    }
    match ext.to_ascii_lowercase().as_str() {
        "zip" | "rar" | "7z" | "tar" | "gz" | "bz2" | "xz" | "iso" => "📦",
        "png" | "jpg" | "jpeg" | "jfif" | "jpe" | "gif" | "bmp" | "webp" | "ico" | "tif"
        | "tiff" | "avif" | "svg" => "🖼",
        "mp3" | "wav" | "flac" | "ogg" | "m4a" | "aac" | "wma" => "🎵",
        "mp4" | "mkv" | "avi" | "mov" | "wmv" | "webm" | "mpg" | "mpeg" | "flv" => "🎬",
        "pdf" => "📕",
        "doc" | "docx" | "odt" | "rtf" => "📘",
        "xls" | "xlsx" | "ods" | "csv" => "📊",
        "ppt" | "pptx" | "odp" => "📙",
        "rs" | "js" | "ts" | "jsx" | "tsx" | "py" | "java" | "c" | "cpp" | "h" | "hpp" | "cs"
        | "go" | "rb" | "php" | "html" | "htm" | "css" | "json" | "xml" | "yaml" | "yml"
        | "toml" | "sh" | "bash" | "zsh" | "bat" | "cmd" | "ps1" | "sql" | "graphql" => "📜",
        "exe" | "msi" | "scr" | "cpl" | "dll" | "lnk" | "url" => "⚙️",
        "ttf" | "otf" | "woff" | "woff2" => "🔤",
        "txt" | "md" | "log" | "ini" | "cfg" | "conf" => "📄",
        _ => "📄",
    }
}

/// Decode PNG bytes (generated icons/thumbnails or cached thumbnails) into a
/// GPUI render-ready image (BGRA pixels). Using `RenderImage` directly avoids
/// GPUI's global asset cache, which otherwise retains every decoded image ever
/// displayed for the lifetime of the app.
pub(crate) fn png_to_render_image(bytes: &[u8]) -> Option<Arc<RenderImage>> {
    let mut rgba = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .ok()?
        .into_rgba8();
    for pixel in rgba.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(rgba)])))
}

fn is_shell_scaled_ext(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "jpg" | "jpeg" | "jfif" | "jpe" | "bmp"
    )
}

/// Decode an image and encode an at-most-`max_size` PNG thumbnail.
///
/// For common opaque photos, ask the Windows shell thumbnail provider to decode
/// directly at the target size (avoids decoding the full-resolution image in
/// our process). Falls back to the in-process `image` crate decoder for other
/// formats or when the shell provider is unavailable.
pub fn generate_thumbnail_png(path: &Path, max_size: u32) -> Option<Vec<u8>> {
    let ext = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if is_video_ext(&ext) {
        #[cfg(target_os = "windows")]
        {
            return shell_scaled_thumbnail_png(path, max_size);
        }
        #[cfg(not(target_os = "windows"))]
        {
            return None;
        }
    }
    #[cfg(target_os = "windows")]
    if is_shell_scaled_ext(path) {
        if let Some(png) = shell_scaled_thumbnail_png(path, max_size) {
            return Some(png);
        }
    }

    let reader = image::ImageReader::open(path)
        .ok()?
        .with_guessed_format()
        .ok()?;
    let decoded = reader.decode().ok()?;
    let thumb = decoded.thumbnail(max_size, max_size);
    let rgba = thumb.to_rgba8();

    let mut png = Vec::new();
    let mut cursor = Cursor::new(&mut png);
    image::DynamicImage::ImageRgba8(rgba)
        .write_to(&mut cursor, image::ImageFormat::Png)
        .ok()?;
    Some(png)
}

#[cfg(target_os = "windows")]
fn shell_scaled_thumbnail_png(path: &Path, max_size: u32) -> Option<Vec<u8>> {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::SIZE;
    use windows::Win32::Graphics::Gdi::{DeleteObject, HBITMAP, HGDIOBJ};
    use windows::Win32::System::Com::{
        CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
    };
    use windows::Win32::UI::Shell::{
        IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF, SIIGBF_RESIZETOFIT,
        SIIGBF_THUMBNAILONLY,
    };

    let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) };
    let com_initialized = com.0 >= 0;
    let result = (|| -> Option<Vec<u8>> {
        let wide: Vec<u16> = path
            .to_string_lossy()
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let factory: IShellItemImageFactory =
            unsafe { SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None).ok()? };
        let flags = SIIGBF(SIIGBF_THUMBNAILONLY.0 | SIIGBF_RESIZETOFIT.0);
        let hbitmap: HBITMAP = unsafe {
            factory
                .GetImage(
                    SIZE {
                        cx: max_size as i32,
                        cy: max_size as i32,
                    },
                    flags,
                )
                .ok()?
        };
        let png = unsafe { hbitmap_to_png(hbitmap, max_size) };
        let _ = unsafe { DeleteObject(HGDIOBJ(hbitmap.0)) };
        png
    })();
    if com_initialized {
        unsafe {
            CoUninitialize();
        }
    }
    result
}

#[cfg(target_os = "windows")]
unsafe fn hbitmap_to_png(
    hbitmap: windows::Win32::Graphics::Gdi::HBITMAP,
    max_size: u32,
) -> Option<Vec<u8>> {
    use std::ffi::c_void;
    use std::mem::size_of;
    use windows::Win32::Graphics::Gdi::{
        GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
        DIB_RGB_COLORS, HGDIOBJ,
    };

    let mut bm = BITMAP::default();
    if GetObjectW(
        HGDIOBJ(hbitmap.0),
        size_of::<BITMAP>() as i32,
        Some(&mut bm as *mut _ as *mut c_void),
    ) == 0
    {
        return None;
    }
    let width = bm.bmWidth;
    let height = bm.bmHeight;
    let max_dim = max_size.saturating_mul(2).max(64);
    if width <= 0 || height <= 0 || width > max_dim as i32 || height > max_dim as i32 {
        return None;
    }

    let mut bmi = BITMAPINFO::default();
    bmi.bmiHeader = BITMAPINFOHEADER {
        biSize: size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: width,
        biHeight: -height,
        biPlanes: 1,
        biBitCount: 32,
        biCompression: BI_RGB.0,
        ..Default::default()
    };
    let mut bgra = vec![0u8; (width * height * 4) as usize];
    let hdc = GetDC(None);
    if hdc.0.is_null() {
        return None;
    }
    let lines = GetDIBits(
        hdc,
        hbitmap,
        0,
        height as u32,
        Some(bgra.as_mut_ptr() as *mut c_void),
        &mut bmi,
        DIB_RGB_COLORS,
    );
    ReleaseDC(None, hdc);
    if lines == 0 {
        return None;
    }

    let has_alpha = bgra.chunks_exact(4).any(|px| px[3] != 0);
    let has_transparency = has_alpha && bgra.chunks_exact(4).any(|px| px[3] != 255);
    if has_transparency {
        // Opaque-only fast path; let the image crate preserve transparency.
        return None;
    }
    let mut rgba = Vec::with_capacity(bgra.len());
    for px in bgra.chunks_exact(4) {
        rgba.extend_from_slice(&[px[2], px[1], px[0], 255]);
    }
    let image = image::RgbaImage::from_raw(width as u32, height as u32, rgba)?;
    let mut png = Vec::new();
    let mut cursor = Cursor::new(&mut png);
    image::DynamicImage::ImageRgba8(image)
        .write_to(&mut cursor, image::ImageFormat::Png)
        .ok()?;
    Some(png)
}

/// Load the Windows shell icon for an entry and encode it as PNG bytes.
#[cfg(target_os = "windows")]
pub fn load_shell_icon_png(path: &str, is_dir: bool, ext: &str, key: &str) -> Option<Vec<u8>> {
    use std::mem::size_of;
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_NORMAL,
    };
    use windows_sys::Win32::UI::Shell::{
        SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON, SHGFI_USEFILEATTRIBUTES,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::DestroyIcon;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    let use_file_attributes = !key.starts_with("path:");
    let (wide_path, attributes) = if use_file_attributes {
        if is_dir {
            (wide("folder"), FILE_ATTRIBUTE_DIRECTORY)
        } else if ext.is_empty() {
            (wide("file"), FILE_ATTRIBUTE_NORMAL)
        } else {
            (wide(&format!("file.{}", ext)), FILE_ATTRIBUTE_NORMAL)
        }
    } else {
        (wide(path), 0)
    };

    let mut shfi = SHFILEINFOW::default();
    let flags = SHGFI_ICON
        | SHGFI_LARGEICON
        | if use_file_attributes {
            SHGFI_USEFILEATTRIBUTES
        } else {
            0
        };

    let result = unsafe {
        SHGetFileInfoW(
            wide_path.as_ptr(),
            attributes,
            &mut shfi,
            size_of::<SHFILEINFOW>() as u32,
            flags,
        )
    };
    if result == 0 || shfi.hIcon.is_null() {
        return None;
    }

    let png = unsafe { hicon_to_png(shfi.hIcon) };
    unsafe {
        DestroyIcon(shfi.hIcon);
    }
    png
}

#[cfg(target_os = "windows")]
unsafe fn hicon_to_png(
    hicon: windows_sys::Win32::UI::WindowsAndMessaging::HICON,
) -> Option<Vec<u8>> {
    use std::ffi::c_void;
    use std::mem::size_of;
    use windows_sys::Win32::Graphics::Gdi::{
        DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO,
        BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetIconInfo, ICONINFO};

    let mut info = ICONINFO::default();
    if GetIconInfo(hicon, &mut info) == 0 {
        return None;
    }

    let cleanup = || {
        if !info.hbmColor.is_null() {
            DeleteObject(info.hbmColor);
        }
        if !info.hbmMask.is_null() {
            DeleteObject(info.hbmMask);
        }
    };

    if info.hbmColor.is_null() {
        cleanup();
        return None;
    }

    let mut bm = BITMAP::default();
    if GetObjectW(
        info.hbmColor,
        size_of::<BITMAP>() as i32,
        &mut bm as *mut _ as *mut c_void,
    ) == 0
    {
        cleanup();
        return None;
    }

    let width = bm.bmWidth;
    let height = bm.bmHeight;
    if width <= 0 || height <= 0 || width > 512 || height > 512 {
        cleanup();
        return None;
    }

    let mut bmi = BITMAPINFO::default();
    bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = width;
    bmi.bmiHeader.biHeight = -height; // top-down DIB
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;

    let mut bgra = vec![0u8; (width * height * 4) as usize];
    let hdc = GetDC(std::ptr::null_mut());
    if hdc.is_null() {
        cleanup();
        return None;
    }
    let lines = GetDIBits(
        hdc,
        info.hbmColor,
        0,
        height as u32,
        bgra.as_mut_ptr() as *mut c_void,
        &mut bmi,
        DIB_RGB_COLORS,
    );
    ReleaseDC(std::ptr::null_mut(), hdc);
    cleanup();

    if lines == 0 {
        return None;
    }

    let has_alpha = bgra.chunks_exact(4).any(|px| px[3] != 0);
    let mut rgba = Vec::with_capacity(bgra.len());
    for px in bgra.chunks_exact(4) {
        let alpha = if has_alpha { px[3] } else { 255 };
        rgba.extend_from_slice(&[px[2], px[1], px[0], alpha]);
    }

    let image = image::RgbaImage::from_raw(width as u32, height as u32, rgba)?;
    let mut png = Vec::new();
    let mut cursor = Cursor::new(&mut png);
    image::DynamicImage::ImageRgba8(image)
        .write_to(&mut cursor, image::ImageFormat::Png)
        .ok()?;
    Some(png)
}

#[cfg(not(target_os = "windows"))]
pub fn load_shell_icon_png(_path: &str, _is_dir: bool, _ext: &str, _key: &str) -> Option<Vec<u8>> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "windows")]
    #[test]
    fn extracts_shell_icon_png() {
        let key = icon_cache_key("", false, "jpg");
        let png = load_shell_icon_png("", false, "jpg", &key).expect("shell icon");
        let decoded =
            image::load_from_memory_with_format(&png, image::ImageFormat::Png).expect("valid png");
        assert!(decoded.width() > 0 && decoded.height() > 0);

        let dir_key = icon_cache_key("", true, "");
        assert!(load_shell_icon_png("", true, "", &dir_key).is_some());
    }

    #[test]
    fn classifies_video_extensions() {
        for ext in [
            "mp4", "MP4", "mkv", "avi", "mov", "wmv", "webm", "mpg", "mpeg", "flv", "3gp", "m4v",
            "m2ts",
        ] {
            assert!(is_video_ext(ext), "expected video ext: {ext}");
        }
        assert!(!is_video_ext("png"));
        assert!(!is_video_ext("txt"));
    }

    #[test]
    fn generates_png_thumbnail() {
        let path = std::env::temp_dir().join("finder_test_thumb.png");
        let mut source = image::RgbaImage::new(400, 200);
        for (_, _, px) in source.enumerate_pixels_mut() {
            *px = image::Rgba([200, 50, 50, 255]);
        }
        source.save(&path).expect("save test image");

        let png = generate_thumbnail_png(&path, 128).expect("thumbnail");
        let decoded = image::load_from_memory_with_format(&png, image::ImageFormat::Png)
            .expect("valid thumbnail");
        assert!(decoded.width() <= 128 && decoded.height() <= 128);
        let render = png_to_render_image(&png).expect("render image");
        let size = render.size(0);
        assert!(size.width.0 as u32 <= 128 && size.height.0 as u32 <= 128);

        let _ = std::fs::remove_file(path);
    }
}
