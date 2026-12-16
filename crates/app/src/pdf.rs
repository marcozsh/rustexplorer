//! PDF page rendering using the built-in Windows.Data.Pdf API.

use std::path::Path;

/// Render one PDF page (zero-based index) to PNG bytes.
/// Returns `(png_bytes, page_count)`.
#[cfg(target_os = "windows")]
pub fn render_page_png(path: &Path, page_index: u32, max_width: u32) -> Result<(Vec<u8>, u32), String> {
    use windows::core::HSTRING;
    use windows::Data::Pdf::{PdfDocument, PdfPageRenderOptions};
    use windows::Graphics::Imaging::BitmapEncoder;
    use windows::Storage::StorageFile;
    use windows::Storage::Streams::{DataReader, InMemoryRandomAccessStream};
    use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};

    unsafe {
        // Ignore RPC_E_CHANGED_MODE if this thread was already initialized.
        let _ = RoInitialize(RO_INIT_MULTITHREADED);
    }

    let absolute = std::fs::canonicalize(path)
        .map_err(|err| format!("No se pudo abrir el PDF: {}", err))?;
    let absolute_string = absolute.to_string_lossy().to_string();
    // WinRT StorageFile does not accept the extended \\?\ path prefix.
    let absolute_string = if let Some(rest) = absolute_string.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{}", rest)
    } else if let Some(rest) = absolute_string.strip_prefix(r"\\?\") {
        rest.to_string()
    } else {
        absolute_string
    };
    let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(absolute_string.as_str()))
        .map_err(|err| format!("StorageFile: {}", err))?
        .get()
        .map_err(|err| format!("No se pudo abrir el archivo PDF: {}", err))?;

    let document = PdfDocument::LoadFromFileAsync(&file)
        .map_err(|err| format!("PDF: {}", err))?
        .get()
        .map_err(|err| format!("No se pudo cargar el PDF: {}", err))?;

    let page_count = document
        .PageCount()
        .map_err(|err| format!("No se pudo leer el número de páginas: {}", err))?;
    if page_count == 0 {
        return Err("El PDF no tiene páginas".to_string());
    }
    let page_index = page_index.min(page_count - 1);
    let page = document
        .GetPage(page_index)
        .map_err(|err| format!("No se pudo obtener la página: {}", err))?;

    let options = PdfPageRenderOptions::new()
        .map_err(|err| format!("Opciones de render PDF: {}", err))?;
    let _ = options.SetDestinationWidth(max_width);
    let png_encoder = BitmapEncoder::PngEncoderId()
        .map_err(|err| format!("PNG encoder: {}", err))?;
    let _ = options.SetBitmapEncoderId(png_encoder);

    let stream = InMemoryRandomAccessStream::new()
        .map_err(|err| format!("Stream PDF: {}", err))?;
    page.RenderWithOptionsToStreamAsync(&stream, &options)
        .map_err(|err| format!("Render PDF: {}", err))?
        .get()
        .map_err(|err| format!("No se pudo renderizar la página del PDF: {}", err))?;

    let size = stream
        .Size()
        .map_err(|err| format!("Tamaño del render PDF: {}", err))? as u32;
    let input = stream
        .GetInputStreamAt(0)
        .map_err(|err| format!("Input stream PDF: {}", err))?;
    let reader = DataReader::CreateDataReader(&input)
        .map_err(|err| format!("DataReader PDF: {}", err))?;
    reader
        .LoadAsync(size)
        .map_err(|err| format!("Lectura del render PDF: {}", err))?
        .get()
        .map_err(|err| format!("No se pudo leer el render del PDF: {}", err))?;
    let mut bytes = vec![0u8; size as usize];
    reader
        .ReadBytes(&mut bytes)
        .map_err(|err| format!("No se pudieron copiar los bytes del PDF: {}", err))?;

    let _ = reader.Close();
    let _ = page.Close();

    Ok((bytes, page_count))
}

#[cfg(not(target_os = "windows"))]
pub fn render_page_png(
    _path: &Path,
    _page_index: u32,
    _max_width: u32,
) -> Result<(Vec<u8>, u32), String> {
    Err("La vista previa de PDF solo está disponible en Windows".to_string())
}

#[cfg(all(test, target_os = "windows"))]
mod tests {
    use super::*;

    fn sample_pdf() -> Vec<u8> {
        let content = "BT /F1 24 Tf 20 100 Td (Hello PDF) Tj ET";
        let objects = vec![
            "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
            "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_string(),
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 200] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>".to_string(),
            format!("<< /Length {} >>\nstream\n{}\nendstream", content.len(), content),
            "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_string(),
        ];
        let mut out = b"%PDF-1.4\n".to_vec();
        let mut offsets = Vec::new();
        for (index, object) in objects.iter().enumerate() {
            offsets.push(out.len());
            out.extend_from_slice(format!("{} 0 obj\n{}\nendobj\n", index + 1, object).as_bytes());
        }
        let xref_offset = out.len();
        out.extend_from_slice(format!("xref\n0 {}\n", objects.len() + 1).as_bytes());
        out.extend_from_slice(b"0000000000 65535 f \n");
        for offset in offsets {
            out.extend_from_slice(format!("{:010} 00000 n \n", offset).as_bytes());
        }
        out.extend_from_slice(
            format!(
                "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
                objects.len() + 1,
                xref_offset
            )
            .as_bytes(),
        );
        out
    }

    #[test]
    fn renders_first_pdf_page_on_windows() {
        let path = std::env::temp_dir().join("finder_pdf_preview_test.pdf");
        std::fs::write(&path, sample_pdf()).unwrap();
        let (png, pages) = render_page_png(&path, 0, 300).expect("render pdf");
        assert_eq!(pages, 1);
        assert!(png.starts_with(&[0x89, b'P', b'N', b'G']));
        let decoded = image::load_from_memory_with_format(&png, image::ImageFormat::Png)
            .expect("valid png");
        assert!(decoded.width() > 0 && decoded.height() > 0);
        let _ = std::fs::remove_file(path);
    }
}
