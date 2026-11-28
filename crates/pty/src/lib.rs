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
use std::thread::{self, JoinHandle};

use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};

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
/// Dropping a session kills its program if it is still running, closes the pseudo-terminal, and waits for the
/// thread reading its output, so no reader thread outlives its session.
pub struct Session {
    child: Box<dyn Child + Send + Sync>,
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

        let child = pair
            .slave
            .spawn_command(command)
            .map_err(pty_err("starting the program"))?;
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
            child,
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

    /// The program's process ID, while it runs.
    pub fn process_id(&self) -> Option<u32> {
        self.child.process_id()
    }

    /// How the program ended, or `None` while it still runs.
    pub fn try_wait(&mut self) -> Result<Option<ExitStatus>> {
        self.child
            .try_wait()
            .map(|status| {
                status.map(|s| ExitStatus {
                    code: s.exit_code(),
                })
            })
            .map_err(io_err("checking the program"))
    }

    /// Waits for the program to end.
    pub fn wait(&mut self) -> Result<ExitStatus> {
        self.child
            .wait()
            .map(|s| ExitStatus {
                code: s.exit_code(),
            })
            .map_err(io_err("waiting for the program"))
    }

    /// Ends the program.
    pub fn kill(&mut self) -> Result<()> {
        self.child.kill().map_err(io_err("ending the program"))
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
        // Closing the terminal ends the reader's blocking read; on Windows nothing else does.
        self.writer.take();
        self.master.take();
        if let Some(reader) = self.reader.take() {
            let _ = reader.join();
        }
    }
}
