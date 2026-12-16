use super::super::*;

impl FinderView {
    pub(crate) fn execute_context_action(
        &mut self,
        action: ContextMenuAction,
        cx: &mut Context<Self>,
    ) {
        self.context_menu.visible = false;
        match action {
            ContextMenuAction::Open => {
                if let Some(path) = self.context_menu.target_path.clone() {
                    let found = self
                        .cached_results
                        .iter()
                        .find(|e| e.path == path)
                        .map(|e| (e.is_dir(), e.name.clone(), e.path.clone()));
                    if let Some((is_dir, name, entry_path)) = found {
                        self.activate_entry(&entry_path, is_dir, name == "..", cx);
                    }
                }
            }
            ContextMenuAction::OpenInNewTab => {
                if let Some(path) = self.context_menu.target_path.clone() {
                    let found = self
                        .cached_results
                        .iter()
                        .find(|entry| entry.path == path)
                        .map(|entry| (entry.is_dir(), entry.path.clone()));
                    if let Some((is_dir, entry_path)) = found {
                        if self.in_shell() {
                            if is_dir {
                                self.open_shell_folder_in_new_tab(&entry_path, cx);
                            }
                        } else if self.in_zip().is_some() {
                            if is_dir {
                                if let Some((archive, _)) = self.in_zip() {
                                    self.open_location_in_new_tab(
                                        Location::Zip {
                                            archive,
                                            inner_dir: entry_path,
                                        },
                                        cx,
                                    );
                                }
                            }
                        } else {
                            self.open_in_new_tab(PathBuf::from(entry_path), cx);
                        }
                    }
                }
            }
            ContextMenuAction::OpenWith => {
                if self.active_left_is_shell() {
                    self.status_text =
                        SharedString::from("Open with is not available on portable devices yet");
                } else if self.in_zip().is_some() {
                    self.status_text =
                        SharedString::from("Open with is not available inside a ZIP archive");
                } else if let Some(path) = self.context_menu.target_path.clone() {
                    let found = self
                        .cached_results
                        .iter()
                        .find(|e| e.path == path)
                        .map(|entry| (!entry.is_dir(), entry.path.clone()));
                    if let Some((is_file, entry_path)) = found {
                        if is_file {
                            self.open_with(&entry_path, cx);
                        }
                    }
                }
            }
            ContextMenuAction::ExtractHere => self.extract_target(cx),
            ContextMenuAction::OpenTerminal(kind) => match self.terminal_directory() {
                Some(dir) => match launch_terminal(kind, &dir) {
                    Ok(()) => {
                        self.status_text = SharedString::from(format!(
                            "Opened {} in {}",
                            kind.display_name(),
                            dir.display()
                        ));
                    }
                    Err(error) => {
                        self.status_text = SharedString::from(format!(
                            "Could not open {}: {}",
                            kind.display_name(),
                            error
                        ));
                    }
                },
                None => {
                    self.status_text =
                        SharedString::from("There is no folder available to open a terminal");
                }
            },
            ContextMenuAction::PinToSidebar => {
                if let Some(path) = self.context_menu.target_path.clone() {
                    let name = PathBuf::from(&path)
                        .file_name()
                        .map(|part| part.to_string_lossy().to_string())
                        .unwrap_or_else(|| path.clone());
                    self.pin_folder_to_sidebar(&path, name, 0, cx);
                }
            }
            ContextMenuAction::UnpinFromSidebar => {
                if let Some(path) = self.context_menu.target_path.clone() {
                    self.unpin_path_from_sidebar(&path, cx);
                }
            }
            ContextMenuAction::Copy => self.copy_selection(false, cx),
            ContextMenuAction::Cut => self.copy_selection(true, cx),
            ContextMenuAction::Paste => self.paste(cx),
            ContextMenuAction::Delete => {
                if self.active_left_is_shell() {
                    self.status_text =
                        SharedString::from("Delete is not available on portable devices yet");
                    cx.notify();
                    return;
                }
                if self.in_zip().is_some() {
                    self.status_text =
                        SharedString::from("Delete is not available inside a ZIP archive");
                    cx.notify();
                    return;
                }
                let paths = self.get_selected_paths();
                if !paths.is_empty() {
                    let result = ops::delete_items(&paths);
                    self.status_text = if result.success {
                        SharedString::from(format!("Deleted {} items", result.files_affected))
                    } else {
                        SharedString::from(format!("Delete failed: {}", result.errors.join(", ")))
                    };
                    self.clear_active_selection();
                    self.refresh_active_listing();
                }
            }
            ContextMenuAction::Rename => {
                if self.active_left_is_shell() {
                    self.status_text =
                        SharedString::from("Rename is not available on portable devices yet");
                    cx.notify();
                    return;
                }
                if self.in_zip().is_some() {
                    self.status_text =
                        SharedString::from("Rename is not available inside a ZIP archive");
                    cx.notify();
                    return;
                }
                if let Some(path) = self.context_menu.target_path.clone() {
                    let info = self
                        .cached_results
                        .iter()
                        .find(|e| e.path == path)
                        .map(|entry| (entry.path.clone(), entry.name.clone()));
                    if let Some((entry_path, new_name)) = info {
                        let cursor = new_name.len();
                        self.rename_state = RenameState {
                            active: true,
                            target_path: entry_path,
                            new_name,
                            cursor,
                        };
                    }
                }
            }
            ContextMenuAction::NewFolder => {
                if self.active_left_is_shell() {
                    self.status_text =
                        SharedString::from("New folder is not available on portable devices yet");
                } else if self.in_zip().is_some() {
                    self.status_text =
                        SharedString::from("New folder is not available inside a ZIP archive");
                } else {
                    self.create_input = Some(CreateInput {
                        is_dir: true,
                        name: String::new(),
                        cursor: 0,
                    });
                }
            }
            ContextMenuAction::NewFile => {
                if self.active_left_is_shell() {
                    self.status_text =
                        SharedString::from("New file is not available on portable devices yet");
                } else if self.in_zip().is_some() {
                    self.status_text =
                        SharedString::from("New file is not available inside a ZIP archive");
                } else {
                    self.create_input = Some(CreateInput {
                        is_dir: false,
                        name: String::new(),
                        cursor: 0,
                    });
                }
            }
            ContextMenuAction::CopyPath => {
                if let Some(path) = self.context_menu.target_path.clone() {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(path.clone()));
                    self.status_text = SharedString::from(format!("Copied path: {}", path));
                }
            }
            ContextMenuAction::Properties => {
                if self.active_left_is_shell() {
                    if let Some(target) = self.context_menu.target_path.clone() {
                        if let Some(entry) = self.shell_items.get(&target).cloned() {
                            self.open_shell_properties(entry.pidl, entry.name, cx);
                        } else {
                            self.status_text =
                                SharedString::from("Portable item is no longer available");
                            cx.notify();
                        }
                    } else if let Some(crumb) = self.shell_crumbs().and_then(|c| c.last().cloned())
                    {
                        self.open_shell_properties(crumb.pidl, crumb.title, cx);
                    } else {
                        self.status_text =
                            SharedString::from("No portable folder available for properties");
                        cx.notify();
                    }
                    return;
                }
                // Sin objetivo (clic derecho en área vacía de una carpeta real):
                // se abren las propiedades de la carpeta actual.
                let target_path = self.context_menu.target_path.clone().or_else(|| {
                    if self.in_zip().is_none() {
                        let current = self.current_path();
                        if current.is_dir() {
                            return Some(current.to_string_lossy().to_string());
                        }
                    }
                    None
                });
                if let Some(path) = target_path {
                    if self.in_zip().is_some() {
                        // Las entradas virtuales dentro de un ZIP no tienen
                        // propiedades del shell: mostrar el resumen en la barra de estado.
                        if let Some(entry) = self.cached_results.iter().find(|e| e.path == path) {
                            let kind = if entry.is_dir() {
                                "Folder"
                            } else if entry.extension.is_empty() {
                                "File"
                            } else {
                                entry.extension.as_str()
                            };
                            self.status_text = SharedString::from(format!(
                                "{}  ·  {}  ·  {}  ·  {}",
                                entry.name,
                                kind,
                                format_size(entry.size),
                                entry.path
                            ));
                        }
                    } else if let Err(error) = open_properties_dialog(std::path::Path::new(&path)) {
                        self.status_text =
                            SharedString::from(format!("Could not open properties: {}", error));
                    }
                }
            }
            ContextMenuAction::TagRed => self.set_tag_for_selected(TagColor::Red),
            ContextMenuAction::TagOrange => self.set_tag_for_selected(TagColor::Orange),
            ContextMenuAction::TagYellow => self.set_tag_for_selected(TagColor::Yellow),
            ContextMenuAction::TagGreen => self.set_tag_for_selected(TagColor::Green),
            ContextMenuAction::TagBlue => self.set_tag_for_selected(TagColor::Blue),
            ContextMenuAction::TagPurple => self.set_tag_for_selected(TagColor::Purple),
            ContextMenuAction::TagRemove => self.remove_tag_for_selected(),
            ContextMenuAction::BulkRename => {
                if self.in_zip().is_some() {
                    self.status_text =
                        SharedString::from("Bulk rename is not available inside a ZIP archive");
                } else if !self.current_selected().is_empty() {
                    self.bulk_rename = BulkRenameState {
                        active: true,
                        pattern: String::new(),
                        replacement: String::new(),
                        cursor: 0,
                    };
                }
            }
            ContextMenuAction::SearchContent => {
                if self.in_zip().is_some() {
                    self.status_text =
                        SharedString::from("Content search is not available inside a ZIP archive");
                } else {
                    self.content_search = ContentSearchState {
                        active: true,
                        query: String::new(),
                        results: Vec::new(),
                        cursor: 0,
                    };
                }
            }
        }
        cx.notify();
    }

    /// Carpeta real donde abrir una terminal desde el menú contextual.
    /// Solo aplica cuando el clic derecho fue sobre una carpeta o sobre un área vacía:
    /// - carpeta clickeada → esa carpeta;
    /// - sin objetivo (área vacía / "..") → la carpeta que se está mostrando;
    /// - sobre un archivo → `None` (no se ofrecen opciones de terminal);
    /// - dentro de un ZIP: solo en área vacía, usando la carpeta que contiene el ZIP
    ///   (las entradas internas del ZIP no son rutas reales).
    pub(crate) fn terminal_directory(&self) -> Option<PathBuf> {
        if self.active_left_is_shell() {
            return None;
        }
        if let Location::Zip { archive, .. } = self.current_location() {
            if self.context_menu.target_path.is_some() {
                return None;
            }
            let parent = archive.parent().unwrap_or_else(|| std::path::Path::new(""));
            let dir = if parent.as_os_str().is_empty() {
                std::env::current_dir().ok()?
            } else {
                parent.to_path_buf()
            };
            return if dir.is_dir() { Some(dir) } else { None };
        }
        if let Some(target) = self.context_menu.target_path.as_deref() {
            let path = PathBuf::from(target);
            return if path.is_dir() { Some(path) } else { None };
        }
        let current = self.current_path();
        if current.is_dir() {
            Some(current)
        } else {
            None
        }
    }

    /// Acciones del menú contextual de la barra lateral (favoritos).
    pub(crate) fn execute_sidebar_menu_action(
        &mut self,
        action: SidebarMenuAction,
        cx: &mut Context<Self>,
    ) {
        self.sidebar_menu.visible = false;
        let index = self.sidebar_menu.favorite_index;
        let Some(favorite) = self.favorites.get(index).cloned() else {
            cx.notify();
            return;
        };
        let shell_target = favorite.shell_target.clone();
        match action {
            SidebarMenuAction::OpenInNewTab => {
                if let Some(target) = shell_target.as_deref() {
                    self.open_shell_target_in_new_tab(target, &favorite.name, cx);
                } else {
                    let path = favorite.path.clone();
                    if path.is_dir() || (path.is_file() && archive::is_zip_path(&path)) {
                        self.open_in_new_tab(path, cx);
                    } else {
                        self.status_text = SharedString::from(format!(
                            "Path not available: {}",
                            favorite.path.display()
                        ));
                    }
                }
            }
            SidebarMenuAction::OpenInNewWindow => {
                if let Some(target) = shell_target.as_deref() {
                    self.open_shell_target_in_new_tab(target, &favorite.name, cx);
                } else {
                    let path = favorite.path.clone();
                    if path.is_dir() || (path.is_file() && archive::is_zip_path(&path)) {
                        match open_explorer_window(cx, Some(path)) {
                            Ok(()) => {
                                self.status_text = SharedString::from(format!(
                                    "Opened {} in a new window",
                                    favorite.name
                                ));
                            }
                            Err(error) => {
                                self.status_text = SharedString::from(format!(
                                    "Could not open a new window: {}",
                                    error
                                ));
                            }
                        }
                    } else {
                        self.status_text = SharedString::from(format!(
                            "Path not available: {}",
                            favorite.path.display()
                        ));
                    }
                }
            }
            SidebarMenuAction::CopyPath => {
                let path = shell_target
                    .clone()
                    .unwrap_or_else(|| favorite.path.to_string_lossy().to_string());
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(path.clone()));
                self.status_text = SharedString::from(format!("Copied path: {}", path));
            }
            SidebarMenuAction::Unpin => {
                if favorite.pinned {
                    self.favorites.remove(index);
                    self.save_favorites();
                    self.status_text =
                        SharedString::from(format!("Removed {} from sidebar", favorite.name));
                }
            }
            SidebarMenuAction::Properties => {
                if let Some(target) = shell_target.as_deref() {
                    self.open_shell_shortcut_with_verb(target, "properties", cx);
                } else if let Err(error) = open_properties_dialog(&favorite.path) {
                    self.status_text =
                        SharedString::from(format!("Could not open properties: {}", error));
                }
            }
        }
        cx.notify();
    }
}
