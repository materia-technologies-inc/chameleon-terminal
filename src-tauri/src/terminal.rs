//! The window's terminal: the Tauri commands that bind xterm.js to one PTY session.
//!
//! Output goes to the webview on a Tauri channel, as raw bytes (see `bridge`). Input arrives as a raw request body,
//! so keystrokes and pastes are bytes end to end.

use std::sync::{Mutex, MutexGuard};
use std::thread;

use chamterm_pty::{Session, SessionConfig, Size};
use tauri::State;
use tauri::ipc::{Channel, InvokeBody, InvokeResponseBody, Request};

use crate::bridge;

/// The window's one session, once the webview has started it.
#[derive(Default)]
pub struct Terminal(Mutex<Option<Session>>);

impl Terminal {
    fn lock(&self) -> Result<MutexGuard<'_, Option<Session>>, String> {
        self.0
            .lock()
            .map_err(|_| "the terminal failed earlier".to_owned())
    }
}

fn size(rows: u16, cols: u16) -> Result<Size, String> {
    if rows == 0 || cols == 0 {
        return Err(format!("a terminal of {rows} rows and {cols} columns"));
    }
    Ok(Size { rows, cols })
}

/// Starts the user's shell in ChamTerm's working directory, at the size xterm.js measured, and sends its output on
/// `output`. A second start (the webview reloaded) ends the first shell.
#[tauri::command]
pub fn terminal_start(
    rows: u16,
    cols: u16,
    output: Channel<InvokeResponseBody>,
    terminal: State<'_, Terminal>,
) -> Result<(), String> {
    let mut slot = terminal.lock()?;
    slot.take();

    let cwd = std::env::current_dir().map_err(|e| format!("finding the working directory: {e}"))?;
    let mut config = SessionConfig::shell_in(cwd);
    config.size = size(rows, cols)?;
    let mut session = Session::spawn(&config).map_err(|e| e.to_string())?;

    let stream = session.take_output();
    thread::Builder::new()
        .name("chamterm-output".into())
        .spawn(move || {
            bridge::forward(&stream, |message| {
                output.send(InvokeResponseBody::Raw(message)).is_ok()
            });
        })
        .map_err(|e| format!("starting the output thread: {e}"))?;

    *slot = Some(session);
    Ok(())
}

/// Sends the request's bytes to the shell as typed.
#[tauri::command]
pub fn terminal_write(request: Request<'_>, terminal: State<'_, Terminal>) -> Result<(), String> {
    let InvokeBody::Raw(bytes) = request.body() else {
        return Err("terminal_write takes raw bytes".to_owned());
    };
    let mut slot = terminal.lock()?;
    let session = slot.as_mut().ok_or("the terminal has not started")?;
    session.write(bytes).map_err(|e| e.to_string())
}

/// Tells the shell the terminal is now `rows` by `cols`.
#[tauri::command]
pub fn terminal_resize(rows: u16, cols: u16, terminal: State<'_, Terminal>) -> Result<(), String> {
    let size = size(rows, cols)?;
    let slot = terminal.lock()?;
    let session = slot.as_ref().ok_or("the terminal has not started")?;
    session.resize(size).map_err(|e| e.to_string())
}
