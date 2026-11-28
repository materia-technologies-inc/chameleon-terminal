//! Every platform difference in this crate.

use crate::Program;

/// The shell a new tab runs when the configuration names none: PowerShell 7 (`pwsh`) when it is installed,
/// otherwise Windows PowerShell.
#[cfg(windows)]
pub fn default_shell() -> Program {
    let pwsh_on_path = std::env::var_os("PATH")
        .map(|path| std::env::split_paths(&path).any(|dir| dir.join("pwsh.exe").is_file()))
        .unwrap_or(false);
    let path = if pwsh_on_path {
        "pwsh.exe"
    } else {
        "powershell.exe"
    };
    Program::new(path, &["-NoLogo"])
}

/// The shell a new tab runs when the configuration names none: `$SHELL` as a login shell, as macOS's Terminal
/// starts it, so the user's profile sets up `PATH`; `/bin/sh` when `$SHELL` is not set.
#[cfg(unix)]
pub fn default_shell() -> Program {
    let path = std::env::var("SHELL")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "/bin/sh".to_owned());
    Program::new(path, &["-l"])
}
