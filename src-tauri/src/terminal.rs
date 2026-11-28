//! The window's terminal: the Tauri commands that bind xterm.js to one PTY session.
//!
//! Output goes to the webview on a Tauri channel, as raw bytes (see `bridge`). Input arrives as a raw request body,
//! so keystrokes and pastes are bytes end to end. When the shell exits, the window closes (Mark, 2026-11-28).

use std::sync::{Mutex, MutexGuard};
use std::thread;

use chamterm_pty::{Session, SessionConfig, Size};
use tauri::ipc::{Channel, InvokeBody, InvokeResponseBody, Request};
use tauri::{Manager, State, WebviewWindow};

use crate::bridge;

/// The window's one session, once the webview has started it, and how many have been started: a session replaced
/// by a reload must not close the window when it ends.
#[derive(Default)]
pub struct Terminal(Mutex<Slot>);

#[derive(Default)]
struct Slot {
    started: u64,
    session: Option<Session>,
}

impl Terminal {
    fn lock(&self) -> Result<MutexGuard<'_, Slot>, String> {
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
/// `output`. A second start (the webview reloaded) ends the first shell. When the shell exits, the window closes.
#[tauri::command]
pub fn terminal_start(
    rows: u16,
    cols: u16,
    output: Channel<InvokeResponseBody>,
    window: WebviewWindow,
    terminal: State<'_, Terminal>,
) -> Result<(), String> {
    let mut slot = terminal.lock()?;
    slot.session.take();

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

    slot.started += 1;
    let this_start = slot.started;
    let exit = session.exit_watch();
    thread::Builder::new()
        .name("chamterm-exit".into())
        .spawn(move || {
            exit.wait();
            let terminal = window.state::<Terminal>();
            let Ok(mut slot) = terminal.lock() else {
                return;
            };
            if slot.started == this_start {
                let ended = slot.session.take();
                drop(slot);
                drop(ended);
                let _ = window.close();
            }
        })
        .map_err(|e| format!("starting the exit thread: {e}"))?;

    slot.session = Some(session);
    Ok(())
}

/// Sends the request's bytes to the shell as typed.
#[tauri::command]
pub fn terminal_write(request: Request<'_>, terminal: State<'_, Terminal>) -> Result<(), String> {
    let InvokeBody::Raw(bytes) = request.body() else {
        return Err("terminal_write takes raw bytes".to_owned());
    };
    let mut slot = terminal.lock()?;
    let session = slot
        .session
        .as_mut()
        .ok_or("the terminal has not started")?;
    session.write(bytes).map_err(|e| e.to_string())
}

/// Tells the shell the terminal is now `rows` by `cols`.
#[tauri::command]
pub fn terminal_resize(rows: u16, cols: u16, terminal: State<'_, Terminal>) -> Result<(), String> {
    let size = size(rows, cols)?;
    let slot = terminal.lock()?;
    let session = slot
        .session
        .as_ref()
        .ok_or("the terminal has not started")?;
    session.resize(size).map_err(|e| e.to_string())
}
