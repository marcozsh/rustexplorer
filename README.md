<p align="center">
  <strong>English</strong> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.ru.md">Русский</a>
</p>

<p align="center">
  <img src="crates/app/assets/app_icon.png" alt="RustExplorer icon" width="132">
</p>

<h1 align="center">RustExplorer</h1>

<p align="center">
  <strong>Your files, at native speed.</strong><br>
  A desktop file manager for Windows, written in Rust with GPUI.<br>
  Fast, lightweight, and packed with the tools Windows Explorer doesn't have.
</p>

<p align="center">
  <a href="https://github.com/marcozsh/rustexplorer/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/marcozsh/rustexplorer?label=release&color=e63946"></a>
  <img alt="Windows 11" src="https://img.shields.io/badge/Windows-11-0078D4">
  <img alt="Rust 2021" src="https://img.shields.io/badge/Rust-2021-orange">
  <img alt="GPUI 0.2" src="https://img.shields.io/badge/UI-GPUI%200.2-blue">
  <img alt="License MIT" src="https://img.shields.io/badge/license-MIT-green">
</p>

<p align="center">
  <a href="#download">Download</a> ·
  <a href="#screenshots">Screenshots</a> ·
  <a href="#features">Features</a> ·
  <a href="#comparison">Comparison</a> ·
  <a href="#keyboard-shortcuts">Shortcuts</a> ·
  <a href="#building-from-source">Build</a>
</p>

---

## Why RustExplorer?

RustExplorer is a fast, native alternative to Windows Explorer for people who want more control over their files without installing plugins, creating accounts, or waiting for a bloated window to open.

- **Actually lightweight** — only visible rows are rendered, no recursive index is built at startup, and caches stay bounded. On a large Desktop test it held steady around **~27 MB RAM**, compared with **~146 MB** for Windows Explorer in the same test. Images that scroll off screen release their GPU resources too.
- **Native dual pane** — two independent panes (`Ctrl+D`) with their own navigation and selection. Copy, move, and drag files between folders without opening a second window.
- **Built-in Compress** — ZIP is integrated; 7Z, RAR, TAR, and TAR.GZ are available when the corresponding tool is installed. A modal progress popup shows progress and external tools run without console windows.
- **Phones and USB** — detects phones and MTP storage as they are connected and browses them inside the app: preview, copy, move, rename, delete, create folders, and drag and drop between PC and phone.
- **Quick Look with Space** — resizeable preview panel for images, video poster frames, paginated PDFs, text, folder details, and file metadata.
- **Video thumbnails** — loads a poster frame for video files through the Windows Shell and overlays the associated player icon in the corner, with Explorer-style filmstrip frames in the grid and the same preview in Quick Look.
- **Navigation and organization** — tabs, history, editable address bar, fuzzy search with `ext:`, `size:`, and `type:` filters, content search, color tags, bulk rename, unique copy names, basic undo/redo, and draggable vertical scrollbars in file lists.
- **Full drag & drop** — inside the app, between panes, onto sidebar favorites or ancestor breadcrumb segments in the address bar, to and from other applications through native OLE drag & drop, and between PC and phone.
- **Native GPU interface** — frameless window on GPUI with Windows 11 fonts and icons, **Light / Dark / System** themes, Details and Large icons views, `Ctrl+wheel` zoom, an optional **Liquid Glass** window effect for **Windows** (Acrylic blur, flowing color, translucent glass panels, color presets, custom RGB colors and intensity), and a Settings tab for theme, window effect, and start folder.
- **Portable or installed** — run the single executable with no installation, or use the optional per-user installer with shortcuts, Explorer integration, and a clean uninstaller.
- **Open source (MIT)** — written in Rust, easy to inspect, audit, and extend.

- **Six UI languages** — English, Spanish, French, German, Brazilian Portuguese, and Russian. Follows the Windows display language by default and can be changed in **Settings**.

## Screenshots

<p align="center">
  <img src="docs/screenshots/details-preview.png" alt="RustExplorer in details view with the preview panel showing sunrise.jpg" width="100%">
</p>
<p align="center"><sub><strong>Details view + Quick Look</strong> — preview images, PDFs, text, and metadata without opening another app.</sub></p>

<p align="center">
  <img src="docs/screenshots/grid-view.png" alt="RustExplorer in large icons view with image thumbnails" width="100%">
</p>
<p align="center"><sub><strong>Large icons</strong> — browse folders with thumbnails and clean cards.</sub></p>

<p align="center">
  <img src="docs/screenshots/dual-pane.png" alt="RustExplorer with dual pane: photos in the grid on the left and design files on the right" width="100%">
</p>
<p align="center"><sub><strong>Dual pane</strong> — two independent folders side by side.</sub></p>

<p align="center">
  <img src="docs/screenshots/compress-menu.png" alt="RustExplorer context menu with Compress submenu showing ZIP, 7Z, RAR, TAR, and TAR.GZ" width="100%">
</p>
<p align="center"><sub><strong>Built-in Compress</strong> — ZIP, 7Z, RAR, TAR, and TAR.GZ with progress.</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-dark.png" alt="RustExplorer with the Windows-only Liquid Glass effect in dark theme: translucent panels over a flowing color backdrop" width="100%">
</p>
<p align="center"><sub><strong>Liquid Glass — Dark (Windows only)</strong> — Acrylic backdrop, flowing colors, and translucent glass panels.</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-light.png" alt="RustExplorer with the Windows-only Liquid Glass effect in light theme" width="100%">
</p>
<p align="center"><sub><strong>Liquid Glass — Light (Windows only)</strong> — the same configurable glass effect in the light theme.</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-colors.png" alt="Liquid Glass color customization panel in dark theme with presets, color slots and RGB sliders" width="100%">
</p>
<p align="center"><sub><strong>Liquid Glass colors</strong> — presets, custom RGB colors, and intensity controls applied instantly.</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-colors-light.png" alt="Liquid Glass color customization panel in light theme" width="100%">
</p>
<p align="center"><sub><strong>Liquid Glass colors — Light</strong> — the same customization controls in the light theme.</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-settings.png" alt="RustExplorer Settings showing the Window effect section with Standard and Windows-only Liquid Glass cards in dark theme" width="100%">
</p>
<p align="center"><sub><strong>Window effect settings</strong> — switch between Standard and Windows-only Liquid Glass.</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-settings-light.png" alt="RustExplorer Settings showing the Window effect section in light theme" width="100%">
</p>
<p align="center"><sub><strong>Window effect settings — Light</strong> — theme-aware settings in the light palette.</sub></p>

## Features

### Lightweight by design
Only the visible rows are rendered. RustExplorer reads folders directly from disk, watches the currently visible folders for external changes, keeps icon and thumbnail caches bounded, and releases GPU resources for images that leave the screen. When minimized, the process working set is trimmed further.

### Dual pane
Open a second pane with `Ctrl+D`. Each side has its own tabs, history, breadcrumb, search, sort, and selection. Copy, move, or drag between panes without opening another window.

### Compression and archives
- **Compress** from the context menu with ZIP, 7Z, RAR, TAR, or TAR.GZ depending on the tools installed.
- Modal progress popup: real percentage for ZIP and 7Z, indeterminate animation for RAR/TAR/TAR.GZ.
- External tools run hidden — no console windows.
- Browse `.zip` files as virtual folders, extract all or only the selected entries, and open files from inside an archive. Unsafe paths are rejected.
- **Recycle Bin** tab in the sidebar: browse deleted items from all drives, restore them to their original location, delete them permanently, empty the bin with confirmation, and send files deleted in RustExplorer to the Recycle Bin. Large deletions run in the background with a modal progress popup showing real progress for permanent deletion and an animated bar for Recycle Bin moves.
- **Update checks** — checks GitHub Releases at most once every 24 hours (persisted between launches) and manually from **Settings**; the sidebar shows **Update available** when a newer release exists. Detects portable vs installed builds, downloads the matching asset (`rustexplorer.exe` or `RustExplorer-Setup.exe`), launches the installer for installed copies, or replaces and relaunches the portable executable.

### Phones, USB drives, and the shell
Connected drives appear automatically with capacity bars. MTP phones appear as portable devices and can be browsed, searched, previewed, and modified inside RustExplorer: create folders, rename, delete, copy/cut/paste, and drag and drop in both directions between PC and phone.

### Quick Look and preview
Press `Space` or `Ctrl+P` to toggle the preview panel. It supports images, video poster frames (with the player icon), paginated PDFs, text, directories, binary information, and errors, updates with the selection, and can be resized by dragging its edge.

### Navigation, search, and organization
- Tabs with middle-click open/close, history back/forward/up, and a clickable address-bar breadcrumb: click any ancestor segment to navigate; click the current segment, empty space, or press `Ctrl+L`/`Alt+D` to edit the full path as an input.
- Search the current folder with fuzzy matching and filters: `ext:rs,ts`, `size:>1mb`, `size:<500kb`, `type:file`, `type:dir`.
- Content search, bulk rename, color tags, and unique `name - Copy.ext` names when copying in the same folder.
- Sort by Name, Type, Modified date, or Size, ascending or descending; the selected sort column and direction are remembered in `settings.json`, defaulting to **Modified date (descending)**.
- Favorites and drives in the sidebar: pin folders from the context menu, drag them to reorder or pin at borders, and drop files onto a favorite to move/copy them there.

### Explorer integration
- **Open in RustExplorer** in folder and folder-background context menus.
- Optional default folder handler in the installer; previous registry values are restored on uninstall.
- Native OLE drag & drop to and from Explorer, browsers (including `<input type="file">`), editors, and other apps.
- Open files with the system default app or **Open with…**; native Properties dialog with `Alt+Enter`.

## Comparison

| Capability | RustExplorer | Windows Explorer |
| --- | --- | --- |
| Memory usage (Desktop, own measurement) | **~27 MB stable** | ~146 MB in the same test |
| Native dual pane | Yes (`Ctrl+D`) | Not built in (requires two windows) |
| Built-in compression | ZIP, 7Z, RAR, TAR, TAR.GZ with progress | Mostly ZIP; RAR requires WinRAR |
| MTP phone support | Browsing, writing, and drag & drop inside the app | Basic system integration |
| Visual color tags | Yes, persistent | Not native for files |
| Bulk rename and content search | Built in | Requires an extension or PowerShell |
| Space preview + paginated PDF | Built in | More limited preview pane |
| Browsable ZIP with selective extraction | Yes | Yes |
| GPU interface and themes | Yes (Light / Dark / System) | Yes (version dependent) |
| Open source and extensible | MIT | Proprietary |

## Download

RustExplorer runs on **Windows 11 (x64)**. There are no accounts, no telemetry, and no background services.

### Installer (recommended)

[**Download RustExplorer-Setup.exe**](https://github.com/marcozsh/rustexplorer/releases/latest/download/RustExplorer-Setup.exe) · ~5.0 MB

- Per-user installation in `%LOCALAPPDATA%\Programs\RustExplorer` — no administrator rights required.
- Start Menu shortcut and optional desktop shortcut.
- Optional **Open in RustExplorer** folder context menu.
- Optional default folder handler; previous registry values are restored when uninstalling.
- Clean uninstaller that keeps your data in `%LOCALAPPDATA%\RustExplorer`.
- Re-running the installer updates the app and keeps your settings.

### Portable

[**Download rustexplorer.exe**](https://github.com/marcozsh/rustexplorer/releases/latest/download/rustexplorer.exe) · ~10.7 MB

- Single executable: download it and run it.
- No installation, admin rights, or registry changes.
- Ideal for USB sticks, testing, or keeping a copy alongside the installed version.

Both builds link the Visual C++ runtime statically, so they run on a clean Windows 11 installation without installing the Visual C++ Redistributable.

### Or directly from PowerShell

Portable:

```powershell
irm https://github.com/marcozsh/rustexplorer/releases/latest/download/rustexplorer.exe -OutFile rustexplorer.exe
```

Installer:

```powershell
irm https://github.com/marcozsh/rustexplorer/releases/latest/download/RustExplorer-Setup.exe -OutFile RustExplorer-Setup.exe
```

SHA-256 checksums are published as `SHA256SUMS.txt` on the [Releases](https://github.com/marcozsh/rustexplorer/releases) page.

> [!WARNING]
> **Windows SmartScreen / antivirus warning:** RustExplorer is distributed without a commercial Authenticode code-signing certificate for now. Windows SmartScreen or some antivirus engines may show a warning or report a false positive. RustExplorer is open source (MIT) — you can inspect and build it yourself — and you can verify downloads against the `SHA256SUMS.txt` published on the release page. If Windows shows *"Windows protected your PC"*, choose **More info → Run anyway**. If your antivirus blocks the file, add an exception only after checking the checksum and source.

## Usage

Run the app normally, or pass a folder, file, or `.zip` archive as the first argument:

```powershell
rustexplorer.exe "C:\path\to\folder"
rustexplorer.exe "C:\path\to\archive.zip"
rustexplorer.exe "C:\path\to\file.txt"   # opens the parent folder
```

- Without arguments, RustExplorer opens the configured start folder (if set) or the current directory.
- The **Settings** tab (bottom of the sidebar) lets you switch between Light, Dark, and System themes and set the start folder.
- Settings are stored in `%LOCALAPPDATA%\RustExplorer\settings.json`.

### Data and persistence

RustExplorer keeps its data in `%LOCALAPPDATA%\RustExplorer` (independent of the working directory and where the `.exe` lives):

- `settings.json` — view mode, theme preference, and start folder.
- `pinned.json` — sidebar favorites and drive entries.
- `tags.json` — persistent color tags.
- `thumbnails\` — thumbnail disk cache.
- Legacy index cache files (`index.cache`, `index.root`) are no longer created and are removed automatically. Old CWD files (`.rustexplorer_*.json`, `.finder_*.json`) are migrated when needed.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| **Navigation** | |
| `Ctrl+L` / `Alt+D` | Edit the address bar (selects full path); clicking earlier breadcrumbs navigates |
| Click / drag in the address bar | Place the caret / select a range |
| `Shift+click`, `Shift+arrows`, `Shift+Home/End` | Extend selection |
| `Ctrl+←` / `Ctrl+→` | Jump by words in text fields |
| `Alt+←` / `Alt+→` | Back / forward |
| `Alt+↑` / `Backspace` | Go to parent folder |
| `Enter` | Open selected folder or file |
| Double-click | Open folder / file with the default app |
| Middle-click a folder or sidebar favorite | Open in a new tab |
| Middle-click a tab | Close that tab |
| **Tabs and panes** | |
| `Ctrl+T` / `Ctrl+W` | New tab / close tab |
| `Ctrl+D` | Toggle dual pane |
| `Ctrl+1` / `Ctrl+2` | Details view / Large icons view |
| `Ctrl+P` | Show or hide the preview panel |
| `Space` | Quick Look preview |
| `Ctrl + mouse wheel` | Zoom icons and thumbnails; toggles view at limits |
| **Clipboard and editing** | |
| `Ctrl+C` / `Ctrl+X` / `Ctrl+V` | Copy / cut / paste files or text in inputs |
| `Ctrl+A` | Select all files in the active pane / all text in an input |
| `F2` | Rename selected item |
| `Delete` | Delete selected items |
| `Shift+click` | Add/remove an item from the selection |
| `Ctrl+Z` / `Ctrl+Y` | Undo / redo (basic) |
| `Escape` | Clear search, close menu/dialog, or cancel drag |
| **Text fields** | |
| Type to search | Focus the search box and filter the current folder |
| `Home` / `End` / arrows | Move the caret; `Shift` extends selection |
| `Ctrl+Backspace` / `Ctrl+Delete` | Delete previous / next word |
| `Ctrl+A/C/X/V` | Select all / copy / cut / paste in the active field |

## Building from source

Requirements:

- Rust stable (tested with Rust 1.91.1).
- Windows 11 and MSVC Build Tools / Windows SDK.

```powershell
# Run in debug mode
cargo run

# Build and run optimized
cargo run --release

# Build release binary
cargo build --release -p rustexplorer

# Run tests
cargo test --workspace
```

The release binary is written to `target\release\rustexplorer.exe`. The repository's `.cargo/config.toml` enables `+crt-static` for `x86_64-pc-windows-msvc`, so release builds do not require `VCRUNTIME140.dll`.

### Building the installer

The optional installer is built with **Inno Setup 6** using `installer/RustExplorer.iss` and `installer/build-installer.ps1`.

```powershell
# Build release + installer -> target\installer\RustExplorer-Setup.exe and SHA256SUMS.txt
.\installer\build-installer.ps1

# Package an existing release binary
.\installer\build-installer.ps1 -SkipBuild -Version 1.7.0

# Sign the executable and installer (optional)
.\installer\build-installer.ps1 -CertificatePath .\cert.pfx -CertificatePassword "***"
```

`-SignTool` can be supplied explicitly; otherwise `signtool.exe` is found in PATH or the Windows SDK. The script also accepts `RUSTEXPLORER_SIGNTOOL`, `RUSTEXPLORER_CERT_PATH`, and `RUSTEXPLORER_CERT_PASSWORD` environment variables.

The GitHub Actions workflow `.github/workflows/build-installer.yml` builds the portable executable and installer on `workflow_dispatch` (with an optional `release_tag` input to attach assets to an existing release) and on `release: published`. It downloads Inno Setup 6.7.3 directly from GitHub and verifies its SHA-256, then attaches `RustExplorer-Setup.exe`, `SHA256SUMS.txt`, and `rustexplorer.exe` to the release. Optional signing secrets: `SIGNING_PFX_BASE64` and `SIGNING_PFX_PASSWORD`.

## Project structure

```text
RustExplorer/
├── crates/
│   ├── app/       # GPUI desktop app (binary rustexplorer.exe)
│   ├── core/      # filesystem operations, search, preview, tags, undo
│   └── common/    # shared FileEntry and EntryKind types
├── docs/
│   └── screenshots/
├── installer/     # Inno Setup script and build/sign script
├── .cargo/
│   └── config.toml  # static CRT flags for Windows MSVC
├── .github/
│   └── workflows/   # installer/release workflow
├── Cargo.toml
├── README.md      # English (primary)
├── README.es.md   # Español
├── README.fr.md   # Français
├── README.de.md   # Deutsch
├── README.pt-BR.md # Português (Brasil)
└── README.ru.md   # Русский
```

- The UI is a single GPUI view (`FinderView`) split into `app/ui/` renderers and `app/actions/` logic.
- Folder listings are read directly from disk; a lightweight watcher refreshes the visible folders when external changes happen.
- File operations, previews, PDF rendering, thumbnails, archive compression, deletion (including Recycle Bin moves and permanent deletes), and device detection run outside the UI thread where needed.

## Known limitations

- The right pane of dual pane supports local filesystem folders only (not ZIP or MTP/shell locations).
- Search filters the current folder; the legacy global `FileIndex` is not used by the UI.
- Undo/redo is basic (file delete/rename operations), not a full transaction history.
- Native drag-out works with external apps, but the custom drag image ghost is not shown in all external targets.
- MTP shell folders rely on manual refresh for changes made outside the app; copying folders between two MTP locations falls back to cache+upload for files and is not supported for folders.

## License

MIT © RustExplorer contributors.

<p align="center">
  <a href="https://github.com/marcozsh/rustexplorer">GitHub</a> ·
  <a href="https://github.com/marcozsh/rustexplorer/releases">Releases</a> ·
  <a href="https://github.com/marcozsh/rustexplorer/issues">Issues</a> ·
  <a href="https://github.com/marcozsh/rustexplorer#readme">Documentation</a>
</p>
