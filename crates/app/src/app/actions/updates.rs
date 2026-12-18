use super::super::*;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

impl FinderView {
    /// Latest release if it is newer than the running build.
    pub(crate) fn update_available(&self) -> Option<&UpdateRelease> {
        self.update_cache
            .latest
            .as_ref()
            .filter(|release| is_newer_version(&release.version, current_version()))
    }

    /// Check GitHub Releases when forced (Settings button) or when 24 hours
    /// have elapsed since the last persisted check (startup / periodic timer).
    pub(crate) fn check_for_updates_if_due(&mut self, force: bool, cx: &mut Context<Self>) {
        if self.update_checking || self.update_downloading {
            return;
        }
        let now = now_unix();
        if !force && !is_update_check_due(self.update_cache.last_checked, now) {
            return;
        }
        self.start_update_check(cx);
    }

    fn start_update_check(&mut self, cx: &mut Context<Self>) {
        self.update_checking = true;
        self.update_error = None;
        cx.notify();
        let task = cx
            .background_executor()
            .spawn(async move { fetch_latest_release() });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| {
                view.update_checking = false;
                view.update_cache.last_checked = now_unix();
                match result {
                    Ok(release) => {
                        view.update_cache.latest = Some(release);
                        view.update_error = None;
                    }
                    Err(error) => {
                        view.update_error = Some(UpdateError::Check(error));
                    }
                }
                save_update_cache(&view.update_cache);
                cx.notify();
            });
        })
        .detach();
    }

    /// Download the asset matching this copy (installer vs portable) and hand
    /// off to the installer or the portable replacement helper.
    pub(crate) fn start_update_download(&mut self, cx: &mut Context<Self>) {
        if self.update_checking || self.update_downloading {
            return;
        }
        let Some(release) = self.update_available().cloned() else {
            return;
        };
        let mode = current_app_mode();
        let Some(asset) = release.asset_for(mode).cloned() else {
            self.update_error = Some(UpdateError::NoAsset);
            cx.notify();
            return;
        };
        let destination = match update_download_path(mode, &release.tag) {
            Ok(path) => path,
            Err(error) => {
                self.update_error = Some(UpdateError::Download(error));
                cx.notify();
                return;
            }
        };
        let target_exe = if mode == AppMode::Portable {
            match std::env::current_exe() {
                Ok(path) => Some(path),
                Err(error) => {
                    self.update_error = Some(UpdateError::Launch(error.to_string()));
                    cx.notify();
                    return;
                }
            }
        } else {
            None
        };
        let _ = std::fs::remove_file(&destination);

        self.update_downloading = true;
        self.update_error = None;
        self.update_progress = Some(0);
        self.update_download_total = asset.size;
        self.update_download_received = Arc::new(AtomicU64::new(0));
        cx.notify();

        let received = Arc::clone(&self.update_download_received);
        let url = asset.url.clone();
        let destination_for_task = destination.clone();
        let task = cx
            .background_executor()
            .spawn(async move { download_update_asset(&url, &destination_for_task, received) });

        // Update the displayed percentage while the blocking download runs.
        cx.spawn(async move |this, cx| loop {
            cx.background_executor()
                .timer(Duration::from_millis(150))
                .await;
            let still_downloading = this
                .update(cx, |view, cx| {
                    if !view.update_downloading {
                        return false;
                    }
                    let total = view.update_download_total;
                    if total > 0 {
                        let done = view.update_download_received.load(Ordering::Relaxed);
                        let percent = (done.saturating_mul(100) / total).min(100) as u32;
                        if view.update_progress != Some(percent) {
                            view.update_progress = Some(percent);
                            cx.notify();
                        }
                    }
                    true
                })
                .unwrap_or(false);
            if !still_downloading {
                break;
            }
        })
        .detach();

        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| {
                view.update_downloading = false;
                view.update_progress = None;
                match result {
                    Ok(()) => match mode {
                        AppMode::Installed => match launch_installer(&destination) {
                            Ok(()) => {
                                cx.quit();
                            }
                            Err(error) => {
                                view.update_error = Some(UpdateError::Launch(error));
                            }
                        },
                        AppMode::Portable => {
                            let target = target_exe
                                .clone()
                                .unwrap_or_else(|| PathBuf::from("rustexplorer.exe"));
                            match spawn_portable_updater(&destination, &target) {
                                Ok(()) => {
                                    cx.quit();
                                }
                                Err(error) => {
                                    let _ = std::fs::remove_file(&destination);
                                    view.update_error = Some(UpdateError::Launch(error));
                                }
                            }
                        }
                    },
                    Err(error) => {
                        let _ = std::fs::remove_file(&destination);
                        view.update_error = Some(UpdateError::Download(error));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn open_update_release_page(&mut self, _cx: &mut Context<Self>) {
        let Some(url) = self
            .update_available()
            .map(|release| release.html_url.clone())
        else {
            return;
        };
        std::thread::spawn(move || {
            let _ = open::that_detached(url);
        });
    }
}
