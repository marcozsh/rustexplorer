//! File preview functionality (Quick Look style)

use std::fs;
use std::path::Path;

/// Preview content for a file
#[derive(Debug, Clone)]
pub enum PreviewContent {
    Text(String),
    Image {
        path: String,
        width: u32,
        height: u32,
    },
    Pdf {
        path: String,
    },
    Video {
        path: String,
    },
    Directory {
        file_count: usize,
        total_size: u64,
    },
    Binary {
        size: u64,
        mime_type: String,
    },
    Error(String),
}

/// Generate preview for a file
pub fn generate_preview(path: &Path) -> PreviewContent {
    if !path.exists() {
        return PreviewContent::Error("File not found".to_string());
    }

    if path.is_dir() {
        return preview_directory(path);
    }

    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    // Text files
    if is_text_file(&extension) {
        return preview_text(path);
    }

    // Image files
    if is_image_file(&extension) {
        return preview_image(path);
    }

    // PDF documents
    if extension == "pdf" {
        return PreviewContent::Pdf {
            path: path.to_string_lossy().to_string(),
        };
    }

    // Video files render a poster frame thumbnail
    if is_video_file(&extension) {
        return PreviewContent::Video {
            path: path.to_string_lossy().to_string(),
        };
    }

    // Binary files
    preview_binary(path)
}

fn preview_text(path: &Path) -> PreviewContent {
    match fs::read_to_string(path) {
        Ok(content) => {
            // Limit preview to first 10KB without splitting a UTF-8 character.
            let preview = if content.len() > 10_000 {
                let mut end = 10_000;
                while end > 0 && !content.is_char_boundary(end) {
                    end -= 1;
                }
                format!(
                    "{}\n\n[Truncated - {} bytes total]",
                    &content[..end],
                    content.len()
                )
            } else {
                content
            };
            PreviewContent::Text(preview)
        }
        Err(e) => PreviewContent::Error(format!("Failed to read file: {}", e)),
    }
}

fn preview_image(path: &Path) -> PreviewContent {
    // For now, just return basic info
    // In a full implementation, we'd use image crate to get dimensions
    let _size = fs::metadata(path).map(|m| m.len()).unwrap_or(0);

    PreviewContent::Image {
        path: path.to_string_lossy().to_string(),
        width: 0, // Would need image crate
        height: 0,
    }
}

fn preview_directory(path: &Path) -> PreviewContent {
    let mut file_count = 0;
    let mut total_size = 0u64;

    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            file_count += 1;
            if let Ok(metadata) = entry.metadata() {
                if metadata.is_file() {
                    total_size += metadata.len();
                }
            }
        }
    }

    PreviewContent::Directory {
        file_count,
        total_size,
    }
}

fn preview_binary(path: &Path) -> PreviewContent {
    let size = fs::metadata(path).map(|m| m.len()).unwrap_or(0);

    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    let mime_type = match extension.as_str() {
        "pdf" => "application/pdf",
        "zip" | "7z" | "rar" => "application/archive",
        "exe" | "msi" => "application/executable",
        "mp3" | "wav" | "flac" => "audio/audio",
        "mp4" | "avi" | "mkv" => "video/video",
        "doc" | "docx" => "application/document",
        "xls" | "xlsx" => "application/spreadsheet",
        _ => "application/octet-stream",
    };

    PreviewContent::Binary {
        size,
        mime_type: mime_type.to_string(),
    }
}

fn is_text_file(ext: &str) -> bool {
    matches!(
        ext,
        "txt"
            | "md"
            | "rs"
            | "js"
            | "ts"
            | "jsx"
            | "tsx"
            | "json"
            | "toml"
            | "yaml"
            | "yml"
            | "xml"
            | "html"
            | "css"
            | "py"
            | "java"
            | "c"
            | "cpp"
            | "h"
            | "hpp"
            | "sh"
            | "bash"
            | "zsh"
            | "fish"
            | "sql"
            | "graphql"
            | "cfg"
            | "ini"
            | "conf"
            | "log"
            | "csv"
            | "tsv"
            | "bat"
            | "cmd"
            | "ps1"
            | "url"
            | "lock"
            | "gitignore"
            | "dockerignore"
            | "editorconfig"
            | "gitattributes"
    )
}

fn is_video_file(ext: &str) -> bool {
    matches!(
        ext,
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

fn is_image_file(ext: &str) -> bool {
    matches!(
        ext,
        "png"
            | "jpg"
            | "jpeg"
            | "jfif"
            | "jpe"
            | "gif"
            | "bmp"
            | "webp"
            | "svg"
            | "ico"
            | "tif"
            | "tiff"
            | "avif"
            | "qoi"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_video_files_for_poster_preview() {
        let path = std::env::temp_dir().join(format!(
            "rustexplorer_preview_video_test_{}.mp4",
            std::process::id()
        ));
        std::fs::write(&path, b"placeholder").unwrap();
        match generate_preview(&path) {
            PreviewContent::Video { path: preview_path } => {
                assert_eq!(preview_path, path.to_string_lossy());
            }
            other => panic!("expected Video preview, got {:?}", other),
        }
        let _ = std::fs::remove_file(&path);
    }
}
