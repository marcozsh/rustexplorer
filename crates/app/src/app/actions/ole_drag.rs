//! Native Windows OLE drag source for dragging files out of RustExplorer.
//!
//! Implements a minimal `IDataObject` that serves `CF_HDROP` directly from
//! memory (instead of the shell data object, which deadlocks when our own
//! window is both source and drop target) plus an `IDropSource`, and runs
//! `DoDragDrop` on the UI thread.

use std::ffi::c_void;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use windows::core::{implement, Error, Result, BOOL, HRESULT};
use windows::Win32::Foundation::{
    COLORREF, DRAGDROP_S_CANCEL, DRAGDROP_S_DROP, DRAGDROP_S_USEDEFAULTCURSORS, DV_E_FORMATETC,
    E_NOTIMPL, OLE_E_ADVISENOTSUPPORTED, POINT, SIZE, S_OK,
};
use windows::Win32::Graphics::Gdi::{
    CreateDIBSection, DeleteObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP,
    HGDIOBJ,
};
use windows::Win32::System::Com::{
    CoCreateInstance, IAdviseSink, IDataObject, IDataObject_Impl, IEnumFORMATETC,
    IEnumFORMATETC_Impl, IEnumSTATDATA, CLSCTX_INPROC_SERVER, DATADIR_GET, DVASPECT_CONTENT,
    FORMATETC, STGMEDIUM, STGMEDIUM_0, TYMED_HGLOBAL,
};
use windows::Win32::System::Memory::{
    GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE, GMEM_ZEROINIT,
};
use windows::Win32::System::Ole::{
    DoDragDrop, IDropSource, IDropSource_Impl, ReleaseStgMedium, CF_HDROP, DROPEFFECT,
    DROPEFFECT_COPY, DROPEFFECT_MOVE, DROPEFFECT_NONE,
};
use windows::Win32::System::SystemServices::{MK_LBUTTON, MODIFIERKEYS_FLAGS};
use windows::Win32::UI::Shell::{CLSID_DragDropHelper, IDragSourceHelper, DROPFILES, SHDRAGIMAGE};

pub(crate) struct DragOutcome {
    pub(crate) dropped: bool,
    pub(crate) moved: bool,
}

/// Registered clipboard format used by `IDragSourceHelper`/`IDropTargetHelper`.
fn drag_image_clipboard_format() -> u16 {
    static FORMAT: OnceLock<u16> = OnceLock::new();
    *FORMAT.get_or_init(|| {
        let name: Vec<u16> = "DragImageBits\0".encode_utf16().collect();
        unsafe {
            windows::Win32::System::DataExchange::RegisterClipboardFormatW(windows::core::PCWSTR(
                name.as_ptr(),
            )) as u16
        }
    })
}

fn format_id(format: *const FORMATETC) -> Option<u16> {
    let format = unsafe { format.as_ref() }?;
    if format.dwAspect != DVASPECT_CONTENT.0 || format.tymed & TYMED_HGLOBAL.0 as u32 == 0 {
        return None;
    }
    Some(format.cfFormat)
}

fn is_hdrop_format(format: *const FORMATETC) -> bool {
    format_id(format) == Some(CF_HDROP.0)
}

fn is_drag_image_format(format: *const FORMATETC) -> bool {
    format_id(format) == Some(drag_image_clipboard_format())
}

/// Registered clipboard format `Shell IDList Array` (CIDA) used by shell
/// drag sources for items that have no filesystem path (MTP devices, etc.).
fn shell_idlist_format() -> u16 {
    static FORMAT: OnceLock<u16> = OnceLock::new();
    *FORMAT.get_or_init(|| {
        let name: Vec<u16> = "Shell IDList Array\0".encode_utf16().collect();
        unsafe {
            windows::Win32::System::DataExchange::RegisterClipboardFormatW(windows::core::PCWSTR(
                name.as_ptr(),
            )) as u16
        }
    })
}

fn is_shell_idlist_format(format: *const FORMATETC) -> bool {
    format_id(format) == Some(shell_idlist_format())
}

fn hglobal_from_bytes(bytes: &[u8]) -> Result<windows::Win32::Foundation::HGLOBAL> {
    unsafe {
        let handle = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, bytes.len().max(1))?;
        let pointer = GlobalLock(handle);
        if pointer.is_null() {
            return Err(Error::from_win32());
        }
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), pointer as *mut u8, bytes.len());
        let _ = GlobalUnlock(handle);
        Ok(handle)
    }
}

fn hdrop_hglobal(paths: &[PathBuf]) -> Result<windows::Win32::Foundation::HGLOBAL> {
    let mut buffer: Vec<u16> = Vec::new();
    for path in paths {
        buffer.extend(path.as_os_str().encode_wide());
        buffer.push(0);
    }
    buffer.push(0);
    let size = std::mem::size_of::<DROPFILES>() + buffer.len() * 2;
    unsafe {
        let handle = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, size)?;
        let pointer = GlobalLock(handle);
        if pointer.is_null() {
            return Err(Error::from_win32());
        }
        let header = pointer as *mut DROPFILES;
        (*header).pFiles = std::mem::size_of::<DROPFILES>() as u32;
        (*header).fWide = BOOL(1);
        std::ptr::copy_nonoverlapping(
            buffer.as_ptr() as *const u8,
            (pointer as *mut u8).add(std::mem::size_of::<DROPFILES>()),
            buffer.len() * 2,
        );
        let _ = GlobalUnlock(handle);
        Ok(handle)
    }
}

#[implement(IDataObject)]
struct FileDataObjectImpl {
    paths: Vec<PathBuf>,
    /// Parent folder PIDL for portable-device items (served as a CIDA blob).
    shell_parent_pidl: Vec<u8>,
    /// Absolute item PIDLs for portable-device items (served as a CIDA blob).
    shell_pidls: Vec<Vec<u8>>,
    /// Raw `DragImageBits` blob supplied by `IDragSourceHelper::InitializeFromBitmap`.
    drag_image_bits: Arc<Mutex<Option<Vec<u8>>>>,
}

#[allow(non_snake_case)]
impl IDataObject_Impl for FileDataObjectImpl_Impl {
    fn GetData(&self, pformatetc: *const FORMATETC) -> Result<STGMEDIUM> {
        let hglobal = if is_hdrop_format(pformatetc) {
            if self.paths.is_empty() {
                return Err(Error::new(DV_E_FORMATETC, ""));
            }
            hdrop_hglobal(&self.paths)?
        } else if is_shell_idlist_format(pformatetc) {
            if self.shell_pidls.is_empty() {
                return Err(Error::new(DV_E_FORMATETC, ""));
            }
            let bytes = super::super::portable::build_shell_idlist_array(
                &self.shell_parent_pidl,
                &self.shell_pidls,
            );
            hglobal_from_bytes(&bytes)?
        } else if is_drag_image_format(pformatetc) {
            let bytes = self
                .drag_image_bits
                .lock()
                .ok()
                .and_then(|bits| bits.clone())
                .ok_or_else(|| Error::new(DV_E_FORMATETC, ""))?;
            hglobal_from_bytes(&bytes)?
        } else {
            return Err(Error::new(DV_E_FORMATETC, ""));
        };
        Ok(STGMEDIUM {
            tymed: TYMED_HGLOBAL.0 as u32,
            u: STGMEDIUM_0 { hGlobal: hglobal },
            pUnkForRelease: std::mem::ManuallyDrop::new(None),
        })
    }

    fn GetDataHere(&self, _pformatetc: *const FORMATETC, _pmedium: *mut STGMEDIUM) -> Result<()> {
        Err(Error::new(DV_E_FORMATETC, ""))
    }

    fn QueryGetData(&self, pformatetc: *const FORMATETC) -> HRESULT {
        if is_hdrop_format(pformatetc) {
            if self.paths.is_empty() {
                DV_E_FORMATETC
            } else {
                S_OK
            }
        } else if is_shell_idlist_format(pformatetc) {
            if self.shell_pidls.is_empty() {
                DV_E_FORMATETC
            } else {
                S_OK
            }
        } else if is_drag_image_format(pformatetc) {
            let has_bits = self
                .drag_image_bits
                .lock()
                .ok()
                .is_some_and(|bits| bits.is_some());
            if has_bits {
                S_OK
            } else {
                DV_E_FORMATETC
            }
        } else {
            DV_E_FORMATETC
        }
    }

    fn GetCanonicalFormatEtc(
        &self,
        _pformatectin: *const FORMATETC,
        pformatetcout: *mut FORMATETC,
    ) -> HRESULT {
        unsafe {
            if let Some(out) = pformatetcout.as_mut() {
                out.ptd = std::ptr::null_mut();
            }
        }
        E_NOTIMPL
    }

    fn SetData(
        &self,
        pformatetc: *const FORMATETC,
        pmedium: *const STGMEDIUM,
        frelease: BOOL,
    ) -> Result<()> {
        let Some(medium) = (unsafe { pmedium.as_ref() }) else {
            return Err(Error::new(DV_E_FORMATETC, ""));
        };
        if !is_drag_image_format(pformatetc) {
            // IDragSourceHelper also stores auxiliary formats (e.g. DragContext);
            // accept them so InitializeFromBitmap succeeds.
            unsafe {
                if frelease.as_bool() {
                    let mut copy = std::ptr::read(pmedium);
                    ReleaseStgMedium(&mut copy);
                }
            }
            return Ok(());
        }
        let mut bytes = None;
        unsafe {
            if medium.tymed & TYMED_HGLOBAL.0 as u32 != 0 {
                let hglobal = medium.u.hGlobal;
                let size = GlobalSize(hglobal);
                let pointer = GlobalLock(hglobal);
                if !pointer.is_null() && size > 0 {
                    let slice = std::slice::from_raw_parts(pointer as *const u8, size);
                    bytes = Some(slice.to_vec());
                }
                if !pointer.is_null() {
                    let _ = GlobalUnlock(hglobal);
                }
            }
            if frelease.as_bool() {
                let mut copy = std::ptr::read(pmedium);
                ReleaseStgMedium(&mut copy);
            }
        }
        let Some(bytes) = bytes else {
            return Err(Error::new(DV_E_FORMATETC, ""));
        };
        if let Ok(mut bits) = self.drag_image_bits.lock() {
            *bits = Some(bytes);
        }
        Ok(())
    }

    fn EnumFormatEtc(&self, dwdirection: u32) -> Result<IEnumFORMATETC> {
        if dwdirection != DATADIR_GET.0 as u32 {
            return Err(Error::new(E_NOTIMPL, ""));
        }
        let mut formats = Vec::new();
        if !self.paths.is_empty() {
            formats.push((CF_HDROP.0, DVASPECT_CONTENT.0, TYMED_HGLOBAL.0 as u32));
        }
        if !self.shell_pidls.is_empty() {
            formats.push((
                shell_idlist_format(),
                DVASPECT_CONTENT.0,
                TYMED_HGLOBAL.0 as u32,
            ));
        }
        let has_bits = self
            .drag_image_bits
            .lock()
            .ok()
            .is_some_and(|bits| bits.is_some());
        if has_bits {
            formats.push((
                drag_image_clipboard_format(),
                DVASPECT_CONTENT.0,
                TYMED_HGLOBAL.0 as u32,
            ));
        }
        Ok(FormatEnumerator {
            formats,
            index: Mutex::new(0),
        }
        .into())
    }

    fn DAdvise(
        &self,
        _pformatetc: *const FORMATETC,
        _advf: u32,
        _padvsink: windows::core::Ref<'_, IAdviseSink>,
    ) -> Result<u32> {
        Err(Error::new(OLE_E_ADVISENOTSUPPORTED, ""))
    }

    fn DUnadvise(&self, _dwconnection: u32) -> Result<()> {
        Err(Error::new(OLE_E_ADVISENOTSUPPORTED, ""))
    }

    fn EnumDAdvise(&self) -> Result<IEnumSTATDATA> {
        Err(Error::new(OLE_E_ADVISENOTSUPPORTED, ""))
    }
}

#[implement(IEnumFORMATETC)]
struct FormatEnumerator {
    formats: Vec<(u16, u32, u32)>,
    index: Mutex<usize>,
}

#[allow(non_snake_case)]
impl IEnumFORMATETC_Impl for FormatEnumerator_Impl {
    fn Next(&self, celt: u32, rgelt: *mut FORMATETC, pceltfetched: *mut u32) -> HRESULT {
        let mut index = match self.index.lock() {
            Ok(index) => index,
            Err(_) => return E_NOTIMPL,
        };
        let mut fetched = 0u32;
        while fetched < celt && (*index as usize) < self.formats.len() {
            let (cf_format, aspect, tymed) = self.formats[*index as usize];
            unsafe {
                *rgelt.add(fetched as usize) = FORMATETC {
                    cfFormat: cf_format,
                    ptd: std::ptr::null_mut(),
                    dwAspect: aspect,
                    lindex: -1,
                    tymed,
                };
            }
            *index += 1;
            fetched += 1;
        }
        if !pceltfetched.is_null() {
            unsafe {
                *pceltfetched = fetched;
            }
        }
        if fetched == celt {
            S_OK
        } else {
            windows::Win32::Foundation::S_FALSE
        }
    }

    fn Skip(&self, celt: u32) -> Result<()> {
        if let Ok(mut index) = self.index.lock() {
            *index = (*index + celt as usize).min(self.formats.len());
        }
        Ok(())
    }

    fn Reset(&self) -> Result<()> {
        if let Ok(mut index) = self.index.lock() {
            *index = 0;
        }
        Ok(())
    }

    fn Clone(&self) -> Result<IEnumFORMATETC> {
        let index = self.index.lock().map(|index| *index).unwrap_or(0);
        Ok(FormatEnumerator {
            formats: self.formats.clone(),
            index: Mutex::new(index),
        }
        .into())
    }
}

#[implement(IDropSource)]
struct FileDropSourceImpl {
    _marker: (),
}

#[allow(non_snake_case)]
impl IDropSource_Impl for FileDropSourceImpl_Impl {
    fn QueryContinueDrag(&self, fescapepressed: BOOL, grfkeystate: MODIFIERKEYS_FLAGS) -> HRESULT {
        if fescapepressed.as_bool() {
            DRAGDROP_S_CANCEL
        } else if (grfkeystate & MK_LBUTTON).0 == 0 {
            DRAGDROP_S_DROP
        } else {
            S_OK
        }
    }

    fn GiveFeedback(&self, _dweffect: DROPEFFECT) -> HRESULT {
        DRAGDROP_S_USEDEFAULTCURSORS
    }
}

/// Convert a small PNG into a 32-bit premultiplied BGRA DIB for the shell drag image.
fn png_to_hbitmap(png: &[u8]) -> Option<(HBITMAP, u32, u32)> {
    let decoded = image::load_from_memory_with_format(png, image::ImageFormat::Png).ok()?;
    let rgba = decoded.to_rgba8();
    let (width, height) = (rgba.width(), rgba.height());
    if width == 0 || height == 0 || width > 512 || height > 512 {
        return None;
    }
    let mut bgra = Vec::with_capacity((width * height * 4) as usize);
    for pixel in rgba.pixels() {
        let alpha = pixel[3] as u32;
        let premultiply = |channel: u8| ((channel as u32 * alpha + 127) / 255) as u8;
        bgra.extend_from_slice(&[
            premultiply(pixel[2]),
            premultiply(pixel[1]),
            premultiply(pixel[0]),
            pixel[3],
        ]);
    }
    let mut info = BITMAPINFO::default();
    info.bmiHeader = BITMAPINFOHEADER {
        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: width as i32,
        biHeight: -(height as i32),
        biPlanes: 1,
        biBitCount: 32,
        biCompression: BI_RGB.0,
        ..Default::default()
    };
    let mut bits: *mut c_void = std::ptr::null_mut();
    unsafe {
        let bitmap = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
        if bits.is_null() {
            let _ = DeleteObject(HGDIOBJ(bitmap.0));
            return None;
        }
        std::ptr::copy_nonoverlapping(bgra.as_ptr() as *const c_void, bits, bgra.len());
        Some((bitmap, width, height))
    }
}

/// Run the blocking OLE drag loop on the calling (UI) thread.
pub(crate) fn run_drag(
    paths: Vec<PathBuf>,
    shell_parent_pidl: Vec<u8>,
    shell_pidls: Vec<Vec<u8>>,
    drag_image_png: Vec<u8>,
) -> std::result::Result<DragOutcome, String> {
    if paths.is_empty() && shell_pidls.is_empty() {
        return Err("No files to drag".to_string());
    }
    for path in &paths {
        if !Path::new(path).exists() {
            return Err(format!("File no longer exists: {}", path.display()));
        }
    }
    let drag_image_bits = Arc::new(Mutex::new(None));
    let data_object: IDataObject = FileDataObjectImpl {
        paths,
        shell_parent_pidl,
        shell_pidls,
        drag_image_bits,
    }
    .into();
    let drop_source: IDropSource = FileDropSourceImpl { _marker: () }.into();

    let drag_image = png_to_hbitmap(&drag_image_png);
    if let Some((bitmap, width, height)) = drag_image {
        unsafe {
            if let Ok(helper) = CoCreateInstance::<_, IDragSourceHelper>(
                &CLSID_DragDropHelper,
                None,
                CLSCTX_INPROC_SERVER,
            ) {
                let image = SHDRAGIMAGE {
                    sizeDragImage: SIZE {
                        cx: width as i32,
                        cy: height as i32,
                    },
                    ptOffset: POINT {
                        x: (width / 2) as i32,
                        y: (height / 2) as i32,
                    },
                    hbmpDragImage: bitmap,
                    crColorKey: COLORREF(0),
                };
                let _ = helper.InitializeFromBitmap(&image, &data_object);
            }
        }
    }

    let mut effect = DROPEFFECT_NONE;
    let hr = unsafe {
        DoDragDrop(
            &data_object,
            &drop_source,
            DROPEFFECT_COPY | DROPEFFECT_MOVE,
            &mut effect,
        )
    };

    if let Some((bitmap, _, _)) = drag_image {
        unsafe {
            let _ = DeleteObject(HGDIOBJ(bitmap.0));
        }
    }

    let dropped = hr == DRAGDROP_S_DROP;
    let moved = (effect & DROPEFFECT_MOVE).0 != 0;
    Ok(DragOutcome { dropped, moved })
}
