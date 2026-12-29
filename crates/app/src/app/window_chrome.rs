use super::*;

// ─── Frameless window controls (manual Win32 handling) ────────
//
// GPUI's `WindowControlArea` path is suppressed when the root element tracks focus
// (it calls `prevent_default` on every mouse-down), so the caption buttons and the
// title-bar drag region drive the native window operations directly.

#[derive(Clone, Copy)]
pub(crate) enum CaptionAction {
    Minimize,
    ToggleMaximize,
    Close,
}

/// Apply the window backdrop corresponding to the selected visual effect.
pub(crate) fn apply_window_effect(window: &Window, effect: WindowEffect) {
    let appearance = match effect {
        WindowEffect::Standard => gpui::WindowBackgroundAppearance::Opaque,
        WindowEffect::LiquidGlass => gpui::WindowBackgroundAppearance::Blurred,
    };
    window.set_background_appearance(appearance);
}

#[cfg(target_os = "windows")]
pub(crate) fn current_window_hwnd() -> *mut core::ffi::c_void {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetActiveWindow;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
    unsafe {
        let hwnd = GetActiveWindow();
        if hwnd.is_null() {
            GetForegroundWindow()
        } else {
            hwnd
        }
    }
}

#[cfg(target_os = "windows")]
pub(crate) fn perform_caption_action(action: CaptionAction) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        IsZoomed, PostMessageW, ShowWindowAsync, SW_MAXIMIZE, SW_MINIMIZE, SW_RESTORE, WM_CLOSE,
    };
    let hwnd = current_window_hwnd();
    if hwnd.is_null() {
        return;
    }
    unsafe {
        match action {
            CaptionAction::Minimize => {
                ShowWindowAsync(hwnd, SW_MINIMIZE);
            }
            CaptionAction::ToggleMaximize => {
                if IsZoomed(hwnd) != 0 {
                    ShowWindowAsync(hwnd, SW_RESTORE);
                } else {
                    ShowWindowAsync(hwnd, SW_MAXIMIZE);
                }
            }
            CaptionAction::Close => {
                PostMessageW(hwnd, WM_CLOSE, 0, 0);
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn perform_caption_action(_action: CaptionAction) {}

/// Whether the given window is minimized.
#[cfg(target_os = "windows")]
pub(crate) fn window_is_iconic(hwnd: isize) -> bool {
    if hwnd == 0 {
        return false;
    }
    unsafe { windows_sys::Win32::UI::WindowsAndMessaging::IsIconic(hwnd as _) != 0 }
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn window_is_iconic(_hwnd: isize) -> bool {
    false
}

/// Ask Windows to trim this process' working set (mainly cosmetic in Task
/// Manager; called when the window is minimized so caches stay untouched).
#[cfg(target_os = "windows")]
pub(crate) fn trim_process_working_set() {
    use windows::Win32::System::Memory::{
        SetProcessWorkingSetSizeEx, SETPROCESSWORKINGSETSIZEEX_FLAGS,
    };
    use windows::Win32::System::Threading::GetCurrentProcess;
    unsafe {
        let _ = SetProcessWorkingSetSizeEx(
            GetCurrentProcess(),
            usize::MAX,
            usize::MAX,
            SETPROCESSWORKINGSETSIZEEX_FLAGS(0),
        );
    }
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn trim_process_working_set() {}

/// HWND of the window that currently has keyboard focus (any process).
#[cfg(target_os = "windows")]
pub(crate) fn foreground_window_hwnd() -> isize {
    use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
    unsafe { GetForegroundWindow() as isize }
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn foreground_window_hwnd() -> isize {
    0
}

/// Screen-space bounds of a window's client area (physical pixels).
#[cfg(target_os = "windows")]
pub(crate) fn client_screen_rect_for(hwnd: isize) -> Option<(i32, i32, i32, i32)> {
    use windows_sys::Win32::Foundation::{POINT, RECT};
    use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetClientRect;
    if hwnd == 0 {
        return None;
    }
    let mut rect = RECT::default();
    if unsafe { GetClientRect(hwnd as _, &mut rect) } == 0 {
        return None;
    }
    let mut top_left = POINT { x: 0, y: 0 };
    let mut bottom_right = POINT {
        x: rect.right,
        y: rect.bottom,
    };
    unsafe {
        ClientToScreen(hwnd as _, &mut top_left);
        ClientToScreen(hwnd as _, &mut bottom_right);
    }
    Some((top_left.x, top_left.y, bottom_right.x, bottom_right.y))
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn client_screen_rect_for(_hwnd: isize) -> Option<(i32, i32, i32, i32)> {
    None
}

#[cfg(target_os = "windows")]
pub(crate) fn screen_cursor_pos() -> (i32, i32) {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;
    unsafe {
        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        (pt.x, pt.y)
    }
}

#[cfg(target_os = "windows")]
pub(crate) fn window_outer_rect(hwnd: *mut core::ffi::c_void) -> Option<(i32, i32, i32, i32)> {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect;
    unsafe {
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if GetWindowRect(hwnd, &mut rect) != 0 {
            Some((
                rect.left,
                rect.top,
                rect.right - rect.left,
                rect.bottom - rect.top,
            ))
        } else {
            None
        }
    }
}

/// Screen work area (excluding the taskbar): (left, top, right, bottom).
#[cfg(target_os = "windows")]
pub(crate) fn work_area() -> (i32, i32, i32, i32) {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW, SPI_GETWORKAREA};
    unsafe {
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            &mut rect as *mut RECT as *mut core::ffi::c_void,
            0,
        ) != 0
        {
            (rect.left, rect.top, rect.right, rect.bottom)
        } else {
            (0, 0, 1920, 1080)
        }
    }
}

#[cfg(target_os = "windows")]
pub(crate) fn begin_window_drag() -> Option<WindowDragState> {
    use windows_sys::Win32::UI::WindowsAndMessaging::IsZoomed;
    let hwnd = current_window_hwnd();
    if hwnd.is_null() {
        return None;
    }
    let (cx, cy) = screen_cursor_pos();
    let (wx, wy, ww, wh) = window_outer_rect(hwnd).unwrap_or((0, 0, 1280, 800));
    let maximized = unsafe { IsZoomed(hwnd) } != 0;
    let (grab_ratio_x, grab_offset_y) = if maximized && ww > 0 && wh > 0 {
        ((cx - wx) as f32 / ww as f32, (cy - wy) as f32)
    } else {
        (0.5, 0.0)
    };
    Some(WindowDragState {
        start_cursor: (cx as f32, cy as f32),
        start_window: (wx, wy),
        anchored: !maximized,
        restoring: false,
        moved: false,
        grab_ratio_x,
        grab_offset_y,
    })
}

#[cfg(target_os = "windows")]
pub(crate) fn update_window_drag(state: &mut WindowDragState) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        IsZoomed, SetWindowPos, ShowWindowAsync, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER,
        SW_RESTORE,
    };
    let hwnd = current_window_hwnd();
    if hwnd.is_null() {
        return;
    }
    let (cx, cy) = screen_cursor_pos();

    if !state.anchored {
        // Dragging a maximized window: once the pointer moves, restore the window
        // and continue the drag so the restored window follows the cursor.
        let (scx, scy) = state.start_cursor;
        if !state.restoring {
            if (cx as f32 - scx).abs() < 4.0 && (cy as f32 - scy).abs() < 4.0 {
                return;
            }
            unsafe {
                ShowWindowAsync(hwnd, SW_RESTORE);
            }
            state.restoring = true;
            state.moved = true;
            return;
        }
        if unsafe { IsZoomed(hwnd) } != 0 {
            return;
        }
        let Some((_, _, ww, _)) = window_outer_rect(hwnd) else {
            return;
        };
        let new_x = (cx as f32 - ww as f32 * state.grab_ratio_x).round() as i32;
        let new_y = (cy as f32 - state.grab_offset_y).round() as i32;
        unsafe {
            SetWindowPos(
                hwnd,
                core::ptr::null_mut(),
                new_x,
                new_y,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
        state.start_cursor = (cx as f32, cy as f32);
        state.start_window = (new_x, new_y);
        state.anchored = true;
        return;
    }

    let dx = cx as f32 - state.start_cursor.0;
    let dy = cy as f32 - state.start_cursor.1;
    if !state.moved {
        if dx.abs() < 2.0 && dy.abs() < 2.0 {
            return;
        }
        state.moved = true;
    }
    let new_x = state.start_window.0 + dx.round() as i32;
    let new_y = state.start_window.1 + dy.round() as i32;
    unsafe {
        SetWindowPos(
            hwnd,
            core::ptr::null_mut(),
            new_x,
            new_y,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
}

#[cfg(target_os = "windows")]
pub(crate) fn finish_window_drag(state: WindowDragState) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, ShowWindowAsync, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, SW_MAXIMIZE,
    };
    if !state.anchored || !state.moved {
        return;
    }
    let hwnd = current_window_hwnd();
    if hwnd.is_null() {
        return;
    }
    let (cx, cy) = screen_cursor_pos();
    let (work_left, work_top, work_right, work_bottom) = work_area();
    let height = (work_bottom - work_top).max(1);
    let half_width = ((work_right - work_left) / 2).max(1);
    unsafe {
        if cy <= work_top + 2 {
            // Dropped on the top edge: maximize (Aero Snap style).
            ShowWindowAsync(hwnd, SW_MAXIMIZE);
        } else if cx <= work_left + 2 {
            SetWindowPos(
                hwnd,
                core::ptr::null_mut(),
                work_left,
                work_top,
                half_width,
                height,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        } else if cx >= work_right - 2 {
            SetWindowPos(
                hwnd,
                core::ptr::null_mut(),
                work_right - half_width,
                work_top,
                half_width,
                height,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        } else if let Some((wx, wy, _, _)) = window_outer_rect(hwnd) {
            if wy < work_top {
                // Never leave the title bar dragged above the work area.
                SetWindowPos(
                    hwnd,
                    core::ptr::null_mut(),
                    wx,
                    work_top,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn begin_window_drag() -> Option<WindowDragState> {
    None
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn update_window_drag(_state: &mut WindowDragState) {}

#[cfg(not(target_os = "windows"))]
pub(crate) fn finish_window_drag(_state: WindowDragState) {}
