use super::*;

/// Terminales que se pueden abrir desde el menú contextual ("Open terminal here").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TerminalKind {
    Cmd,
    WindowsPowerShell,
    PowerShell7,
    WindowsTerminal,
    Alacritty,
    WezTerm,
    GitBash,
}

impl TerminalKind {
    pub(crate) fn display_name(self) -> &'static str {
        match self {
            TerminalKind::Cmd => "Command Prompt (cmd)",
            TerminalKind::WindowsPowerShell => "Windows PowerShell",
            TerminalKind::PowerShell7 => "PowerShell (pwsh)",
            TerminalKind::WindowsTerminal => "Windows Terminal",
            TerminalKind::Alacritty => "Alacritty",
            TerminalKind::WezTerm => "WezTerm",
            TerminalKind::GitBash => "Git Bash",
        }
    }
}

#[cfg(target_os = "windows")]
const ALL_TERMINALS: [TerminalKind; 7] = [
    TerminalKind::Cmd,
    TerminalKind::WindowsPowerShell,
    TerminalKind::PowerShell7,
    TerminalKind::WindowsTerminal,
    TerminalKind::Alacritty,
    TerminalKind::WezTerm,
    TerminalKind::GitBash,
];

/// Devuelve las terminales detectadas en el sistema, en orden de preferencia.
pub(crate) fn available_terminals() -> Vec<TerminalKind> {
    #[cfg(target_os = "windows")]
    {
        ALL_TERMINALS
            .iter()
            .copied()
            .filter(|kind| resolve_terminal(*kind).is_some())
            .collect()
    }
    #[cfg(not(target_os = "windows"))]
    {
        Vec::new()
    }
}

/// Abre la terminal indicada con `dir` como directorio de trabajo.
pub(crate) fn launch_terminal(kind: TerminalKind, dir: &std::path::Path) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        let program = resolve_terminal(kind).ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("{} is not installed", kind.display_name()),
            )
        })?;
        let mut command = std::process::Command::new(&program);
        command.current_dir(dir);
        match kind {
            TerminalKind::Cmd | TerminalKind::WindowsPowerShell | TerminalKind::PowerShell7 => {
                use std::os::windows::process::CommandExt;
                // Garantiza una ventana de consola propia al lanzar desde una app GUI.
                command.creation_flags(0x0000_0010); // CREATE_NEW_CONSOLE
            }
            TerminalKind::WindowsTerminal => {
                command.arg("-d").arg(dir);
            }
            TerminalKind::Alacritty => {
                command.arg("--working-directory").arg(dir);
            }
            TerminalKind::WezTerm => {
                command.arg("start").arg("--cwd").arg(dir);
            }
            TerminalKind::GitBash => {
                command.arg(format!("--cd={}", dir.display()));
            }
        }
        command.spawn().map(|_| ())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (kind, dir);
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "Opening terminals here is only supported on Windows",
        ))
    }
}

#[cfg(target_os = "windows")]
fn env_dir(var: &str) -> Option<PathBuf> {
    std::env::var_os(var)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

#[cfg(target_os = "windows")]
fn path_exists_or_alias(path: &std::path::Path) -> bool {
    // App Execution Aliases (wt.exe, Store pwsh.exe) can be reparse points;
    // fall back to symlink_metadata so they are detected too.
    path.is_file() || std::fs::symlink_metadata(path).is_ok()
}

#[cfg(target_os = "windows")]
fn find_executable(names: &[&str], extra_dirs: &[PathBuf]) -> Option<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(path) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&path));
    }
    dirs.extend(extra_dirs.iter().cloned());
    for dir in dirs {
        for name in names {
            let candidate = dir.join(name);
            if path_exists_or_alias(&candidate) {
                return Some(candidate);
            }
        }
    }
    None
}

#[cfg(target_os = "windows")]
fn resolve_terminal(kind: TerminalKind) -> Option<PathBuf> {
    match kind {
        TerminalKind::Cmd => {
            if let Some(comspec) = env_dir("COMSPEC") {
                if path_exists_or_alias(&comspec) {
                    return Some(comspec);
                }
            }
            let system_root = env_dir("SystemRoot").unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
            let system_cmd = system_root.join("System32").join("cmd.exe");
            if path_exists_or_alias(&system_cmd) {
                Some(system_cmd)
            } else {
                Some(PathBuf::from("cmd.exe"))
            }
        }
        TerminalKind::WindowsPowerShell => {
            let system_root = env_dir("SystemRoot").unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
            let default = system_root
                .join("System32")
                .join("WindowsPowerShell")
                .join("v1.0")
                .join("powershell.exe");
            if path_exists_or_alias(&default) {
                return Some(default);
            }
            find_executable(&["powershell.exe"], &[])
                .or_else(|| Some(PathBuf::from("powershell.exe")))
        }
        TerminalKind::PowerShell7 => {
            let mut extra: Vec<PathBuf> = Vec::new();
            if let Some(pf) = env_dir("ProgramFiles") {
                extra.push(pf.join("PowerShell").join("7"));
                extra.push(pf.join("PowerShell").join("7-preview"));
            }
            if let Some(local) = env_dir("LOCALAPPDATA") {
                extra.push(local.join("Microsoft").join("WindowsApps"));
            }
            if let Some(home) = env_dir("USERPROFILE") {
                extra.push(home.join(".dotnet").join("tools"));
            }
            find_executable(&["pwsh.exe"], &extra)
        }
        TerminalKind::WindowsTerminal => {
            let mut extra: Vec<PathBuf> = Vec::new();
            if let Some(local) = env_dir("LOCALAPPDATA") {
                extra.push(local.join("Microsoft").join("WindowsApps"));
            }
            find_executable(&["wt.exe"], &extra)
        }
        TerminalKind::Alacritty => {
            let mut extra: Vec<PathBuf> = Vec::new();
            if let Some(local) = env_dir("LOCALAPPDATA") {
                extra.push(local.join("Programs").join("Alacritty"));
                extra.push(local.join("Microsoft").join("WinGet").join("Links"));
                extra.push(local.join("Microsoft").join("WindowsApps"));
            }
            if let Some(pf) = env_dir("ProgramFiles") {
                extra.push(pf.join("Alacritty"));
            }
            if let Some(home) = env_dir("USERPROFILE") {
                extra.push(home.join(".cargo").join("bin"));
                extra.push(home.join("scoop").join("shims"));
            }
            if let Some(program_data) = env_dir("ProgramData") {
                extra.push(program_data.join("chocolatey").join("bin"));
            }
            find_executable(&["alacritty.exe"], &extra)
        }
        TerminalKind::WezTerm => {
            let mut extra: Vec<PathBuf> = Vec::new();
            if let Some(local) = env_dir("LOCALAPPDATA") {
                extra.push(local.join("Programs").join("WezTerm"));
                extra.push(local.join("Microsoft").join("WinGet").join("Links"));
            }
            if let Some(pf) = env_dir("ProgramFiles") {
                extra.push(pf.join("WezTerm"));
            }
            if let Some(home) = env_dir("USERPROFILE") {
                extra.push(home.join(".cargo").join("bin"));
                extra.push(home.join("scoop").join("shims"));
            }
            find_executable(&["wezterm.exe"], &extra)
        }
        TerminalKind::GitBash => {
            let mut extra: Vec<PathBuf> = Vec::new();
            if let Some(pf) = env_dir("ProgramFiles") {
                extra.push(pf.join("Git"));
            }
            if let Some(pf86) = env_dir("ProgramFiles(x86)") {
                extra.push(pf86.join("Git"));
            }
            if let Some(local) = env_dir("LOCALAPPDATA") {
                extra.push(local.join("Programs").join("Git"));
            }
            find_executable(&["git-bash.exe"], &extra)
        }
    }
}
