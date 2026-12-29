use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use gpui::{
    div, img, prelude::*, px, relative, size, uniform_list, App, AppContext, Bounds, Context,
    FocusHandle, InteractiveElement, IntoElement, ObjectFit, ParentElement, Render, RenderImage,
    ScrollStrategy, SharedString, Styled, StyledImage, TitlebarOptions, UniformListScrollHandle,
    Window, WindowBounds, WindowOptions,
};

use rustexplorer_core::ops;
use rustexplorer_core::ops::undo::UndoStack;
use rustexplorer_core::preview::{self, PreviewContent};
use rustexplorer_core::tags::{TagColor, TagStore};
use rustexplorer_core::{FsChangeWatcher, SearchEngine};
use serde::{Deserialize, Serialize};

use crate::theme::ArchDarkTheme;
use crate::thumbs::{ThumbOutcome, ThumbnailService};
use crate::{archive, icons, pdf};

mod actions;
mod devices;
mod i18n;
mod model;
mod portable;
mod recycle_bin;
mod terminals;
mod ui;
mod update;
mod util;
mod window_chrome;
use devices::*;
use i18n::*;
use model::*;
use portable::*;
use recycle_bin::*;
use terminals::*;
use update::*;
use util::*;
use window_chrome::*;

const PREVIEW_MIN_WIDTH: f32 = 280.0;
const PREVIEW_DEFAULT_WIDTH: f32 = 390.0;
const PREVIEW_RESIZE_HANDLE_WIDTH: f32 = 5.0;

const TOP_TAB_HEIGHT: f32 = 36.0;
const TOP_NAV_HEIGHT: f32 = 46.0;
const TOP_TOOLBAR_HEIGHT: f32 = 40.0;
const TOP_CONTENT_OFFSET: f32 = TOP_TAB_HEIGHT + TOP_NAV_HEIGHT + TOP_TOOLBAR_HEIGHT;
// Sidebar geometry used to compute pin/reorder drop targets (matches the row styling below).
const SIDEBAR_FAVORITES_TOP_OFFSET: f32 = 27.0;
const SIDEBAR_FAVORITE_ROW_HEIGHT: f32 = 30.5;
// Altura de las filas de unidad de disco (título + barra de uso + texto de capacidad).
const SIDEBAR_DRIVE_ROW_HEIGHT: f32 = 60.0;

// Explorer-style top bar fonts (Segoe Fluent Icons ships with Windows 11;
// on older systems GPUI falls back to the default font).
const X_UI_FONT: &str = "Segoe UI Variable Text";
const X_ICON_FONT: &str = "Segoe Fluent Icons";

// ─── FinderView ───────────────────────────────────────────────

pub(crate) struct FinderView {
    theme: ArchDarkTheme,
    search_input: TextInputState,
    search_focused: bool,
    current_listing: Vec<rustexplorer_common::FileEntry>,
    cached_results: Vec<rustexplorer_common::FileEntry>,
    status_text: SharedString,
    focus_handle: FocusHandle,

    // Tabs
    tabs: Vec<Tab>,
    active_tab: usize,

    // Dual pane
    dual_pane: bool,
    active_pane: ActivePane,
    right_path: PathBuf,
    right_history: Vec<PathBuf>,
    right_history_index: usize,
    right_results: Vec<rustexplorer_common::FileEntry>,
    right_selected: HashSet<String>,

    // View mode
    view_mode: ViewMode,
    /// Grid column count from the last render (used to scroll a created item into view).
    last_grid_columns: usize,

    // Appearance & settings
    theme_preference: ThemePreference,
    resolved_theme: ResolvedTheme,
    window_effect: WindowEffect,
    applied_window_effect: Option<WindowEffect>,
    /// Cached procedural backdrop for Liquid Glass, keyed by resolved theme.
    liquid_glass_backdrop: Option<(ResolvedTheme, Arc<RenderImage>)>,
    liquid_glass_glows: Option<([[u8; 3]; 3], Vec<Arc<RenderImage>>)>,
    liquid_glass_settings: LiquidGlassSettings,
    liquid_color_slot: usize,
    glass_slider_drag: Option<GlassSliderDragState>,
    glass_slider_track_bounds: [Rc<RefCell<Option<Bounds<gpui::Pixels>>>>; 4],
    /// Persisted language choice (`System` follows the Windows display language).
    language_preference: LanguagePreference,
    /// Resolved UI language currently in use.
    language: Language,
    /// Configured startup folder (`None` = current working directory).
    start_folder_setting: Option<PathBuf>,
    /// Inline editing state for the start-folder field on the Settings page.
    settings_start_edit: Option<TextInputState>,
    /// Validation message shown under the start-folder field.
    settings_error: Option<String>,
    /// Last non-settings location, used when opening a new tab from Settings.
    last_browsing_location: Location,

    // Address-bar breadcrumb drop zones (updated during top-bar render)
    breadcrumb_drop_zones: Rc<RefCell<Vec<Option<BreadcrumbDropZone>>>>,

    // Recycle Bin tab
    recycle_items: Vec<RecycleBinEntry>,
    recycle_selected: HashSet<String>,
    recycle_error: Option<String>,
    recycle_confirm: Option<RecycleConfirm>,

    // GitHub Releases update checker
    update_cache: UpdateCache,
    update_checking: bool,
    update_downloading: bool,
    update_progress: Option<u32>,
    update_error: Option<UpdateError>,
    update_download_total: u64,
    update_download_received: Arc<AtomicU64>,

    // Search
    last_search_query: String,

    // Context menu
    context_menu: ContextMenuState,
    sidebar_menu: SidebarMenuState,

    // Clipboard / operations
    operation_mode: OperationMode,

    // Address bar inline editing
    address_edit: Option<TextInputState>,

    // Shared blink phase for every focused text input.
    caret_visible: bool,

    // Rename
    rename_state: RenameState,
    create_input: Option<CreateInput>,

    // Favorites
    favorites: Vec<Favorite>,

    // Watcher
    fs_watcher: Option<FsChangeWatcher>,
    /// Bumped by the watcher thread after a batch of filesystem events.
    fs_change_counter: Arc<AtomicU64>,
    /// Last `fs_change_counter` value already reflected in the visible listings.
    fs_change_seen: u64,
    /// Fallback polling stamps (directory path + modified time) for visible folders.
    fs_poll_stamps: Vec<(PathBuf, Option<std::time::SystemTime>)>,
    last_fs_poll: Option<std::time::Instant>,

    // Dynamic drives / portable devices (USB, phones)
    device_snapshot: Arc<Mutex<DeviceSnapshot>>,
    device_version: Arc<AtomicU64>,
    device_seen_version: u64,
    /// Shell entries of the portable folder currently listed on the left pane.
    shell_items: HashMap<String, ShellEntry>,

    // Preview
    preview_visible: bool,
    preview_width: f32,
    preview_resizing: bool,
    preview_resize_start_x: f32,
    preview_resize_start_width: f32,
    preview_content: Option<PreviewContent>,
    preview_image: PreviewImageState,
    preview_path: Option<String>,
    pdf_page: u32,
    pdf_page_count: u32,

    // Undo/Redo
    undo_stack: UndoStack,

    // Tags
    tag_store: TagStore,

    // Progress dialog (modal while compressing or deleting)
    progress_dialog: Option<ProgressDialogState>,

    // Bulk rename
    bulk_rename: BulkRenameState,

    // Content search
    content_search: ContentSearchState,

    // Virtualized list scroll handles
    left_scroll: UniformListScrollHandle,
    left_grid_scroll: UniformListScrollHandle,
    right_scroll: UniformListScrollHandle,
    // Captured bounds of the custom vertical scrollbar tracks (left details/grid, right)
    scrollbar_track_bounds:
        [std::rc::Rc<std::cell::RefCell<Option<gpui::Bounds<gpui::Pixels>>>>; 3],
    scrollbar_drag: Option<ScrollbarDragState>,

    // Icons & image thumbnails
    icon_cache: HashMap<String, Option<Arc<RenderImage>>>,
    thumb_cache: HashMap<String, ThumbState>,
    /// Images evicted from our caches or replaced previews whose GPU sprite
    /// atlas tiles still need to be dropped on the next render frame.
    pending_drop_images: Vec<Arc<RenderImage>>,
    /// LRU order (least recently used first) for `thumb_cache`.
    thumb_order: VecDeque<String>,
    /// Bumped whenever `thumb_cache` is cleared so late async results are ignored.
    thumb_generation: u64,
    thumb_service: ThumbnailService,
    icon_scale: f32,
    sort_descending: bool,
    sort_mode: SortMode,
    sort_menu_visible: bool,
    new_menu_visible: bool,
    view_menu_visible: bool,

    // Last rendered scroll offsets (restored while Ctrl+wheel zooms instead of scrolling)
    saved_left_scroll: gpui::Point<gpui::Pixels>,
    saved_left_grid_scroll: gpui::Point<gpui::Pixels>,
    saved_right_scroll: gpui::Point<gpui::Pixels>,

    // Mouse drag rectangle (marquee) selection
    marquee: Option<MarqueeState>,
    pointer_on_item: bool,
    pointer_drag: Option<PointerDrag>,
    file_drag: Option<FileDragState>,
    /// HWND of the window that owns the active drag (kept even if focus moves away).
    drag_source_hwnd: isize,
    /// Incremented when a drag begins; the drag-out watcher stops when it no longer matches.
    drag_watch_generation: u64,
    folder_drag: Option<FolderDragState>,
    window_drag: Option<WindowDragState>,
}

/// Portable self-update helper entry point (`--apply-update ...`).
pub(crate) fn maybe_run_updater() -> bool {
    maybe_run_updater_from_args()
}

/// Opens a new RustExplorer window, optionally starting at `start_path`.
pub(crate) fn open_explorer_window(
    cx: &mut App,
    start_path: Option<PathBuf>,
) -> anyhow::Result<()> {
    let bounds = Bounds::centered(None, size(px(1280.0), px(800.0)), cx);
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            // No native title bar: the tab strip acts as the custom title bar
            // (drag region + Explorer-style minimize/maximize/close controls).
            titlebar: Some(TitlebarOptions {
                title: Some("RustExplorer".into()),
                appears_transparent: true,
                traffic_light_position: None,
            }),
            app_id: Some("RustExplorer".to_string()),
            ..Default::default()
        },
        move |window, cx| {
            window.set_window_title("RustExplorer");
            window.set_app_id("RustExplorer");
            let window_hwnd = window_raw_hwnd(window);
            cx.new(move |cx| FinderView::new(cx, start_path, window_hwnd))
        },
    )?;
    Ok(())
}

fn window_raw_hwnd(window: &Window) -> isize {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match HasWindowHandle::window_handle(&*window) {
        Ok(handle) => match handle.as_raw() {
            RawWindowHandle::Win32(win32) => win32.hwnd.get() as isize,
            _ => 0,
        },
        Err(_) => 0,
    }
}

/// Resuelve la ruta recibida por línea de comandos a una ubicación inicial:
/// - carpeta → se abre esa carpeta;
/// - `.zip` → se abre como carpeta virtual (igual que desde la app);
/// - otro archivo → se abre su carpeta contenedora;
/// - ruta inexistente → `None` (se usa el directorio de trabajo actual).
fn resolve_start_location(current_dir: &std::path::Path, raw: PathBuf) -> Option<Location> {
    let path = if raw.is_absolute() {
        raw
    } else {
        current_dir.join(raw)
    };
    if path.is_dir() {
        return Some(Location::Fs(path));
    }
    if path.is_file() {
        if archive::is_zip_path(&path) {
            return Some(Location::Zip {
                archive: path,
                inner_dir: String::new(),
            });
        }
        if let Some(parent) = path.parent() {
            return Some(Location::Fs(parent.to_path_buf()));
        }
    }
    None
}

impl FinderView {
    pub(crate) fn new(
        cx: &mut Context<Self>,
        start_path: Option<PathBuf>,
        window_hwnd: isize,
    ) -> Self {
        let current_path = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let start_location =
            start_path.and_then(|path| resolve_start_location(&current_path, path));
        // The visible listings are read directly from the filesystem and the
        // search bar filters the current folder; no recursive FileIndex is
        // needed. Building one for huge roots like the Desktop could retain
        // hundreds of MB. A lightweight watcher observes the currently visible
        // folders and only bumps the refresh counter.
        remove_legacy_index_cache();

        let fs_change_counter = Arc::new(AtomicU64::new(0));
        let watcher = FsChangeWatcher::new(Arc::clone(&fs_change_counter)).ok();

        // Load tags (migra automáticamente los JSON legacy del directorio de trabajo)
        let tags_path = get_tags_path();
        migrate_cwd_file(&tags_path, ".rustexplorer_tags.json");
        migrate_cwd_file(&tags_path, ".finder_tags.json");
        let tag_store = TagStore::load(&tags_path).unwrap_or_default();

        let device_watcher = device_watcher();
        let settings = load_app_settings();
        let initial_view_mode = settings.view_mode.unwrap_or(ViewMode::Details);
        let initial_sort_mode = settings.sort_mode.unwrap_or(SortMode::Modified);
        let initial_sort_descending = settings.sort_descending.unwrap_or(true);
        let theme_preference = settings.theme;
        let resolved_theme = resolve_theme(theme_preference);
        let window_effect = settings.window_effect;
        let liquid_glass_settings = settings.liquid_glass;
        let language_preference = settings.language;
        let language = language_preference.resolve();
        set_language(language);
        let configured_start = settings.start_folder.as_ref().and_then(|path| {
            let resolved = if path.is_absolute() {
                path.clone()
            } else {
                current_path.join(path)
            };
            resolved.is_dir().then_some(Location::Fs(resolved))
        });
        let start_location = start_location.or(configured_start);
        let initial_location = match start_location.clone() {
            Some(location) => location,
            None => Location::Fs(current_path),
        };

        let mut view = Self {
            theme: palette_for_theme(resolved_theme, window_effect),
            search_input: TextInputState::new(String::new()),
            search_focused: false,
            current_listing: Vec::new(),
            cached_results: Vec::new(),
            status_text: SharedString::from(tr(Key::Ready)),
            focus_handle: cx.focus_handle(),
            tabs: vec![Tab::new_location(initial_location.clone())],
            active_tab: 0,
            dual_pane: false,
            active_pane: ActivePane::Left,
            right_path: PathBuf::from("C:\\"),
            right_history: vec![PathBuf::from("C:\\")],
            right_history_index: 0,
            right_results: Vec::new(),
            right_selected: HashSet::new(),
            view_mode: initial_view_mode,
            last_grid_columns: 1,
            theme_preference,
            resolved_theme,
            window_effect,
            applied_window_effect: None,
            liquid_glass_backdrop: None,
            liquid_glass_glows: None,
            liquid_glass_settings,
            liquid_color_slot: 0,
            glass_slider_drag: None,
            glass_slider_track_bounds: [
                Rc::new(RefCell::new(None)),
                Rc::new(RefCell::new(None)),
                Rc::new(RefCell::new(None)),
                Rc::new(RefCell::new(None)),
            ],
            language_preference,
            language,
            start_folder_setting: settings.start_folder.clone(),
            settings_start_edit: None,
            settings_error: None,
            last_browsing_location: initial_location,
            breadcrumb_drop_zones: Rc::new(RefCell::new(Vec::new())),
            recycle_items: Vec::new(),
            recycle_selected: HashSet::new(),
            recycle_error: None,
            recycle_confirm: None,
            update_cache: load_update_cache(),
            update_checking: false,
            update_downloading: false,
            update_progress: None,
            update_error: None,
            update_download_total: 0,
            update_download_received: Arc::new(AtomicU64::new(0)),
            last_search_query: String::new(),
            context_menu: ContextMenuState::default(),
            sidebar_menu: SidebarMenuState::default(),
            operation_mode: OperationMode::None,
            address_edit: None,
            caret_visible: true,
            rename_state: RenameState::default(),
            create_input: None,
            favorites: Self::load_favorites().unwrap_or_else(Self::default_favorites),
            fs_watcher: watcher,
            fs_change_counter,
            fs_change_seen: 0,
            fs_poll_stamps: Vec::new(),
            last_fs_poll: None,
            device_snapshot: device_watcher.snapshot,
            device_version: device_watcher.version,
            device_seen_version: 0,
            shell_items: HashMap::new(),
            preview_visible: false,
            preview_width: PREVIEW_DEFAULT_WIDTH,
            preview_resizing: false,
            preview_resize_start_x: 0.0,
            preview_resize_start_width: PREVIEW_DEFAULT_WIDTH,
            preview_content: None,
            preview_image: PreviewImageState::None,
            preview_path: None,
            pdf_page: 0,
            pdf_page_count: 0,
            undo_stack: UndoStack::default(),
            tag_store,
            progress_dialog: None,
            bulk_rename: BulkRenameState::default(),
            content_search: ContentSearchState::default(),
            left_scroll: UniformListScrollHandle::new(),
            left_grid_scroll: UniformListScrollHandle::new(),
            right_scroll: UniformListScrollHandle::new(),
            scrollbar_track_bounds: [
                std::rc::Rc::new(std::cell::RefCell::new(None)),
                std::rc::Rc::new(std::cell::RefCell::new(None)),
                std::rc::Rc::new(std::cell::RefCell::new(None)),
            ],
            scrollbar_drag: None,
            icon_cache: HashMap::new(),
            thumb_cache: HashMap::new(),
            pending_drop_images: Vec::new(),
            thumb_order: VecDeque::new(),
            thumb_generation: 0,
            thumb_service: ThumbnailService::new(),
            icon_scale: 1.0,
            sort_descending: initial_sort_descending,
            sort_mode: initial_sort_mode,
            sort_menu_visible: false,
            new_menu_visible: false,
            view_menu_visible: false,
            saved_left_scroll: Default::default(),
            saved_left_grid_scroll: Default::default(),
            saved_right_scroll: Default::default(),
            marquee: None,
            pointer_on_item: false,
            pointer_drag: None,
            file_drag: None,
            drag_source_hwnd: 0,
            drag_watch_generation: 0,
            folder_drag: None,
            window_drag: None,
        };

        view.update_directory_listing();
        view.sync_fs_change_watcher();
        cleanup_update_temp();
        view.check_for_updates_if_due(false, cx);
        // Re-check periodically: actual network requests only happen when the
        // persisted 24-hour interval has elapsed (or from the Settings button).
        cx.spawn(async move |this, cx| loop {
            cx.background_executor()
                .timer(std::time::Duration::from_secs(60))
                .await;
            let updated = this.update(cx, |view, cx| {
                view.check_for_updates_if_due(false, cx);
            });
            if updated.is_err() {
                break;
            }
        })
        .detach();

        // Trim the working set once when the window gets minimized; this does not
        // touch our caches (only releases idle OS working-set pages).
        if window_hwnd != 0 {
            cx.spawn(async move |this, cx| {
                let mut was_iconic = false;
                loop {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(500))
                        .await;
                    let iconic = window_is_iconic(window_hwnd);
                    if iconic && !was_iconic {
                        trim_process_working_set();
                    }
                    was_iconic = iconic;
                    if this.update(cx, |_, _| {}).is_err() {
                        break;
                    }
                }
            })
            .detach();
        }

        // Blink the caret of whichever text input currently has focus.
        cx.spawn(async move |this, cx| loop {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(500))
                .await;
            let updated = this.update(cx, |view, cx| {
                if view.any_text_input_focused() {
                    view.caret_visible = !view.caret_visible;
                    cx.notify();
                } else {
                    view.caret_visible = true;
                }
            });
            if updated.is_err() {
                break;
            }
        })
        .detach();

        // Keep the watcher pointed at the visible folders, poll a lightweight
        // fallback (directory modified times), and refresh the visible listings
        // when external changes arrive.
        cx.spawn(async move |this, cx| loop {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(250))
                .await;
            let updated = this.update(cx, |view, cx| {
                view.sync_fs_change_watcher();
                if view.poll_fs_watch_fallback() {
                    view.fs_change_counter.fetch_add(1, Ordering::Relaxed);
                }
                let current = view.fs_change_counter.load(Ordering::Relaxed);
                if view.fs_change_seen == current {
                    return;
                }
                if view.file_drag.as_ref().is_some_and(|drag| drag.dragging)
                    || view.folder_drag.as_ref().is_some_and(|drag| drag.dragging)
                    || view.window_drag.is_some()
                    || view.preview_resizing
                {
                    // Try again on the next tick once the interaction finishes.
                    return;
                }
                view.fs_change_seen = current;
                view.refresh_after_filesystem_change(cx);
            });
            if updated.is_err() {
                break;
            }
        })
        .detach();

        // Poll the device watcher and sync drives / phones into the sidebar.
        let device_snapshot = Arc::clone(&view.device_snapshot);
        let device_version = Arc::clone(&view.device_version);
        cx.spawn(async move |this, cx| loop {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(250))
                .await;
            let current = device_version.load(Ordering::Relaxed);
            let updated = this.update(cx, |view, cx| {
                if view.device_seen_version == current {
                    return;
                }
                view.device_seen_version = current;
                let snapshot = device_snapshot
                    .lock()
                    .map(|guard| guard.clone())
                    .unwrap_or_default();
                view.sync_sidebar_devices(&snapshot, cx);
            });
            if updated.is_err() {
                break;
            }
        })
        .detach();

        // Follow Windows light/dark mode while the preference is "System".
        cx.spawn(async move |this, cx| loop {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(2000))
                .await;
            let updated = this.update(cx, |view, cx| {
                view.refresh_system_theme_if_needed(cx);
                view.refresh_system_language_if_needed(cx);
            });
            if updated.is_err() {
                break;
            }
        })
        .detach();

        view
    }

    pub(crate) fn refresh_system_theme_if_needed(&mut self, cx: &mut Context<Self>) {
        if self.theme_preference != ThemePreference::System {
            return;
        }
        let resolved = detect_system_theme();
        if resolved != self.resolved_theme {
            self.resolved_theme = resolved;
            self.theme = palette_for_theme(resolved, self.window_effect);
            cx.notify();
        }
    }

    pub(crate) fn refresh_system_language_if_needed(&mut self, cx: &mut Context<Self>) {
        if self.language_preference != LanguagePreference::System {
            return;
        }
        let resolved = detect_system_language();
        if resolved != self.language {
            self.language = resolved;
            set_language(resolved);
            self.refresh_tab_titles();
            self.status_text = SharedString::from(tr(Key::Ready));
            cx.notify();
        }
    }

    fn active_fs_watch_dirs(&self) -> Vec<PathBuf> {
        let mut dirs = Vec::new();
        match &self.active_tab().location {
            Location::Fs(path) if path.is_dir() => dirs.push(path.clone()),
            Location::Zip { archive, .. } => {
                if let Some(parent) = archive.parent() {
                    if !parent.as_os_str().is_empty() && parent.is_dir() {
                        dirs.push(parent.to_path_buf());
                    }
                }
            }
            Location::Fs(_)
            | Location::Shell { .. }
            | Location::Settings
            | Location::RecycleBin => {}
        }
        if self.dual_pane && self.right_path.is_dir() {
            dirs.push(self.right_path.clone());
        }
        dirs
    }

    fn sync_fs_change_watcher(&mut self) {
        let dirs = self.active_fs_watch_dirs();
        if let Some(watcher) = self.fs_watcher.as_mut() {
            let failed = watcher.set_paths(&dirs);
            if !failed.is_empty() {
                tracing::debug!("Could not watch folders: {:?}", failed);
            }
        }
    }

    /// Lightweight fallback for filesystems where notify fails: compare each
    /// visible folder's modified timestamp once per second.
    fn poll_fs_watch_fallback(&mut self) -> bool {
        const POLL_INTERVAL: std::time::Duration = std::time::Duration::from_millis(1000);
        let now = std::time::Instant::now();
        if let Some(last) = self.last_fs_poll {
            if now.duration_since(last) < POLL_INTERVAL {
                return false;
            }
        }
        self.last_fs_poll = Some(now);
        let dirs = self.active_fs_watch_dirs();
        let mut changed = false;
        let mut next_stamps = Vec::with_capacity(dirs.len());
        for dir in dirs {
            let modified = std::fs::metadata(&dir)
                .and_then(|meta| meta.modified())
                .ok();
            if let Some((_, previous)) = self.fs_poll_stamps.iter().find(|(path, _)| path == &dir) {
                if previous != &modified {
                    changed = true;
                }
            }
            next_stamps.push((dir, modified));
        }
        self.fs_poll_stamps = next_stamps;
        changed
    }

    fn active_tab(&self) -> &Tab {
        &self.tabs[self.active_tab]
    }
    fn active_tab_mut(&mut self) -> &mut Tab {
        &mut self.tabs[self.active_tab]
    }
    fn current_location(&self) -> Location {
        self.active_tab().location.clone()
    }
    fn in_zip(&self) -> Option<(PathBuf, String)> {
        match &self.active_tab().location {
            Location::Zip { archive, inner_dir } => Some((archive.clone(), inner_dir.clone())),
            Location::Fs(_)
            | Location::Shell { .. }
            | Location::Settings
            | Location::RecycleBin => None,
        }
    }
    pub(crate) fn in_shell(&self) -> bool {
        matches!(self.active_tab().location, Location::Shell { .. })
    }
    /// True when the active operations pane is the left pane and it is a
    /// portable-device location (the right dual pane is always filesystem).
    pub(crate) fn active_left_is_shell(&self) -> bool {
        self.in_shell() && !(self.dual_pane && self.active_pane == ActivePane::Right)
    }
    pub(crate) fn shell_crumbs(&self) -> Option<Vec<ShellCrumb>> {
        match &self.active_tab().location {
            Location::Shell { crumbs } => Some(crumbs.clone()),
            _ => None,
        }
    }
    /// Folder of the active pane for filesystem operations (right dual pane
    /// uses its own folder even when the left pane is a shell/ZIP location).
    pub(crate) fn active_directory_path(&self) -> PathBuf {
        if self.dual_pane && self.active_pane == ActivePane::Right {
            self.right_path.clone()
        } else {
            self.current_path()
        }
    }
    fn current_path(&self) -> PathBuf {
        match &self.active_tab().location {
            Location::Fs(path) => path.clone(),
            Location::Zip { archive, .. } => archive
                .parent()
                .map(|parent| parent.to_path_buf())
                .unwrap_or_else(|| archive.clone()),
            Location::Shell { .. } | Location::Settings | Location::RecycleBin => PathBuf::new(),
        }
    }
    fn current_selected(&self) -> &HashSet<String> {
        &self.active_tab().selected_files
    }
    fn current_selected_mut(&mut self) -> &mut HashSet<String> {
        &mut self.tabs[self.active_tab].selected_files
    }

    // ─── Directory listing ────────────────────────────────────
}
