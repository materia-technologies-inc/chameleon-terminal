//! Every platform difference in the Tauri host.

use std::io;
use std::process::Command;

/// Starts the default browser on `url`, which the caller has checked is an `http` or `https` address. The program
/// gets the address as one argument, never through a shell, and is waited for on its own thread.
pub fn open_in_browser(url: &str) -> io::Result<()> {
    let mut child = browser_command(url).spawn()?;
    std::thread::spawn(move || child.wait());
    Ok(())
}

#[cfg(windows)]
fn browser_command(url: &str) -> Command {
    let mut command = Command::new("rundll32.exe");
    command.args(["url.dll,FileProtocolHandler", url]);
    command
}

#[cfg(target_os = "macos")]
fn browser_command(url: &str) -> Command {
    let mut command = Command::new("open");
    command.arg(url);
    command
}

#[cfg(all(unix, not(target_os = "macos")))]
fn browser_command(url: &str) -> Command {
    let mut command = Command::new("xdg-open");
    command.arg(url);
    command
}
