#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod app;
mod archive;
mod icons;
mod liquid_glass;
mod pdf;
mod progress;
mod theme;
mod thumbs;

use gpui::{App, Application};

#[global_allocator]
static GLOBAL_ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() {
    if app::maybe_run_updater() {
        return;
    }
    tracing_subscriber::fmt::init();
    // Optional start path (folder or .zip; other files open their parent folder).
    // Used e.g. when registered as the Windows folder handler: rustexplorer.exe "%1".
    let start_path = std::env::args_os().nth(1).map(std::path::PathBuf::from);
    Application::new().run(move |cx: &mut App| {
        if let Err(e) = app::open_explorer_window(cx, start_path) {
            eprintln!("Error: {:?}", e);
            cx.quit();
        }
    });
}
