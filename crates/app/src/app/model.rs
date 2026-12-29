use super::*;
use crate::progress::TaskProgress;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
pub(crate) enum ThumbState {
    Loading,
    Ready(Arc<RenderImage>),
    Failed,
}

pub(crate) enum PreviewImageState {
    None,
    Loading,
    Ready(Arc<RenderImage>),
    Failed,
}

// ─── View modes ───────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ViewMode {
    Details,
    Grid,
}

/// User-selectable theme preference.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ThemePreference {
    Dark,
    Light,
    #[default]
    System,
}

impl ThemePreference {
    pub(crate) fn label(self) -> &'static str {
        match self {
            ThemePreference::Dark => "Dark",
            ThemePreference::Light => "Light",
            ThemePreference::System => "System",
        }
    }
}

/// Concrete palette currently applied (after resolving `System`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ResolvedTheme {
    Dark,
    Light,
}

/// Window backdrop and surface treatment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub(crate) enum WindowEffect {
    #[default]
    Standard,
    LiquidGlass,
}

impl WindowEffect {
    pub(crate) fn label(self) -> &'static str {
        match self {
            WindowEffect::Standard => "standard",
            WindowEffect::LiquidGlass => "liquid_glass",
        }
    }
}

/// Default Aurora palette for the Liquid Glass backdrop.
pub(crate) const DEFAULT_GLASS_COLORS: [[u8; 3]; 4] = [
    [255, 31, 107],
    [15, 184, 255],
    [115, 71, 255],
    [255, 107, 51],
];

fn default_glass_colors() -> [[u8; 3]; 4] {
    DEFAULT_GLASS_COLORS
}

fn default_glass_intensity() -> f32 {
    72.0
}

/// Customizable colors and intensity settings for Liquid Glass.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct LiquidGlassSettings {
    #[serde(default = "default_glass_colors")]
    pub(crate) colors: [[u8; 3]; 4],
    #[serde(default = "default_glass_intensity")]
    pub(crate) intensity: f32,
}

impl Default for LiquidGlassSettings {
    fn default() -> Self {
        Self {
            colors: DEFAULT_GLASS_COLORS,
            intensity: default_glass_intensity(),
        }
    }
}

/// Persistent application preferences (`%LOCALAPPDATA%\RustExplorer\settings.json`).
#[derive(Clone, Serialize, Deserialize, Default)]
pub(crate) struct AppSettings {
    #[serde(default)]
    pub(crate) view_mode: Option<ViewMode>,
    #[serde(default)]
    pub(crate) theme: ThemePreference,
    /// UI language preference (`System` follows the Windows display language).
    #[serde(default)]
    pub(crate) language: LanguagePreference,
    /// Folder opened on startup when no CLI path argument is provided.
    #[serde(default)]
    pub(crate) start_folder: Option<PathBuf>,
    /// Remembered sort column (`None` defaults to Modified date).
    #[serde(default)]
    pub(crate) sort_mode: Option<SortMode>,
    /// Remembered sort direction (`None` defaults to descending).
    #[serde(default)]
    pub(crate) sort_descending: Option<bool>,
    /// Window backdrop and glass treatment.
    #[serde(default)]
    pub(crate) window_effect: WindowEffect,
    /// Colors, intensity and speed for Liquid Glass.
    #[serde(default)]
    pub(crate) liquid_glass: LiquidGlassSettings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum SortMode {
    Name,
    Type,
    Modified,
    Size,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ActivePane {
    Left,
    Right,
}

#[derive(Clone, Copy)]
pub(crate) struct MarqueeState {
    pub(crate) start: gpui::Point<gpui::Pixels>,
    pub(crate) current: gpui::Point<gpui::Pixels>,
    pub(crate) pane: ActivePane,
    pub(crate) started_on_item: bool,
    pub(crate) dragging: bool,
}

/// Which file list owns a custom vertical scrollbar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ScrollbarTarget {
    LeftDetails,
    LeftGrid,
    Right,
}

impl ScrollbarTarget {
    pub(crate) fn index(self) -> usize {
        match self {
            Self::LeftDetails => 0,
            Self::LeftGrid => 1,
            Self::Right => 2,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct ScrollbarGeometry {
    pub(crate) max_scroll: f32,
    pub(crate) thumb_top: f32,
    pub(crate) thumb_height: f32,
}

pub(crate) struct ScrollbarDragState {
    pub(crate) target: ScrollbarTarget,
    pub(crate) track_bounds: gpui::Bounds<gpui::Pixels>,
    pub(crate) thumb_height: f32,
    pub(crate) grab_offset: f32,
    pub(crate) max_scroll: f32,
}

/// Sliders in Settings -> Liquid Glass colors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GlassSlider {
    Red,
    Green,
    Blue,
    Intensity,
}

impl GlassSlider {
    pub(crate) fn index(self) -> usize {
        match self {
            GlassSlider::Red => 0,
            GlassSlider::Green => 1,
            GlassSlider::Blue => 2,
            GlassSlider::Intensity => 3,
        }
    }

    pub(crate) fn is_color_channel(self) -> bool {
        matches!(
            self,
            GlassSlider::Red | GlassSlider::Green | GlassSlider::Blue
        )
    }
}

pub(crate) struct GlassSliderDragState {
    pub(crate) slider: GlassSlider,
    pub(crate) track_bounds: gpui::Bounds<gpui::Pixels>,
}

#[derive(Clone)]
pub(crate) struct FolderDragState {
    pub(crate) path: String,
    pub(crate) name: String,
    pub(crate) from_index: Option<usize>,
    pub(crate) start: gpui::Point<gpui::Pixels>,
    pub(crate) current: gpui::Point<gpui::Pixels>,
    pub(crate) dragging: bool,
}

/// Payload captured on left mouse-down over a file-list row, before the drag threshold is crossed.
#[derive(Clone)]
pub(crate) struct PointerDrag {
    pub(crate) path: String,
    pub(crate) name: String,
    pub(crate) is_dir: bool,
    pub(crate) pane: ActivePane,
    pub(crate) was_selected: bool,
}

/// Action performed when dropping dragged items (Explorer-style modifier + volume rules).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum DragEffect {
    Copy,
    Move,
}

impl DragEffect {
    pub(crate) fn label(self) -> &'static str {
        match self {
            DragEffect::Copy => tr(Key::DragBadgeCopy),
            DragEffect::Move => tr(Key::DragBadgeMove),
        }
    }
}

/// Resolved drop folder: a real filesystem path or a portable shell folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum DropFolder {
    Local(PathBuf),
    Shell { target: String, pidl: Vec<u8> },
}

/// Captured screen-space bounds of an address-bar breadcrumb segment, used to
/// resolve drops onto ancestor folders while dragging.
#[derive(Clone)]
pub(crate) struct BreadcrumbDropZone {
    pub(crate) target: Location,
    pub(crate) label: String,
    pub(crate) bounds: gpui::Bounds<gpui::Pixels>,
}

/// Resolved drop location under the pointer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum DropDestination {
    /// A local folder row/card.
    Folder(PathBuf),
    /// A folder row/card inside a portable device (MTP phone, etc.).
    ShellFolder { target: String, pidl: Vec<u8> },
    /// An address-bar breadcrumb segment: drop into this ancestor location.
    Breadcrumb { folder: DropFolder, label: String },
    /// Empty area of a file pane (left or right): drop into that pane's current folder.
    Pane(ActivePane),
    /// A sidebar favorite row (index into `favorites`).
    SidebarFavorite(usize),
    /// Inserting a single dragged folder into the pinned favorites list at this index.
    SidebarPin(usize),
}

/// Active in-app drag of one or more files/folders from a file list.
#[derive(Clone)]
pub(crate) struct FileDragState {
    pub(crate) paths: Vec<PathBuf>,
    pub(crate) label: String,
    pub(crate) source_pane: ActivePane,
    /// True when the dragged items are portable shell entries (parsed from
    /// `shell_items`); false when `paths` are filesystem paths.
    pub(crate) source_shell: bool,
    /// When the drag started on an unselected item, select only it once dragging begins.
    pub(crate) select_only: Option<String>,
    pub(crate) start: gpui::Point<gpui::Pixels>,
    pub(crate) current: gpui::Point<gpui::Pixels>,
    pub(crate) dragging: bool,
    pub(crate) hover: Option<DropDestination>,
    pub(crate) effect: Option<DragEffect>,
}

/// Manual drag of the frameless window by its title bar (tab strip).
#[derive(Clone, Copy)]
pub(crate) struct WindowDragState {
    pub(crate) start_cursor: (f32, f32),
    pub(crate) start_window: (i32, i32),
    pub(crate) anchored: bool,
    pub(crate) restoring: bool,
    pub(crate) moved: bool,
    pub(crate) grab_ratio_x: f32,
    pub(crate) grab_offset_y: f32,
}

// ─── Tab ──────────────────────────────────────────────────────

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ShellCrumb {
    pub(crate) title: String,
    /// Absolute shell parsing name for this folder.
    pub(crate) target: String,
    /// Absolute PIDL bytes (session-local shell identifier).
    pub(crate) pidl: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Location {
    Fs(PathBuf),
    Zip {
        archive: PathBuf,
        inner_dir: String,
    },
    /// Virtual folder inside a portable shell device (MTP phone, etc.).
    Shell {
        crumbs: Vec<ShellCrumb>,
    },
    /// Built-in Settings page opened as a tab.
    Settings,
    /// Built-in Windows Recycle Bin page opened as a tab.
    RecycleBin,
}

impl Location {
    pub(crate) fn display_title(&self) -> String {
        match self {
            Location::Fs(path) => path
                .file_name()
                .map(|name| {
                    let name = name.to_string_lossy();
                    super::favorite_display_name(&name, path)
                })
                .unwrap_or_else(|| path.to_string_lossy().to_string()),
            Location::Zip { archive, inner_dir } => {
                if inner_dir.is_empty() {
                    archive
                        .file_name()
                        .map(|name| name.to_string_lossy().to_string())
                        .unwrap_or_else(|| archive.to_string_lossy().to_string())
                } else {
                    inner_dir
                        .rsplit('/')
                        .next()
                        .unwrap_or(inner_dir)
                        .to_string()
                }
            }
            Location::Shell { crumbs } => crumbs
                .last()
                .map(|crumb| crumb.title.clone())
                .unwrap_or_else(|| tr(Key::PortableDevice).to_string()),
            Location::Settings => tr(Key::Settings).to_string(),
            Location::RecycleBin => tr(Key::RecycleBin).to_string(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BreadcrumbPart {
    pub(crate) label: String,
    pub(crate) target: Location,
}

fn fs_breadcrumb_parts(path: &std::path::Path) -> Vec<BreadcrumbPart> {
    let mut parts = Vec::new();
    let mut accumulated = PathBuf::new();
    let mut previous_was_prefix = false;
    for component in path.components() {
        accumulated.push(component.as_os_str());
        let is_root_after_prefix =
            previous_was_prefix && matches!(component, std::path::Component::RootDir);
        previous_was_prefix = matches!(component, std::path::Component::Prefix(_));
        if is_root_after_prefix {
            // e.g. "C:\": keep the drive crumb as the single root entry.
            continue;
        }
        let target_path = if matches!(component, std::path::Component::Prefix(_)) {
            let mut root = accumulated.clone();
            root.push(std::path::MAIN_SEPARATOR.to_string());
            root
        } else {
            accumulated.clone()
        };
        parts.push(BreadcrumbPart {
            label: component.as_os_str().to_string_lossy().to_string(),
            target: Location::Fs(target_path),
        });
    }
    parts
}

/// Breadcrumb labels paired with the location each segment navigates to.
pub(crate) fn build_breadcrumb_parts(location: &Location) -> Vec<BreadcrumbPart> {
    let mut parts = Vec::new();
    match location {
        Location::Fs(path) => parts = fs_breadcrumb_parts(path),
        Location::Zip { archive, inner_dir } => {
            if let Some(parent) = archive.parent() {
                parts = fs_breadcrumb_parts(parent);
            }
            let archive_name = archive
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_else(|| archive.to_string_lossy().to_string());
            parts.push(BreadcrumbPart {
                label: archive_name,
                target: Location::Zip {
                    archive: archive.clone(),
                    inner_dir: String::new(),
                },
            });
            let mut accumulated_inner = String::new();
            for part in inner_dir.split('/').filter(|part| !part.is_empty()) {
                if !accumulated_inner.is_empty() {
                    accumulated_inner.push('/');
                }
                accumulated_inner.push_str(part);
                parts.push(BreadcrumbPart {
                    label: part.to_string(),
                    target: Location::Zip {
                        archive: archive.clone(),
                        inner_dir: accumulated_inner.clone(),
                    },
                });
            }
        }
        Location::Shell { crumbs } => {
            for (index, crumb) in crumbs.iter().enumerate() {
                parts.push(BreadcrumbPart {
                    label: crumb.title.clone(),
                    target: Location::Shell {
                        crumbs: crumbs[..=index].to_vec(),
                    },
                });
            }
        }
        Location::Settings | Location::RecycleBin => {}
    }
    parts
}

pub(crate) struct Tab {
    pub(crate) title: SharedString,
    pub(crate) location: Location,
    pub(crate) history: Vec<Location>,
    pub(crate) history_index: usize,
    pub(crate) selected_files: HashSet<String>,
}

impl Tab {
    pub(crate) fn new(path: PathBuf) -> Self {
        Self::new_location(Location::Fs(path))
    }

    pub(crate) fn new_location(location: Location) -> Self {
        let title = SharedString::from(location.display_title());
        Self {
            title,
            location: location.clone(),
            history: vec![location],
            history_index: 0,
            selected_files: HashSet::new(),
        }
    }

    pub(crate) fn navigate_to_location(&mut self, new_location: Location) {
        if new_location == self.location {
            return;
        }
        if self.history_index + 1 < self.history.len() {
            self.history.truncate(self.history_index + 1);
        }
        self.history.push(new_location.clone());
        self.history_index = self.history.len() - 1;
        self.location = new_location;
        self.selected_files.clear();
        self.update_title();
    }

    pub(crate) fn go_back(&mut self) -> bool {
        if self.history_index > 0 {
            self.history_index -= 1;
            self.location = self.history[self.history_index].clone();
            self.selected_files.clear();
            self.update_title();
            true
        } else {
            false
        }
    }

    pub(crate) fn go_forward(&mut self) -> bool {
        if self.history_index + 1 < self.history.len() {
            self.history_index += 1;
            self.location = self.history[self.history_index].clone();
            self.selected_files.clear();
            self.update_title();
            true
        } else {
            false
        }
    }

    pub(crate) fn go_up(&mut self) -> bool {
        match self.location.clone() {
            Location::Fs(path) => {
                if let Some(parent) = path.parent().map(|p| p.to_path_buf()) {
                    self.navigate_to_location(Location::Fs(parent));
                    true
                } else {
                    false
                }
            }
            Location::Zip { archive, inner_dir } => {
                if inner_dir.is_empty() {
                    if let Some(parent) = archive.parent().map(|p| p.to_path_buf()) {
                        self.navigate_to_location(Location::Fs(parent));
                        true
                    } else {
                        false
                    }
                } else {
                    let parent_inner = inner_dir
                        .rfind('/')
                        .map(|index| inner_dir[..index].to_string())
                        .unwrap_or_default();
                    self.navigate_to_location(Location::Zip {
                        archive,
                        inner_dir: parent_inner,
                    });
                    true
                }
            }
            Location::Shell { mut crumbs } => {
                if crumbs.len() > 1 {
                    crumbs.pop();
                    self.navigate_to_location(Location::Shell { crumbs });
                    true
                } else {
                    false
                }
            }
            Location::Settings | Location::RecycleBin => false,
        }
    }

    pub(crate) fn update_title(&mut self) {
        self.title = SharedString::from(self.location.display_title());
    }
}

// ─── Favorite ─────────────────────────────────────────────────

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Favorite {
    pub(crate) name: String,
    pub(crate) path: PathBuf,
    pub(crate) icon: String,
    #[serde(default)]
    pub(crate) pinned: bool,
    /// Shell parsing name for portable devices (MTP phones, etc.) that have no
    /// filesystem path. Not persisted to pinned.json.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) shell_target: Option<String>,
}

// ─── Context Menu ─────────────────────────────────────────────

#[derive(Clone)]
pub(crate) enum ContextMenuAction {
    Open,
    OpenInNewTab,
    OpenWith,
    ExtractHere,
    Compress(archive::CompressFormat),
    OpenTerminal(TerminalKind),
    PinToSidebar,
    UnpinFromSidebar,
    Copy,
    Cut,
    Paste,
    Delete,
    Rename,
    NewFolder,
    NewFile,
    Properties,
    CopyPath,
    TagRed,
    TagOrange,
    TagYellow,
    TagGreen,
    TagBlue,
    TagPurple,
    TagRemove,
    BulkRename,
    SearchContent,
}

/// Actions triggered from the Explorer-style top command bar.
#[derive(Clone, Copy)]
pub(crate) enum ToolbarAction {
    Back,
    Forward,
    Up,
    Refresh,
    NewFolder,
    NewFile,
    Cut,
    Copy,
    Paste,
    Rename,
    Delete,
    ToggleSortMenu,
    SetSortName,
    SetSortType,
    SetSortModified,
    SetSortSize,
    SetSortAscending,
    SetSortDescending,
    ViewDetails,
    ViewGrid,
    SelectAll,
    TogglePreview,
    ToggleDualPane,
    Undo,
    Redo,
    ToggleNewMenu,
    ToggleViewMenu,
}

pub(crate) struct ContextMenuState {
    pub(crate) visible: bool,
    pub(crate) x: gpui::Pixels,
    pub(crate) y: gpui::Pixels,
    pub(crate) target_path: Option<String>,
    pub(crate) target_is_dir: bool,
    /// Compress submenu open state and anchor Y (window coordinates).
    pub(crate) compress_submenu_open: bool,
    pub(crate) compress_submenu_y: f32,
}

pub(crate) struct ProgressDialogState {
    pub(crate) title: String,
    pub(crate) detail: String,
    pub(crate) progress: Arc<TaskProgress>,
    pub(crate) started: std::time::Instant,
    pub(crate) visible_after: std::time::Instant,
}

impl ProgressDialogState {
    pub(crate) fn immediate(title: String, detail: String, progress: Arc<TaskProgress>) -> Self {
        let now = std::time::Instant::now();
        Self {
            title,
            detail,
            progress,
            started: now,
            visible_after: now,
        }
    }

    /// Delay showing the dialog slightly so very fast operations do not flash
    /// a modal over the window.
    pub(crate) fn delayed(title: String, detail: String, progress: Arc<TaskProgress>) -> Self {
        let now = std::time::Instant::now();
        Self {
            title,
            detail,
            progress,
            started: now,
            visible_after: now + std::time::Duration::from_millis(150),
        }
    }

    pub(crate) fn is_visible(&self) -> bool {
        std::time::Instant::now() >= self.visible_after
    }
}

impl Default for ContextMenuState {
    fn default() -> Self {
        Self {
            visible: false,
            x: gpui::px(0.0),
            y: gpui::px(0.0),
            target_path: None,
            target_is_dir: false,
            compress_submenu_open: false,
            compress_submenu_y: 0.0,
        }
    }
}

/// Actions of the sidebar (favorites) context menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SidebarMenuAction {
    OpenInNewTab,
    OpenInNewWindow,
    CopyPath,
    Unpin,
    Properties,
}

pub(crate) struct SidebarMenuState {
    pub(crate) visible: bool,
    pub(crate) x: gpui::Pixels,
    pub(crate) y: gpui::Pixels,
    pub(crate) favorite_index: usize,
}

impl Default for SidebarMenuState {
    fn default() -> Self {
        Self {
            visible: false,
            x: gpui::px(0.0),
            y: gpui::px(0.0),
            favorite_index: 0,
        }
    }
}

// ─── Operation State ──────────────────────────────────────────

#[derive(Clone)]
pub(crate) struct ShellClipItem {
    pub(crate) target: String,
    pub(crate) pidl: Vec<u8>,
}

pub(crate) enum OperationMode {
    None,
    Copy(Vec<PathBuf>),
    Cut(Vec<PathBuf>),
    CopyShell(Vec<ShellClipItem>),
    CutShell(Vec<ShellClipItem>),
}

// ─── Rename / Create / Bulk Rename ───────────────────────────

/// Reusable single-line text input state used by every editable field in the app.
/// Clones share scroll/bounds handles so render snapshots and event handlers see
/// the same viewport information.
#[derive(Clone)]
pub(crate) struct TextInputState {
    pub(crate) text: String,
    pub(crate) cursor: usize,
    /// Anchor of an extended selection; when it differs from `cursor` the range
    /// in between is highlighted.
    pub(crate) selection_anchor: Option<usize>,
    /// Mouse drag anchor while the left button stays pressed.
    pub(crate) drag_anchor: Option<usize>,
    /// Horizontal scroll offset (px) shared between snapshots.
    pub(crate) scroll_offset: Rc<Cell<f32>>,
    /// Window-space bounds of the editable text viewport, updated at prepaint.
    pub(crate) bounds: Rc<RefCell<Option<gpui::Bounds<gpui::Pixels>>>>,
}

impl Default for TextInputState {
    fn default() -> Self {
        Self::new(String::new())
    }
}

impl TextInputState {
    pub(crate) fn new(text: impl Into<String>) -> Self {
        let text = text.into();
        let cursor = text.len();
        Self {
            text,
            cursor,
            selection_anchor: None,
            drag_anchor: None,
            scroll_offset: Rc::new(Cell::new(0.0)),
            bounds: Rc::new(RefCell::new(None)),
        }
    }

    pub(crate) fn selected_all(text: impl Into<String>) -> Self {
        let mut state = Self::new(text);
        state.select_all();
        state
    }

    pub(crate) fn reset(&mut self, text: impl Into<String>) {
        self.text = text.into();
        self.cursor = self.text.len();
        self.selection_anchor = None;
        self.drag_anchor = None;
        self.scroll_offset.set(0.0);
    }

    pub(crate) fn clear(&mut self) {
        self.reset(String::new());
    }

    pub(crate) fn clamp(&mut self) {
        self.cursor = clamp_char_boundary(&self.text, self.cursor);
        self.selection_anchor = self
            .selection_anchor
            .map(|anchor| clamp_char_boundary(&self.text, anchor));
        self.drag_anchor = self
            .drag_anchor
            .map(|anchor| clamp_char_boundary(&self.text, anchor));
    }

    pub(crate) fn selection_range(&self) -> Option<(usize, usize)> {
        let anchor = self.selection_anchor?;
        let a = clamp_char_boundary(&self.text, anchor);
        let b = clamp_char_boundary(&self.text, self.cursor);
        let (start, end) = if a <= b { (a, b) } else { (b, a) };
        (start < end).then_some((start, end))
    }

    pub(crate) fn selected_text(&self) -> Option<&str> {
        let (start, end) = self.selection_range()?;
        Some(&self.text[start..end])
    }

    pub(crate) fn select_all(&mut self) {
        self.clamp();
        self.cursor = self.text.len();
        self.selection_anchor = (!self.text.is_empty()).then_some(0);
        self.drag_anchor = None;
    }

    /// Remove the selected range, collapsing the caret to its start.
    pub(crate) fn delete_selection(&mut self) -> bool {
        if let Some((start, end)) = self.selection_range() {
            self.text.replace_range(start..end, "");
            self.cursor = start;
            self.selection_anchor = None;
            self.drag_anchor = None;
            return true;
        }
        false
    }

    /// Replace the selected range (if any) with `insert` at the caret.
    pub(crate) fn insert_text(&mut self, insert: &str) {
        self.clamp();
        self.delete_selection();
        self.text.insert_str(self.cursor, insert);
        self.cursor += insert.len();
        self.selection_anchor = None;
        self.drag_anchor = None;
    }

    pub(crate) fn cut_selection(&mut self) -> Option<String> {
        let selected = self.selected_text()?.to_string();
        self.delete_selection();
        Some(selected)
    }

    pub(crate) fn backspace(&mut self) -> bool {
        self.clamp();
        if self.delete_selection() {
            return true;
        }
        if self.cursor > 0 {
            let prev = prev_char_boundary(&self.text, self.cursor);
            self.text.replace_range(prev..self.cursor, "");
            self.cursor = prev;
            self.selection_anchor = None;
            return true;
        }
        false
    }

    pub(crate) fn delete_forward(&mut self) -> bool {
        self.clamp();
        if self.delete_selection() {
            return true;
        }
        if self.cursor < self.text.len() {
            let next = next_char_boundary(&self.text, self.cursor);
            self.text.replace_range(self.cursor..next, "");
            self.selection_anchor = None;
            return true;
        }
        false
    }

    pub(crate) fn move_left(&mut self, shift: bool, control: bool) -> bool {
        self.clamp();
        if !shift {
            if let Some((start, _)) = self.selection_range() {
                self.cursor = start;
                self.selection_anchor = None;
                self.drag_anchor = None;
                return true;
            }
        }
        let old = self.cursor;
        let next = if control {
            address_word_left(&self.text, old)
        } else {
            prev_char_boundary(&self.text, old)
        };
        self.cursor = next;
        self.selection_anchor = if shift {
            Some(self.selection_anchor.unwrap_or(old))
        } else {
            None
        };
        self.drag_anchor = None;
        next != old
    }

    pub(crate) fn move_right(&mut self, shift: bool, control: bool) -> bool {
        self.clamp();
        if !shift {
            if let Some((_, end)) = self.selection_range() {
                self.cursor = end;
                self.selection_anchor = None;
                self.drag_anchor = None;
                return true;
            }
        }
        let old = self.cursor;
        let next = if control {
            address_word_right(&self.text, old)
        } else {
            next_char_boundary(&self.text, old)
        };
        self.cursor = next;
        self.selection_anchor = if shift {
            Some(self.selection_anchor.unwrap_or(old))
        } else {
            None
        };
        self.drag_anchor = None;
        next != old
    }

    pub(crate) fn move_home(&mut self, shift: bool) -> bool {
        self.clamp();
        let old = self.cursor;
        let had_selection = self.selection_range().is_some();
        self.cursor = 0;
        self.selection_anchor = if shift {
            Some(self.selection_anchor.unwrap_or(old))
        } else {
            None
        };
        self.drag_anchor = None;
        old != 0 || (had_selection && !shift)
    }

    pub(crate) fn move_end(&mut self, shift: bool) -> bool {
        self.clamp();
        let old = self.cursor;
        let had_selection = self.selection_range().is_some();
        self.cursor = self.text.len();
        self.selection_anchor = if shift {
            Some(self.selection_anchor.unwrap_or(old))
        } else {
            None
        };
        self.drag_anchor = None;
        old != self.text.len() || (had_selection && !shift)
    }

    /// Map a click into the editable area to a byte offset, setting the caret
    /// and either clearing or extending the selection.
    pub(crate) fn mouse_down_at(&mut self, index: usize, shift: bool, click_count: usize) {
        self.clamp();
        let index = clamp_char_boundary(&self.text, index);
        if click_count >= 2 {
            // Double click selects the word under the pointer (punctuation and
            // path separators act as boundaries). Clicking a separator just
            // places the caret.
            let is_word = |ch: char| !ch.is_whitespace() && ch != '\\' && ch != '/';
            let mut start = index;
            while start > 0 {
                let prev = prev_char_boundary(&self.text, start);
                let Some(ch) = self.text[prev..start].chars().next() else {
                    break;
                };
                if !is_word(ch) {
                    break;
                }
                start = prev;
            }
            let mut end = index;
            while end < self.text.len() {
                let next = next_char_boundary(&self.text, end);
                let Some(ch) = self.text[end..next].chars().next() else {
                    break;
                };
                if !is_word(ch) {
                    break;
                }
                end = next;
            }
            self.drag_anchor = None;
            if start < end {
                self.cursor = end;
                self.selection_anchor = Some(start);
            } else {
                self.cursor = index;
                self.selection_anchor = None;
            }
            return;
        }
        let old = self.cursor;
        self.cursor = index;
        if shift {
            self.selection_anchor = Some(self.selection_anchor.unwrap_or(old));
            self.drag_anchor = self.selection_anchor;
        } else {
            self.selection_anchor = None;
            self.drag_anchor = Some(index);
        }
    }

    pub(crate) fn mouse_drag_to(&mut self, index: usize) {
        let Some(anchor) = self.drag_anchor else {
            return;
        };
        self.clamp();
        let index = clamp_char_boundary(&self.text, index);
        self.cursor = index;
        self.selection_anchor = (index != anchor).then_some(anchor);
    }

    /// Delete the word before the caret (Ctrl+Backspace). Returns true if anything changed.
    pub(crate) fn delete_word_backward(&mut self) -> bool {
        self.clamp();
        let start = address_word_left(&self.text, self.cursor);
        if start < self.cursor {
            self.text.replace_range(start..self.cursor, "");
            self.cursor = start;
            self.selection_anchor = None;
            true
        } else {
            false
        }
    }

    /// Delete the word after the caret (Ctrl+Delete). Returns true if anything changed.
    pub(crate) fn delete_word_forward(&mut self) -> bool {
        self.clamp();
        let end = address_word_right(&self.text, self.cursor);
        if end > self.cursor {
            self.text.replace_range(self.cursor..end, "");
            self.selection_anchor = None;
            true
        } else {
            false
        }
    }

    fn insert_at_cursor(&mut self, insert: &str) {
        self.clamp();
        self.delete_selection();
        self.text.insert_str(self.cursor, insert);
        self.cursor += insert.len();
        self.selection_anchor = None;
        self.drag_anchor = None;
    }

    /// Handle a single-line editing/navigation key without clipboard access.
    /// Returns true when the key was recognized as an input key.
    pub(crate) fn handle_edit_key(
        &mut self,
        key: &str,
        key_char: Option<&str>,
        shift: bool,
        control: bool,
        alt: bool,
    ) -> bool {
        self.clamp();
        match key {
            "left" => {
                self.move_left(shift, control);
                true
            }
            "right" => {
                self.move_right(shift, control);
                true
            }
            "home" => {
                self.move_home(shift);
                true
            }
            "end" => {
                self.move_end(shift);
                true
            }
            "backspace" => {
                if self.delete_selection() {
                    return true;
                }
                if control {
                    self.delete_word_backward();
                } else {
                    self.backspace();
                }
                true
            }
            "delete" => {
                if self.delete_selection() {
                    return true;
                }
                if control {
                    self.delete_word_forward();
                } else {
                    self.delete_forward();
                }
                true
            }
            "space" if !control && !alt => {
                self.insert_at_cursor(" ");
                true
            }
            "up" | "down" | "pageup" | "pagedown" | "tab" => true,
            _ => {
                if !control && !alt {
                    if let Some(key_char) = key_char {
                        if !key_char.is_empty() && !key_char.chars().any(|ch| ch.is_control()) {
                            self.insert_at_cursor(key_char);
                            return true;
                        }
                    }
                    let mut chars = key.chars();
                    if let (Some(ch), None) = (chars.next(), chars.next()) {
                        if !ch.is_control() {
                            let mut buf = [0u8; 4];
                            self.insert_at_cursor(ch.encode_utf8(&mut buf));
                            return true;
                        }
                    }
                } else if control && alt {
                    // AltGr arrives as Ctrl+Alt on Windows; allow printable key_char.
                    if let Some(key_char) = key_char {
                        if !key_char.is_empty() && !key_char.chars().any(|ch| ch.is_control()) {
                            self.insert_at_cursor(key_char);
                            return true;
                        }
                    }
                }
                false
            }
        }
    }

    /// Hit-test a window x coordinate against the last painted text viewport.
    pub(crate) fn index_for_window_x(
        &self,
        window: &Window,
        window_x: f32,
        font_size: f32,
    ) -> usize {
        if self.text.is_empty() {
            return 0;
        }
        let layout = text_input_layout(window, &self.text, font_size);
        let (left, width) = match *self.bounds.borrow() {
            Some(bounds) => (
                bounds.origin.x / px(1.0),
                (bounds.size.width / px(1.0)).max(1.0),
            ),
            None => (0.0, 320.0),
        };
        let local_x = (window_x - left).clamp(0.0, width) + self.scroll_offset.get();
        clamp_char_boundary(
            &self.text,
            layout.closest_index_for_x(px(local_x)).min(self.text.len()),
        )
    }

    /// Like `index_for_window_x`, but dragging past either edge selects to the
    /// start or end of the whole value.
    pub(crate) fn drag_index_for_window_x(
        &self,
        window: &Window,
        window_x: f32,
        font_size: f32,
    ) -> usize {
        if let Some(bounds) = *self.bounds.borrow() {
            let left = bounds.origin.x / px(1.0);
            let right = left + bounds.size.width / px(1.0);
            if window_x <= left - 4.0 {
                return 0;
            }
            if window_x >= right + 4.0 {
                return self.text.len();
            }
        }
        self.index_for_window_x(window, window_x, font_size)
    }
}

/// Identifies one of the app's standard text inputs for shared key/mouse/rendering logic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InputKind {
    Rename,
    Create,
    BulkRename,
    ContentSearch,
    SettingsStart,
    Address,
    Search,
}

pub(crate) const INPUT_KINDS: [InputKind; 7] = [
    InputKind::Rename,
    InputKind::Create,
    InputKind::BulkRename,
    InputKind::ContentSearch,
    InputKind::SettingsStart,
    InputKind::Address,
    InputKind::Search,
];

impl InputKind {
    pub(crate) fn font_size(self) -> f32 {
        match self {
            InputKind::Address | InputKind::Search => 12.0,
            InputKind::Rename
            | InputKind::Create
            | InputKind::BulkRename
            | InputKind::ContentSearch
            | InputKind::SettingsStart => 14.0,
        }
    }
}

pub(crate) struct RenameState {
    pub(crate) active: bool,
    pub(crate) target_path: String,
    pub(crate) input: TextInputState,
}
impl Default for RenameState {
    fn default() -> Self {
        Self {
            active: false,
            target_path: String::new(),
            input: TextInputState::default(),
        }
    }
}

pub(crate) struct CreateInput {
    pub(crate) is_dir: bool,
    pub(crate) input: TextInputState,
}

pub(crate) struct BulkRenameState {
    pub(crate) active: bool,
    pub(crate) replacement: String,
    pub(crate) input: TextInputState,
}
impl Default for BulkRenameState {
    fn default() -> Self {
        Self {
            active: false,
            replacement: String::new(),
            input: TextInputState::default(),
        }
    }
}

pub(crate) struct ContentSearchState {
    pub(crate) active: bool,
    pub(crate) results: Vec<String>,
    pub(crate) input: TextInputState,
}
impl Default for ContentSearchState {
    fn default() -> Self {
        Self {
            active: false,
            results: Vec::new(),
            input: TextInputState::default(),
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum DialogKind {
    Rename,
    Create,
    BulkRename,
}

#[cfg(all(test, target_os = "windows"))]
mod breadcrumb_tests {
    use super::*;

    #[test]
    fn filesystem_breadcrumbs_target_each_prefix() {
        let location = Location::Fs(PathBuf::from("C:\\Users\\Maily\\Desktop"));
        let parts = build_breadcrumb_parts(&location);
        let labels: Vec<&str> = parts.iter().map(|part| part.label.as_str()).collect();
        assert_eq!(labels, ["C:", "Users", "Maily", "Desktop"]);
        assert_eq!(parts[0].target, Location::Fs(PathBuf::from("C:\\")));
        assert_eq!(parts[1].target, Location::Fs(PathBuf::from("C:\\Users")));
        assert_eq!(
            parts[2].target,
            Location::Fs(PathBuf::from("C:\\Users\\Maily"))
        );
        assert_eq!(parts[3].target, location);

        let drive_root = build_breadcrumb_parts(&Location::Fs(PathBuf::from("C:\\")));
        assert_eq!(drive_root.len(), 1);
        assert_eq!(drive_root[0].label, "C:");
        assert_eq!(drive_root[0].target, Location::Fs(PathBuf::from("C:\\")));
    }

    #[test]
    fn zip_breadcrumbs_target_parent_archive_and_inner_folders() {
        let archive = PathBuf::from("C:\\Users\\Maily\\Desktop\\archive.zip");
        let location = Location::Zip {
            archive: archive.clone(),
            inner_dir: "docs/2026".to_string(),
        };
        let parts = build_breadcrumb_parts(&location);
        let labels: Vec<&str> = parts.iter().map(|part| part.label.as_str()).collect();
        assert_eq!(
            labels,
            [
                "C:",
                "Users",
                "Maily",
                "Desktop",
                "archive.zip",
                "docs",
                "2026"
            ]
        );
        assert_eq!(
            parts[3].target,
            Location::Fs(PathBuf::from("C:\\Users\\Maily\\Desktop"))
        );
        assert_eq!(
            parts[4].target,
            Location::Zip {
                archive: archive.clone(),
                inner_dir: String::new(),
            }
        );
        assert_eq!(
            parts[5].target,
            Location::Zip {
                archive: archive.clone(),
                inner_dir: "docs".to_string(),
            }
        );
        assert_eq!(parts[6].target, location);
    }

    #[test]
    fn shell_breadcrumbs_target_progressive_prefixes() {
        let crumbs = vec![
            ShellCrumb {
                title: "Phone".to_string(),
                target: "phone".to_string(),
                pidl: vec![1],
            },
            ShellCrumb {
                title: "Internal storage".to_string(),
                target: "storage".to_string(),
                pidl: vec![2],
            },
            ShellCrumb {
                title: "DCIM".to_string(),
                target: "dcim".to_string(),
                pidl: vec![3],
            },
        ];
        let parts = build_breadcrumb_parts(&Location::Shell {
            crumbs: crumbs.clone(),
        });
        let labels: Vec<&str> = parts.iter().map(|part| part.label.as_str()).collect();
        assert_eq!(labels, ["Phone", "Internal storage", "DCIM"]);
        for (index, part) in parts.iter().enumerate() {
            assert_eq!(
                part.target,
                Location::Shell {
                    crumbs: crumbs[..=index].to_vec()
                }
            );
        }
    }
}

#[cfg(test)]
mod text_input_tests {
    use super::*;

    #[test]
    fn text_input_selection_and_editing() {
        let mut state = TextInputState::selected_all("C:\\Users\\Test");
        assert_eq!(state.selection_range(), Some((0, state.text.len())));
        state.insert_text("D:\\");
        assert_eq!(state.text, "D:\\");
        assert_eq!(state.cursor, 3);
        assert_eq!(state.selection_anchor, None);

        state.cursor = 0;
        state.insert_text("ab");
        assert_eq!(state.text, "abD:\\");
        assert_eq!(state.cursor, 2);
        state.selection_anchor = Some(0);
        assert_eq!(state.selection_range(), Some((0, 2)));
        assert!(state.delete_selection());
        assert_eq!(state.text, "D:\\");
        assert_eq!(state.cursor, 0);
        assert_eq!(state.selection_range(), None);
    }

    #[test]
    fn text_input_moves_with_selection() {
        let mut state = TextInputState::new("alpha beta");
        assert!(state.move_left(false, false));
        assert_eq!(state.cursor, 9);
        assert!(state.move_home(false));
        assert_eq!(state.cursor, 0);
        assert!(state.move_right(true, false));
        state.move_right(true, false);
        state.move_right(true, false);
        state.move_right(true, false);
        state.move_right(true, false);
        assert_eq!(state.selected_text(), Some("alpha"));
        state.insert_text("A");
        assert_eq!(state.text, "A beta");
        assert_eq!(state.cursor, 1);
        state.move_end(false);
        assert_eq!(state.cursor, state.text.len());
        state.move_left(false, true);
        assert_eq!(state.cursor, 2);
    }

    #[test]
    fn text_input_double_click_selects_word() {
        let mut state = TextInputState::new("C:\\Users\\Test");
        let index = state.text.find("Users").unwrap() + 2;
        state.mouse_down_at(index, false, 2);
        assert_eq!(state.selected_text(), Some("Users"));
    }

    #[test]
    fn text_input_edit_keys_shift_and_word_delete() {
        let mut state = TextInputState::new("alpha beta");
        // Home, then Shift+Right twice selects "al".
        assert!(state.handle_edit_key("home", None, false, false, false));
        assert_eq!(state.cursor, 0);
        assert!(state.handle_edit_key("right", None, true, false, false));
        assert!(state.handle_edit_key("right", None, true, false, false));
        assert_eq!(state.selected_text(), Some("al"));
        // Typing replaces the selection.
        assert!(state.handle_edit_key("x", Some("x"), false, false, false));
        assert_eq!(state.text, "xpha beta");
        assert_eq!(state.cursor, 1);
        // Ctrl+Right jumps over "pha", Ctrl+Delete removes " beta".
        assert!(state.handle_edit_key("right", None, false, true, false));
        assert_eq!(state.cursor, 4);
        assert!(state.handle_edit_key("delete", None, false, true, false));
        assert_eq!(state.text, "xpha");
        // Ctrl+Backspace removes the remaining word.
        assert!(state.handle_edit_key("backspace", None, false, true, false));
        assert_eq!(state.text, "");
        assert_eq!(state.cursor, 0);
        // Space and Delete are recognized input keys even at the end.
        assert!(state.handle_edit_key("space", None, false, false, false));
        assert!(state.handle_edit_key("delete", None, false, false, false));
        assert_eq!(state.text, " ");
    }
}
