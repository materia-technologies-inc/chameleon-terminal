//! PTY sessions for ChamTerm: spawn a program in a pseudo-terminal, write to it, read its output as a stream,
//! resize it, and end it.
//!
//! This crate never depends on Tauri, so later panes (file browser, editor, preview) cannot change it.
//! Platform differences live in the `platform` module only.

mod platform;

use std::fmt;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use portable_pty::{ChildKiller, CommandBuilder, MasterPty, PtySize, native_pty_system};

pub use platform::default_shell;

/// The size of a terminal, in character cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub rows: u16,
    pub cols: u16,
}

impl Default for Size {
    fn default() -> Self {
        Self { rows: 24, cols: 80 }
    }
}

impl From<Size> for PtySize {
    fn from(size: Size) -> Self {
        PtySize {
            rows: size.rows,
            cols: size.cols,
            pixel_width: 0,
            pixel_height: 0,
        }
    }
}

/// A program and its arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    pub path: String,
    pub args: Vec<String>,
}

impl Program {
    pub fn new(path: impl Into<String>, args: &[&str]) -> Self {
        Self {
            path: path.into(),
            args: args.iter().map(|a| (*a).to_owned()).collect(),
        }
    }
}

/// What to run, where, and at what size.
#[derive(Debug, Clone)]
pub struct SessionConfig {
    pub program: Program,
    pub cwd: PathBuf,
    pub size: Size,
}

impl SessionConfig {
    /// The user's default shell, started in `cwd`.
    pub fn shell_in(cwd: impl Into<PathBuf>) -> Self {
        Self {
            program: default_shell(),
            cwd: cwd.into(),
            size: Size::default(),
        }
    }
}

/// How a session's program ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExitStatus {
    code: u32,
}

impl ExitStatus {
    pub fn code(self) -> u32 {
        self.code
    }

    pub fn success(self) -> bool {
        self.code == 0
    }
}

/// Tells any thread when a session's program has ended. Clones watch the same program.
#[derive(Debug, Clone)]
pub struct ExitWatch(Arc<(Mutex<Option<ExitStatus>>, Condvar)>);

impl ExitWatch {
    fn new() -> Self {
        Self(Arc::new((Mutex::new(None), Condvar::new())))
    }

    fn set(&self, status: ExitStatus) {
        let (lock, changed) = &*self.0;
        *lock.lock().unwrap_or_else(|e| e.into_inner()) = Some(status);
        changed.notify_all();
    }

    /// How the program ended, or `None` while it still runs.
    pub fn status(&self) -> Option<ExitStatus> {
        *self.0.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Blocks until the program ends.
    pub fn wait(&self) -> ExitStatus {
        let (lock, changed) = &*self.0;
        let mut status = lock.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if let Some(status) = *status {
                return status;
            }
            status = changed.wait(status).unwrap_or_else(|e| e.into_inner());
        }
    }

    /// Blocks until the program ends or `timeout` passes.
    pub fn wait_timeout(&self, timeout: Duration) -> Option<ExitStatus> {
        let deadline = Instant::now() + timeout;
        let (lock, changed) = &*self.0;
        let mut status = lock.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if status.is_some() {
                return *status;
            }
            let left = deadline.checked_duration_since(Instant::now())?;
            status = changed
                .wait_timeout(status, left)
                .unwrap_or_else(|e| e.into_inner())
                .0;
        }
    }
}

/// How long dropping a session waits for its program to end after the hang-up, so a program that ignores it cannot
/// stall a window closing.
const DROP_GRACE: Duration = Duration::from_secs(2);

/// An error from the PTY, naming what was being done.
#[derive(Debug)]
pub struct Error {
    action: &'static str,
    source: anyhow::Error,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.action, self.source)
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

fn pty_err(action: &'static str) -> impl FnOnce(anyhow::Error) -> Error {
    move |source| Error { action, source }
}

fn io_err(action: &'static str) -> impl FnOnce(std::io::Error) -> Error {
    move |source| Error {
        action,
        source: source.into(),
    }
}

/// One program running in a pseudo-terminal.
///
/// A thread owns the program and waits for it, so its end is known even while nothing reads the output; on Windows
/// the output does not end when the program does.
///
/// Dropping a session ends its program if it is still running, closes the pseudo-terminal, and waits for the
/// thread reading its output, so no reader thread outlives its session.
pub struct Session {
    killer: Box<dyn ChildKiller + Send + Sync>,
    process_id: Option<u32>,
    exit: ExitWatch,
    writer: Option<Box<dyn Write + Send>>,
    master: Option<Box<dyn MasterPty + Send>>,
    output: Receiver<Vec<u8>>,
    reader: Option<JoinHandle<()>>,
}

impl Session {
    /// Starts `config.program` in `config.cwd`, in a pseudo-terminal of `config.size`.
    pub fn spawn(config: &SessionConfig) -> Result<Self> {
        let pair = native_pty_system()
            .openpty(config.size.into())
            .map_err(pty_err("opening a pseudo-terminal"))?;

        let mut command = CommandBuilder::new(&config.program.path);
        command.args(&config.program.args);
        command.cwd(&config.cwd);
        command.env("TERM", "xterm-256color");
        command.env("COLORTERM", "truecolor");
        command.env("TERM_PROGRAM", "ChamTerm");

        let mut child = pair
            .slave
            .spawn_command(command)
            .map_err(pty_err("starting the program"))?;
        let killer = child.clone_killer();
        let process_id = child.process_id();
        let exit = ExitWatch::new();
        let watch = exit.clone();
        thread::Builder::new()
            .name("chamterm-pty-waiter".into())
            .spawn(move || {
                // A failed wait means the program can no longer be waited for; report it as ended.
                let code = child.wait().map_or(u32::MAX, |s| s.exit_code());
                watch.set(ExitStatus { code });
            })
            .map_err(io_err("starting the exit waiter"))?;
        // The child holds its own handle to the terminal; ours would keep it open after the child exits.
        drop(pair.slave);

        let mut reader = pair
            .master
            .try_clone_reader()
            .map_err(pty_err("opening the output"))?;
        let writer = pair
            .master
            .take_writer()
            .map_err(pty_err("opening the input"))?;

        let (sender, output) = mpsc::channel();
        let reader = thread::Builder::new()
            .name("chamterm-pty-reader".into())
            .spawn(move || {
                let mut buffer = [0u8; 8192];
                loop {
                    match reader.read(&mut buffer) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => {
                            if sender.send(buffer[..n].to_vec()).is_err() {
                                break;
                            }
                        }
                    }
                }
            })
            .map_err(io_err("starting the output reader"))?;

        Ok(Self {
            killer,
            process_id,
            exit,
            writer: Some(writer),
            master: Some(pair.master),
            output,
            reader: Some(reader),
        })
    }

    /// The program's output, in the order it was written, in chunks as they arrive. A chunk may end in the
    /// middle of a UTF-8 character or an escape sequence.
    pub fn output(&self) -> &Receiver<Vec<u8>> {
        &self.output
    }

    /// Takes the output stream, so another thread can read it while the session is used elsewhere. The session's
    /// own [`output`](Self::output) is empty afterwards.
    pub fn take_output(&mut self) -> Receiver<Vec<u8>> {
        std::mem::replace(&mut self.output, mpsc::channel().1)
    }

    /// Sends `bytes` to the program as if typed.
    pub fn write(&mut self, bytes: &[u8]) -> Result<()> {
        let writer = self
            .writer
            .as_mut()
            .expect("the writer lives as long as the session");
        writer
            .write_all(bytes)
            .map_err(io_err("writing to the program"))?;
        writer.flush().map_err(io_err("writing to the program"))
    }

    /// Tells the program the terminal is now `size`.
    pub fn resize(&self, size: Size) -> Result<()> {
        self.master
            .as_ref()
            .expect("the master lives as long as the session")
            .resize(size.into())
            .map_err(pty_err("resizing the terminal"))
    }

    /// The program's process ID.
    pub fn process_id(&self) -> Option<u32> {
        self.process_id
    }

    /// How the program ended, or `None` while it still runs.
    pub fn try_wait(&mut self) -> Result<Option<ExitStatus>> {
        Ok(self.exit.status())
    }

    /// Waits for the program to end.
    pub fn wait(&mut self) -> Result<ExitStatus> {
        Ok(self.exit.wait())
    }

    /// A watch on the program's end, for another thread.
    pub fn exit_watch(&self) -> ExitWatch {
        self.exit.clone()
    }

    /// Ends the program: on Windows by terminating it, on macOS and Linux with a hang-up (`SIGHUP`), as closing a
    /// terminal does.
    pub fn kill(&mut self) -> Result<()> {
        if self.exit.status().is_some() {
            return Ok(());
        }
        platform::kill(self.killer.as_mut()).map_err(io_err("ending the program"))
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.kill();
        // Closing the terminal ends the reader's blocking read; on Windows nothing else does. On macOS and Linux it
        // also hangs up the terminal, a second signal to end.
        self.writer.take();
        self.master.take();
        self.exit.wait_timeout(DROP_GRACE);
        if let Some(reader) = self.reader.take() {
            let _ = reader.join();
        }
    }
}
