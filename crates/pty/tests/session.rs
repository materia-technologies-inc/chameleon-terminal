//! Integration tests for `chamterm-pty`, run on Windows, macOS and Linux in CI.
//!
//! Every wait is for a condition with a deadline, never a fixed sleep.

use std::path::Path;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use chamterm_pty::{ExitStatus, Program, Session, SessionConfig, Size};

/// Long enough for a slow CI runner to start a shell; a pass never waits this long.
const DEADLINE: Duration = Duration::from_secs(30);

/// A program that runs one shell command and exits.
fn run_command(command: &str) -> Program {
    if cfg!(windows) {
        Program::new("cmd.exe", &["/d", "/c", command])
    } else {
        Program::new("/bin/sh", &["-c", command])
    }
}

/// An interactive shell with no profile, for tests that type into it.
fn bare_shell() -> Program {
    if cfg!(windows) {
        Program::new("powershell.exe", &["-NoLogo", "-NoProfile"])
    } else {
        Program::new("/bin/sh", &[])
    }
}

fn spawn(program: Program, cwd: &Path) -> Session {
    Session::spawn(&SessionConfig {
        program,
        cwd: cwd.to_path_buf(),
        size: Size::default(),
    })
    .expect("the session starts")
}

/// The terminal's side of a session, as xterm.js plays it in the app: it reads the output and answers the
/// queries a program sends its terminal.
///
/// Windows' pseudo-console asks where the cursor is (`ESC[6n`) when it starts, on some Windows versions, and holds
/// the program until it gets an answer; a test that never answers sees no output at all.
struct Terminal {
    seen: Vec<u8>,
    answered: usize,
}

const CURSOR_POSITION_QUERY: &str = "\x1b[6n";

impl Terminal {
    fn new() -> Self {
        Self {
            seen: Vec::new(),
            answered: 0,
        }
    }

    fn text(&self) -> String {
        String::from_utf8_lossy(&self.seen).into_owned()
    }

    /// Takes whatever output arrives within `wait`, and answers every new cursor-position query.
    fn pump(&mut self, session: &mut Session, wait: Duration) {
        if let Ok(chunk) = session.output().recv_timeout(wait) {
            self.seen.extend_from_slice(&chunk);
            let asked = self.text().matches(CURSOR_POSITION_QUERY).count();
            for _ in self.answered..asked {
                session.write(b"\x1b[1;1R").expect("the answer is sent");
            }
            self.answered = asked;
        }
    }
}

/// Reads output until it contains `needle`, and returns everything read. Panics at the deadline, showing what
/// arrived.
fn read_until(session: &mut Session, needle: &str) -> String {
    let start = Instant::now();
    let mut terminal = Terminal::new();
    while start.elapsed() < DEADLINE {
        terminal.pump(session, Duration::from_millis(100));
        if terminal.text().contains(needle) {
            return terminal.text();
        }
    }
    panic!(
        "no {needle:?} within {DEADLINE:?}; the output was:\n{}",
        terminal.text()
    );
}

/// Plays the terminal until the program ends, and returns how it ended. Panics at the deadline.
fn run_to_exit(session: &mut Session) -> ExitStatus {
    let start = Instant::now();
    let mut terminal = Terminal::new();
    while start.elapsed() < DEADLINE {
        if let Some(status) = session.try_wait().expect("the check succeeds") {
            return status;
        }
        terminal.pump(session, Duration::from_millis(100));
    }
    panic!(
        "the program did not end within {DEADLINE:?}; the output was:\n{}",
        terminal.text()
    );
}

/// Runs `f` on another thread and fails if it has not finished by the deadline.
fn finishes_within_deadline<T: Send + 'static>(
    what: &str,
    f: impl FnOnce() -> T + Send + 'static,
) -> T {
    let (done, finished) = mpsc::channel();
    thread::spawn(move || {
        let _ = done.send(f());
    });
    finished
        .recv_timeout(DEADLINE)
        .unwrap_or_else(|_| panic!("{what} did not finish within {DEADLINE:?}"))
}

fn temp_dir(prefix: &str) -> tempfile::TempDir {
    tempfile::Builder::new()
        .prefix(prefix)
        .tempdir()
        .expect("a temporary directory")
}

#[test]
fn output_arrives() {
    let dir = temp_dir("chamterm-output-");
    let mut session = spawn(run_command("echo chamterm-marker-7f3a"), dir.path());
    read_until(&mut session, "chamterm-marker-7f3a");
}

#[test]
fn program_starts_in_the_requested_directory() {
    let dir = temp_dir("chamterm-cwd-");
    let name = dir
        .path()
        .file_name()
        .expect("a named directory")
        .to_string_lossy()
        .into_owned();
    let print_cwd = if cfg!(windows) { "cd" } else { "pwd" };
    let mut session = spawn(run_command(print_cwd), dir.path());
    // macOS reports /var as /private/var and Windows may shorten the path, so match the unique directory name.
    read_until(&mut session, &name);
}

#[test]
fn resize_reaches_the_program() {
    let dir = temp_dir("chamterm-resize-");
    let mut session = spawn(bare_shell(), dir.path());
    session
        .resize(Size {
            rows: 33,
            cols: 101,
        })
        .expect("the resize succeeds");
    // The echoed command line holds the expressions, not their values, so only the program's answer matches.
    let ask = if cfg!(windows) {
        "Write-Output ('size=' + [Console]::WindowHeight + 'x' + [Console]::WindowWidth)\r"
    } else {
        "echo \"size=$(stty size | tr ' ' x)\"\n"
    };
    session.write(ask.as_bytes()).expect("the command is typed");
    read_until(&mut session, "size=33x101");
}

#[test]
fn exit_status_is_reported() {
    let dir = temp_dir("chamterm-exit-");
    let mut session = spawn(run_command("exit 3"), dir.path());
    let status = run_to_exit(&mut session);
    assert_eq!(status.code(), 3);
    assert!(!status.success());
}

#[test]
fn the_exit_watch_tells_another_thread() {
    let dir = temp_dir("chamterm-watch-");
    let mut session = spawn(run_command("exit 3"), dir.path());
    let watch = session.exit_watch();
    let (told, heard) = mpsc::channel();
    thread::spawn(move || {
        let _ = told.send(watch.wait());
    });
    // Nothing here asks the session: only the watch can report the end. The output never ends on Windows, so
    // this is how a window learns its shell has gone.
    let start = Instant::now();
    let mut terminal = Terminal::new();
    while start.elapsed() < DEADLINE {
        if let Ok(status) = heard.try_recv() {
            assert_eq!(status.code(), 3);
            return;
        }
        terminal.pump(&mut session, Duration::from_millis(100));
    }
    panic!(
        "the watch did not report the end within {DEADLINE:?}; the output was:\n{}",
        terminal.text()
    );
}

#[test]
fn kill_ends_the_program() {
    let dir = temp_dir("chamterm-kill-");
    let long_running = if cfg!(windows) {
        "ping -n 120 127.0.0.1 >NUL"
    } else {
        "sleep 120"
    };
    let mut session = spawn(run_command(long_running), dir.path());
    assert_eq!(
        session.try_wait().expect("the check succeeds"),
        None,
        "the program is still running before the kill"
    );
    session.kill().expect("the kill succeeds");
    let mut session = finishes_within_deadline("waiting after the kill", move || {
        session.wait().expect("the wait succeeds");
        session
    });
    assert!(
        session.try_wait().expect("the check succeeds").is_some(),
        "the program has ended"
    );
}

#[test]
fn dropping_a_running_session_ends_it_and_its_reader() {
    let dir = temp_dir("chamterm-drop-");
    let session = spawn(bare_shell(), dir.path());
    let pid = session
        .process_id()
        .expect("a running program has a process ID");
    assert!(process_is_running(pid), "the shell runs before the drop");
    // Drop joins the reader thread, so it returns only once the reader has stopped.
    finishes_within_deadline("dropping the session", move || drop(session));
    assert!(
        !process_is_running(pid),
        "the shell has ended after the drop"
    );
}

/// Asks the operating system whether process `pid` exists, through its own tools, so the test needs no
/// platform crate.
fn process_is_running(pid: u32) -> bool {
    if cfg!(windows) {
        let out = std::process::Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/NH", "/FO", "CSV"])
            .output()
            .expect("tasklist runs");
        String::from_utf8_lossy(&out.stdout).contains(&format!("\"{pid}\""))
    } else {
        std::process::Command::new("kill")
            .args(["-0", &pid.to_string()])
            .status()
            .expect("kill runs")
            .success()
    }
}
