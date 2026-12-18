use super::*;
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

/// Persistent application preferences (`%LOCALAPPDATA%\RustExplorer\settings.json`).
#[derive(Clone, Serialize, Deserialize, Default)]
pub(crate) struct AppSettings {
    #[serde(default)]
    pub(crate) view_mode: Option<ViewMode>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
            DragEffect::Copy => "Copy",
            DragEffect::Move => "Move",
        }
    }
}

/// Resolved drop folder: a real filesystem path or a portable shell folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum DropFolder {
    Local(PathBuf),
    Shell { target: String, pidl: Vec<u8> },
}

/// Resolved drop location under the pointer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum DropDestination {
    /// A local folder row/card.
    Folder(PathBuf),
    /// A folder row/card inside a portable device (MTP phone, etc.).
    ShellFolder { target: String, pidl: Vec<u8> },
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

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct ShellCrumb {
    pub(crate) title: String,
    /// Absolute shell parsing name for this folder.
    pub(crate) target: String,
    /// Absolute PIDL bytes (session-local shell identifier).
    pub(crate) pidl: Vec<u8>,
}

#[derive(Clone, PartialEq, Eq)]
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
}

impl Location {
    pub(crate) fn display_title(&self) -> String {
        match self {
            Location::Fs(path) => path
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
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
                .unwrap_or_else(|| "Portable device".to_string()),
        }
    }
}

pub(crate) fn build_breadcrumbs(location: &Location) -> Vec<String> {
    let mut parts = Vec::new();
    match location {
        Location::Fs(path) => {
            let mut prev_was_prefix = false;
            for component in path.components() {
                let is_root_after_prefix =
                    prev_was_prefix && matches!(component, std::path::Component::RootDir);
                prev_was_prefix = matches!(component, std::path::Component::Prefix(_));
                if is_root_after_prefix {
                    // e.g. "C:\": keep the drive crumb as the single root entry.
                    continue;
                }
                parts.push(component.as_os_str().to_string_lossy().to_string());
            }
        }
        Location::Zip { archive, inner_dir } => {
            if let Some(parent) = archive.parent() {
                for component in parent.components() {
                    parts.push(component.as_os_str().to_string_lossy().to_string());
                }
            }
            let archive_name = archive
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_else(|| archive.to_string_lossy().to_string());
            parts.push(archive_name);
            for part in inner_dir.split('/').filter(|part| !part.is_empty()) {
                parts.push(part.to_string());
            }
        }
        Location::Shell { crumbs } => {
            for crumb in crumbs {
                parts.push(crumb.title.clone());
            }
        }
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

pub(crate) struct CompressDialogState {
    pub(crate) title: String,
    pub(crate) detail: String,
    pub(crate) progress: Arc<archive::CompressProgress>,
    pub(crate) started: std::time::Instant,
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

/// Inline editing state for the address bar (breadcrumb -> editable path).
#[derive(Clone)]
pub(crate) struct AddressEditState {
    pub(crate) text: String,
    pub(crate) cursor: usize,
    /// Anchor of an extended selection; when it differs from `cursor` the
    /// range in between is highlighted.
    pub(crate) selection_anchor: Option<usize>,
    /// Mouse drag anchor while the left button stays pressed.
    pub(crate) drag_anchor: Option<usize>,
    /// Horizontal scroll offset (px) of the editable text viewport.
    pub(crate) scroll_offset: f32,
}

impl AddressEditState {
    pub(crate) fn selection_range(&self) -> Option<(usize, usize)> {
        let anchor = self.selection_anchor?;
        let start = anchor.min(self.cursor);
        let end = anchor.max(self.cursor);
        (start < end).then_some((start, end))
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

    /// Remove the selected range, collapsing the caret to its start.
    pub(crate) fn delete_selection(&mut self) -> bool {
        if let Some((start, end)) = self.selection_range() {
            self.text.replace_range(start..end, "");
            self.cursor = start;
            self.selection_anchor = None;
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
    }
}

pub(crate) struct RenameState {
    pub(crate) active: bool,
    pub(crate) target_path: String,
    pub(crate) new_name: String,
    pub(crate) cursor: usize,
}
impl Default for RenameState {
    fn default() -> Self {
        Self {
            active: false,
            target_path: String::new(),
            new_name: String::new(),
            cursor: 0,
        }
    }
}

pub(crate) struct CreateInput {
    pub(crate) is_dir: bool,
    pub(crate) name: String,
    pub(crate) cursor: usize,
}

pub(crate) struct BulkRenameState {
    pub(crate) active: bool,
    pub(crate) pattern: String,
    pub(crate) replacement: String,
    pub(crate) cursor: usize,
}
impl Default for BulkRenameState {
    fn default() -> Self {
        Self {
            active: false,
            pattern: String::new(),
            replacement: String::new(),
            cursor: 0,
        }
    }
}

// ─── Content Search ───────────────────────────────────────────

pub(crate) struct ContentSearchState {
    pub(crate) active: bool,
    pub(crate) query: String,
    pub(crate) results: Vec<String>,
    pub(crate) cursor: usize,
}
impl Default for ContentSearchState {
    fn default() -> Self {
        Self {
            active: false,
            query: String::new(),
            results: Vec::new(),
            cursor: 0,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum DialogKind {
    Rename,
    Create,
    BulkRename,
}

#[cfg(test)]
mod address_edit_tests {
    use super::*;

    #[test]
    fn address_edit_selection_and_insert() {
        let mut state = AddressEditState {
            text: "C:\\Users\\Test".to_string(),
            cursor: "C:\\Users\\Test".len(),
            selection_anchor: Some(0),
            drag_anchor: None,
            scroll_offset: 0.0,
        };
        assert_eq!(state.selection_range(), Some((0, state.text.len())));
        state.insert_text("D:\\");
        assert_eq!(state.text, "D:\\");
        assert_eq!(state.cursor, 3);
        assert_eq!(state.selection_anchor, None);

        // Click places the caret inside, drag selects a range.
        state.cursor = 0;
        state.selection_anchor = None;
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
}
