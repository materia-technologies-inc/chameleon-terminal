---
kind: plan
scope: product
status: draft
confidence: medium
version: '1.14'
created: 2026-11-27
updated: 2026-11-29
last-reviewed: 2026-11-28
owners:
  - Mark Stega
open-questions: []
blocked-on: null
related:
  - docs/product/product-requirements.md
  - docs/plans/chameleon-environment.md
tags:
  - plan
  - mvp
  - ci
---

# Build, test and deploy plan

**How ChamTerm gets from an empty repository to the MVP in the
[product requirements](product-requirements.md) (section 3), in small steps.** Each step
builds, is tested, and produces something that runs, before the next step starts.

## Table of Contents

- [Rules for every step](#rules-for-every-step)
- [Toolchain](#toolchain)
- [Phase 0 — Foundation](#phase-0--foundation)
- [Phase 1 — MVP](#phase-1--mvp)
- [Verification](#verification)
- [Risks](#risks)
- [Change Log](#change-log)

## Rules for every step

These hold at the end of every step, and a step is not complete until they are checked again for it.

- [ ] CI is green on Windows, macOS and Linux: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`,
  the frontend's type check, lint and unit tests, and a `tauri build`.
- [ ] The step's own tests have been seen to fail: each test that guards a behavior is run once against a
  broken version and goes red.
- [ ] The step's **Done when** items are checked here, and this plan's change log records it.
- [ ] Anything learned that changes a requirement is written into the requirements, with a change-log entry there.

## Toolchain

| Concern | Choice | Pinned in |
| :------ | :----- | :-------- |
| Rust | `1.100.1`, the Materia standard | `rust-toolchain.toml` |
| Node | `26.13.1`, the Materia standard | `.node-version` |
| Package manager | `pnpm` `12.24.0`, the Materia standard | `package.json` `packageManager` |
| The standard itself | chameleon's `toolchain.jsonc`, copied | `toolchain.jsonc` |
| App framework | Tauri v2, `@tauri-apps/cli` | `Cargo.toml`, `package.json` |
| Frontend build | Vite + TypeScript | `package.json` |
| Terminal | `@xterm/xterm`, `@xterm/addon-webgl`, `@xterm/addon-fit` | `package.json` |
| UI components | `chameleon-components-web`, the latest public release from npm (`27.0.0-preview.2` today) | `package.json` |
| PTY | `portable-pty` | `crates/pty/Cargo.toml` |
| CI | GitHub Actions: `windows-latest`, `macos-latest`, `ubuntu-latest` | `.github/workflows/ci.yml` |

## Phase 0 — Foundation

### Step 0.1 — Repository skeleton

- **Build:** the root files `.gitignore`, `.editorconfig`, `.gitattributes` (LF everywhere), `rust-toolchain.toml`,
  `.node-version`, an MIT `LICENSE`, and the `docs/` folders `adr/`, `design/`, `plans/` and `dev/`.
  `CONTRIBUTING.md` says a contributor needs their own Chameleon license to build ChamTerm, and that Materia reviews
  every pull request and makes every release. `CODEOWNERS` names Materia, and `main` requires a code owner's
  approval to merge.
- **Test:** a clone made with `core.autocrlf=true` holds no CRLF; the commit before `.gitattributes`, cloned the
  same way, holds three files with CRLF, so the check can fail. Count CR bytes with a script: Git Bash's `grep` does
  not see them.
- **Done when:**
  - [x] A fresh clone on Windows has no CRLF in its working tree.
  - [ ] A pull request to `main` cannot merge without a Materia approval. The `main` ruleset is active, with
    admins and `MateriaAdmins` bypassing for pull requests only (2026-11-28); checked on the first pull request.
  - [x] [ADR 0001](../adr/0001-use-tauri-v2.md) records the stack choice.

### Step 0.2 — Empty Cargo workspace and CI

- **Build:** a root `Cargo.toml` workspace (edition 2024, `unsafe_code` forbidden) with one placeholder crate,
  `crates/config` (`chamterm-config`), holding the config file's name.
  `.github/workflows/ci.yml` runs fmt, clippy and tests on all three operating systems.
- **Test:** one unit test in `crates/config`.
- **Deploy:** none.
- **Done when:**
  - [x] CI is green on all three operating systems: run 46153998925, Rust 1.88.0 installed from
    `rust-toolchain.toml` on each runner.
  - [x] A deliberately failing test turns CI red, and is then removed: run 46154497319 failed at Test on all three;
    the revert is green.

## Phase 1 — MVP

### Step 1.1 — An empty ChamTerm window

- **Build:** `src-tauri/` and `src/` from the Tauri v2 + Vite + TypeScript template, renamed to ChamTerm with the
  bundle identifier `tech.materia.chamterm`. `src-tauri` joins the Cargo workspace. Chameleon's web components are
  installed and one `cw-*` element renders in the window, with a Chameleon theme applied.
- **Test:** CI runs `pnpm tauri build` on all three operating systems and keeps the bundles as workflow artifacts.
- **Deploy:** the CI artifacts, unsigned. This is the first build anyone can install.
- **Done when:**
  - [ ] The window opens titled "ChamTerm" on Windows and macOS, and on Linux under both Wayland and X11.
    Windows checked (Mark, 2026-11-28, the CI installer); macOS and Linux wait for a machine.
  - [ ] The `cw-*` element renders and is themed in all three webviews (WebView2, WKWebView, WebKitGTK).
    WebView2 checked: Noto Sans from the bundle, the theme's surface, the tonal button, no watermark.
  - [x] The size Chameleon adds to the frontend bundle is recorded, as a baseline for step 1.12: the whole frontend
    is 2.65 MB of JavaScript (671 kB gzipped) and 116 kB of CSS, almost all of it Chameleon, because importing the
    package registers every `cw-*` component.
  - [x] CI builds and bundles on all three operating systems (run 46171783155): `.msi` and NSIS on Windows, `.dmg`
    on macOS, `.deb`, `.rpm` and AppImage on Linux. The installers are 17 MB, 9 MB and 103 MB as artifacts; the
    AppImage carries its own WebKitGTK.
  - [x] `docs/dev/building.md` describes the local setup on each operating system, including Linux's
    `webkit2gtk-4.1` packages.

### Step 1.2 — The PTY crate

- **Build:** `crates/pty` (`chamterm-pty`), with no Tauri dependency: spawn a shell in a given directory, write to it,
  read its output as a stream, resize it, and report its exit status. The default shell: `pwsh` when installed,
  otherwise Windows PowerShell, on Windows; `$SHELL` as a login shell on macOS and Linux.
- **Test:** integration tests on all three operating systems:
  - spawning `echo` returns its output;
  - the child's working directory is the one requested;
  - a resize reaches the child, read back with `stty size` or `[Console]::WindowWidth`;
  - the exit status is reported;
  - killing the session reaps the child process;
  - dropping a running session ends the program and its reader thread.

  The tests play the terminal's part: on some Windows versions (GitHub's Windows Server runners) the pseudo-console
  asks for the cursor position (`ESC[6n`) at start and holds the program until it is answered.
- **Deploy:** none; it is a library.
- **Done when:**
  - [x] The tests pass on all three operating systems in CI: run 46176745512. Each was seen to fail with its
    behavior broken, on Windows.
  - [x] No PTY reader thread outlives its session: dropping a session joins it, and the test fails when the
    terminal is left open.

### Step 1.3 — One terminal in the window

- **Build:** xterm.js fills the window and binds to one PTY session through Tauri commands (`write` and `resize`)
  and a Tauri channel for output. The `fit` addon resizes the PTY with the window.
- **Test:**
  - A Rust test checks the bridge: output is delivered in order, and bytes split across reads stay intact
    (UTF-8 and escape sequences).
  - A manual check on each operating system: `vim`, `htop` (or `btm` on Windows), `claude`, and a resize while
    each is running. On Windows Server and older Windows 10, the window shows a prompt at all only because
    xterm.js answers the pseudo-console's cursor-position query; the check includes such a machine where one is
    available.
- **Deploy:** the CI artifacts.
- **Built:** output travels as raw bytes on the channel and is never decoded in Rust; chunks already waiting are
  joined into messages of up to 64 KiB. Input is sent as raw bytes, one request at a time, so keystrokes and pastes
  keep their order. The shell starts in ChamTerm's working directory; a reload of the webview ends the old shell and
  starts a new one. When the shell exits, the window closes (Mark); a thread waits on the program, because on
  Windows the output does not end when the shell does. xterm.js 6.0.0 with the fit addon 0.11.0; its background and text come from the Chameleon theme.
- **Done when:**
  - [x] The bridge's four tests pass on all three operating systems (run 46191482099), each seen to fail with its
    behavior broken: order, cuts inside a character and an escape sequence, bounded messages, and stopping when
    the webview has gone.
  - [ ] The manual check passes on Windows and macOS, and is recorded for Linux. Windows, first run (Mark,
    2026-11-29, `pnpm tauri dev`): the prompt, `echo héllo €`, a Unicode paste, `claude` with a resize, and `exit`
    closing the window pass. Colors were unreadable on the light background (xterm.js's yellow is 1.3:1), so
    ChamTerm now sets its own 16 colors for light and dark, each at least 4.5:1, to be checked again. vim and `btm`
    are not checked on Windows (Mark). Ctrl+R, Ctrl+F and Ctrl+P reach the shell. Clicking a link in Claude Code
    broke the terminal: xterm.js asked with `confirm()` and opened the link in the webview, a call to the host
    failed, Tauri moved every later call to its `postMessage` fallback, and `terminal_write` refused its JSON. Now
    `terminal_write` takes both, a Ctrl+click (Cmd+click) opens `http` and `https` links in the default browser, and
    the webview cannot leave ChamTerm's pages. Windows, second run (Mark, 2026-11-29): the colors are readable in
    light and dark, a plain click on a link leaves the terminal alone, and a Ctrl+click opens the browser. Windows
    passes; macOS waits for a machine, and Linux is not yet recorded.
  - [x] `docs/dev/manual-checks.md` lists the check, so later steps can repeat it.

### Step 1.4 — GPU rendering with a fallback

- **Build:** load the WebGL addon; on a WebGL context failure or loss, fall back to the canvas renderer, and log
  which renderer is in use.
- **Test:**
  - A unit test forces a context loss and checks the fallback.
  - A scroll benchmark in a script (`scripts/bench-scroll`) prints a large file and records the frame rate.
- **Built:** `@xterm/addon-webgl` 0.19.0. xterm.js 6 has no canvas renderer (its canvas addon stops at xterm.js 5),
  so the fallback is xterm.js's own DOM renderer; the renderer in use, and the reason for a fallback, go to the
  webview's console. `bun scripts/bench-scroll.ts [file]` prints the file, or 300,000 generated lines, between two
  private escape sequences (`OSC 7701`); in a development build the terminal counts the frames it draws between them
  and answers on the script's input, as a terminal answers a query, and the script prints the result. The frontend
  tests run on Node's test runner (`pnpm test`), in CI on all three operating systems.
- **Done when:**
  - [x] The fallback's four tests pass and the meter's three, on all three operating systems (run 46326913162), each seen to fail with its behavior broken: WebGL
    that cannot start or load, a lost context (once), frames counted per run, and the answer.
  - [ ] Scrolling runs at 60 fps or better on Windows and macOS, measured; Linux is measured and recorded.

### Step 1.5 — `chamterm [path]` and the window title

- **Build:** parse the command line. A path sets the window's root; no path means the current directory, exactly as
  `chamterm .` does. The terminal starts in that root, and the title is `<DirectoryName> — ChamTerm`. A missing or
  unreadable path is an error on stderr and a non-zero exit, and no window opens. A desktop launch opens a directory
  picker instead: the Start-menu shortcut and the Linux `.desktop` file pass `--picker`, and on macOS a launch from
  Finder or the Dock (which LaunchServices starts with no controlling terminal) is treated the same way. Cancelling
  the picker exits without a window.
- **Test:** unit tests for argument parsing: none, `.`, relative, absolute, `~`, a path with spaces, a missing path,
  a file instead of a directory, `--picker`. A test that `chamterm` and `chamterm .` produce the same root.
- **Deploy:** `docs/dev/building.md` says how to put the dev build's `chamterm` on PATH.
- **Done when:**
  - [ ] Both launch forms open the same directory on all three operating systems.
  - [ ] A desktop launch shows the picker on all three operating systems; a shell launch never does.

### Step 1.6 — Repository and worktree identity

- **Build:** `crates/workspace` (`chamterm-workspace`) finds the repository, branch and worktree for a directory, by
  reading `.git` directly or through `gix`; no `git` executable is required. The title becomes
  `<RepoName> [<Branch/Worktree>] — ChamTerm` inside a repository, and stays `<DirectoryName> — ChamTerm` outside one.
  The title updates when the branch changes.
- **Test:** fixtures built in a temporary directory: a plain directory, a repository, a linked worktree, a detached
  HEAD, a subdirectory of a repository, a bare repository.
- **Done when:**
  - [ ] Two worktrees of the same repository show different titles in the Windows taskbar and the macOS Window menu.
  - [ ] On Linux, the windows group under the app ID `tech.materia.chamterm`.

### Step 1.7 — One process per window

- **Build:** every window is its own ChamTerm process, so a crash takes down only that window's sessions (Mark). A
  process claims its root with a lock file and a local socket (a named pipe on Windows, a Unix socket on macOS and
  Linux), both named from a hash of the root. A second `chamterm` for that root connects, asks the owner to focus its
  window, and exits; `--new-window` skips the check. A lock whose socket does not answer was left by a crash, and the
  new process takes it over. Roots are compared after resolving symlinks and, on Windows and macOS, case.
- **Test:** integration tests:
  - two roots give two processes;
  - killing one leaves the other's sessions running;
  - launching the first root again focuses its window and starts no process;
  - `--new-window` starts a third;
  - after a kill, launching that root opens a new window.
- **Done when:**
  - [ ] Each window is a separate process on all three operating systems, and killing one leaves the others running.
  - [ ] Killing a window's webview process (WebView2, WebKit) affects only that window. WebView2 shares one browser
    process among apps that use the same user data folder, so each ChamTerm process gets its own.
  - [ ] The memory of one idle window is recorded on each operating system.
  - [ ] On Windows, every process uses the one app ID `tech.materia.chamterm`, as VS Code does. With Windows'
    "Combine taskbar buttons: Never", and in Start11, each window is its own taskbar entry; with Windows' default,
    they group under one icon with a preview per window.

### Step 1.8 — Tabs

- **Build:** a tab bar from Chameleon components. On macOS `Cmd+T` opens a tab in the window's root, `Cmd+W` closes
  one and `Cmd+1–9` switches; on Windows and Linux they are `Ctrl+Shift+T`, `Ctrl+Shift+W` and `Alt+1–9`. Each tab owns its PTY session. Closing a window ends all of its sessions. A tab closes when its shell
  exits, and the window when its last shell does (Mark).
- **Test:**
  - Frontend unit tests for the tab state: open, close, switch, close the active tab, close the last tab.
  - A Rust test that closing a window leaves no child processes.
  - A manual check that keys ChamTerm does not bind still reach `vim`, the shell and Claude Code; on Windows and
    Linux, `Ctrl+W` deletes a word in the shell and `Ctrl+T` reaches it too.
- **Done when:**
  - [ ] Every new tab starts in the window's root.
  - [ ] No orphaned shell is left after closing a window, checked on all three operating systems.

### Step 1.9 — Activity and completion on background tabs

- **Build:** a background tab shows when output is arriving, and when it has finished. Finished means any of:
  the shell exits; a BEL character; an OSC 9 or OSC 777 notification (Claude Code sends these when it needs
  attention); or an OSC 133 "command finished" mark, when shell integration is installed.
- **Test:** unit tests feed byte streams with each signal, split at every position across two reads, and check the
  tab state.
- **Done when:**
  - [ ] A Claude Code session in a background tab shows its completion when Claude stops for input.

### Step 1.10 — Desktop notifications

- **Build:** through `tauri-plugin-notification`, a completion from step 1.9 raises a desktop notification when the
  window is unfocused and the command ran longer than a set time. Clicking the notification focuses the window and tab.
- **Test:** a unit test for the rule (focused or not, duration); a manual check on each operating system.
- **Done when:**
  - [ ] A notification appears on all three operating systems, and none appears while the window is focused.

### Step 1.11 — Configuration

- **Build:** `crates/config` (`chamterm-config`) reads `config.toml` from the platform config directory: the default
  shell, font family and size, color theme, and keybindings. A missing file means the defaults; an invalid file
  shows the error in the window and falls back to the defaults.
- **Test:** unit tests for the defaults, every field, unknown keys, invalid values, and the platform path,
  including `$XDG_CONFIG_HOME`.
- **Done when:**
  - [ ] `docs/dev/configuration.md` documents every key.
  - [ ] A changed setting takes effect in a new window.

### Step 1.12 — Startup performance

- **Build:** a startup timer from process start to the first prompt painted, logged in development builds.
- **Test:** a script that launches the release build 20 times on each operating system and reports the median.
- **Done when:**
  - [ ] The median cold window startup is under 300 ms on Windows and macOS, measured; Linux is recorded.

### Step 1.13 — No network, except an opt-in update check

- **Build:** a Tauri CSP and capabilities that allow no network access from the webview. One Rust module,
  `update_check`, may reach the network: when `check_for_updates = true` in `config.toml` (default `false`), it asks
  the GitHub Releases API for the latest version, at most once a day, and shows a notice in the tab bar. It never
  downloads or installs anything.
- **Test:**
  - CI fails if an HTTP client crate is used anywhere but `update_check`.
  - Unit tests for the version comparison and the once-a-day rule.
  - A manual check with a network monitor: no connection with the default config; one request to `api.github.com`
    with the check on.
- **Done when:**
  - [ ] Zero Bloat (requirements, section 5) is checked.

### Step 1.14 — Release builds

- **Build:** a release workflow, started by Materia and by no one else, builds the installers: `.msi` and NSIS on Windows, `.dmg` on macOS,
  `.deb`, `.rpm` and AppImage on Linux. Each installer puts `chamterm` on PATH.
- **Test:** install each package on a clean machine or VM, then run `chamterm .` and the manual check.
- **Deploy:** a GitHub Release, unsigned (Mark), published by Materia. `docs/dev/installing.md` explains getting
  past Windows SmartScreen and macOS Gatekeeper (`xattr -d com.apple.quarantine`) for an unsigned build. Signing,
  notarization, winget, Homebrew and Linux repositories come after the MVP.
- **Done when:**
  - [ ] Every MVP requirement in section 3 of the requirements is checked against the release build.

## Verification

The MVP is done when step 1.14's release build passes every **Done when** item above, re-checked on that build
rather than on a development build.

## Risks

- **WebKitGTK's WebGL on Linux** may miss 60 fps on some drivers. Step 1.4's fallback keeps it usable, and Linux
  stays Tier 2 until it is measured.
- **ConPTY differences** between Windows versions, and whether to ship `OpenConsole.exe` or use the system's
  `conhost`. Step 1.2 tests on `windows-latest` only; an older Windows 10 build needs a manual check.
- **Keybinding conflicts** between ChamTerm and the programs it runs, mostly `Ctrl` on Windows and Linux, where it is
  both ChamTerm's modifier and the terminal's. Step 1.8's manual check is where this shows up.
- **Chameleon's bundle adds to startup.** Step 1.1 records its size, and step 1.12 shows whether only the
  components ChamTerm uses must be loaded.
- **A process per window costs memory**: each window carries its own webview. Step 1.7 records it.
- **Tauri is held at 2.11** from when the standard's Rust was 1.88. Rust 1.100.1 allows 2.12; moving is its own
  change, with pnpm's minimum release age deciding the version.
- **The copied `toolchain.jsonc` can drift** from chameleon's until the Chameleon environment serves the standard.
  Nothing checks the copy against the pins in `rust-toolchain.toml`, `.node-version` and `package.json` yet.
- **`resize_reaches_the_program` fails under heavy load on Windows**: with the CPU at 100% it failed 2 runs in 3
  locally, on the code before and after step 1.3's exit watch alike, because PowerShell had not answered within the
  30-second deadline. CI has not seen it. Reproduce: `cargo test -p chamterm-pty --test session` beside a build.
- **Startup under 300 ms** is tight for a webview on Windows (WebView2's first start). Step 1.12 measures it early
  enough to change course.

## Change Log

| Date       | Version | Author | Change  |
| :--------- | :------ | :----- | :------ |
| 2026-11-29 | 1.14    | Mark Stega & Claude | **Step 1.4 built**: WebGL with the DOM renderer as the fallback, since xterm.js 6 has no canvas renderer; the scroll benchmark and its meter; frontend tests on Node's test runner. The frame rate waits to be measured |
| 2026-11-29 | 1.13    | Mark Stega & Claude | **Step 1.3's manual check passes on Windows** (Mark): readable colors in light and dark, and links that open in the browser only on Ctrl+click |
| 2026-11-29 | 1.12    | Mark Stega & Claude | **Links open in the browser on Ctrl+click** (Cmd+click on macOS), after a click on a link broke the terminal; the webview stays on ChamTerm's pages, and input survives Tauri's IPC fallback. vim and `btm` are not checked on Windows (Mark) |
| 2026-11-29 | 1.11    | Mark Stega & Claude | **Step 1.3's first manual check on Windows** (Mark) recorded; ChamTerm's own 16 colors for light and dark, at least 4.5:1, replace xterm.js's, which are made for a dark background |
| 2026-11-28 | 1.10    | Mark Stega & Claude | **The window closes when its last shell exits** (Mark); the open question is closed. `chamterm-pty` gains an exit watch, tested and seen to fail, and corrects portable-pty 0.9.0's Windows killer, which reports success as failure. A risk added: the resize test fails under heavy load |
| 2026-11-28 | 1.9     | Mark Stega & Claude | **Step 1.3 built**: xterm.js 6.0.0 bound to one PTY session, output as raw bytes on a channel, input in order; the bridge's four tests green on all three operating systems and each seen to fail. The manual check waits; an open question added: what the window does when the shell exits |
| 2026-11-28 | 1.8     | Mark Stega & Claude | **The Materia standard moved** (Mark): Rust `1.100.1`, Node `26.13.1`, pnpm `12.24.0`, from chameleon's new `toolchain.jsonc`, now copied to the repository root until the Chameleon environment serves it. The Rust risk on Tauri becomes a choice; a drift risk added |
| 2026-11-28 | 1.7     | Mark Stega & Claude | **Step 1.2 done**: `chamterm-pty` and six integration tests, green on all three operating systems and each seen to fail with its behavior broken. The tests answer the pseudo-console's cursor-position query, which GitHub's Windows Server runners send and Windows 11 does not; step 1.3's manual check notes it<br><br>**Step 1.1 checked on Windows** (Mark): the window, title, bundled font, theme and `cw-button` render from the CI installer; macOS and Linux wait for a machine |
| 2026-11-28 | 1.6     | Mark Stega & Claude | **Step 1.1 built**: the Tauri host and a Vite + TypeScript 7.0.2 frontend with Chameleon `27.0.0-preview.2`, its license grant, a theme that follows the OS, and bundled fonts. CI green on all three operating systems, with installers kept as artifacts; the bundle size recorded. The window and the themed `cw-button` wait for a manual check on each operating system<br><br>**Tauri 2.11** (crate 2.11.6, api 2.11.1, cli 2.11.5): Rust 1.88 allows no later crate, and 2.13.0, published that day, failed pnpm's minimum release age; a risk added |
| 2026-11-28 | 1.5     | Mark Stega & Claude | **Step 0.2 done**: the Cargo workspace, `chamterm-config`, and `ci.yml` (fmt, clippy, tests) green on Windows, macOS and Linux; a deliberately failing test turned all three red, then was reverted<br><br>**The toolchain is the Materia standard** (Mark): Rust `1.88.0`, Node `24.14.1`, pnpm `12.15.0`, chameleon's pins, until [the Chameleon environment](../plans/chameleon-environment.md) makes one standard for every Materia repository |
| 2026-11-28 | 1.4     | Mark Stega & Claude | **Step 0.1 built**: `.gitattributes` (LF), `.editorconfig`, `.gitignore`, Rust `1.100.1` and Node `26.13.1` pinned, the MIT `LICENSE`, `CONTRIBUTING.md`, `CODEOWNERS` naming `MateriaAdmins`, ADR 0001, and the `docs/` folders. The CRLF check passes, and was seen to fail on the commit before. The `main` ruleset (Mark) requires a code owner's approval, with bypass for pull requests only; its check waits for the first pull request |
| 2026-11-27 | 1.3     | Mark Stega & Claude | **Taskbar entries follow the user's taskbar** (Mark): one app ID for every process, as VS Code does, so each window is its own entry in Start11 or with "Combine taskbar buttons: Never", and grouped under Windows' default; checked in step 1.7 |
| 2026-11-27 | 1.2     | Mark Stega & Claude | **MIT license** (Mark), in step 0.1<br><br>**Contributors need their own Chameleon license; Materia approves every pull request and makes every release** (Mark): `CONTRIBUTING.md`, `CODEOWNERS` and a required approval on `main` in step 0.1; only Materia starts the release workflow in step 1.14<br><br>**`chameleon-components-web` from npm**, the latest public release, `27.0.0-preview.2` today (Mark)<br><br>**One process per window** (Mark), so a crash takes down one window, not every session: step 1.7 rewritten around a lock and a local socket per root, with crash-isolation tests and a WebView2 user data folder per process; a memory risk added<br><br>**GitHub Releases, unsigned** (Mark), in step 1.14; signing and other channels after the MVP<br><br>**An opt-in update check** (Mark), off by default, in step 1.13<br><br>**A new open question**: whether each window gets its own taskbar button on Windows |
| 2026-11-27 | 1.1     | Mark Stega & Claude | **Chameleon `cw-*` components for the UI** (Mark): installed and themed in step 1.1, the tab bar in step 1.8; a new open question about the release and registry; a startup risk<br><br>**A desktop launch opens a directory picker** (Mark), in step 1.5<br><br>**A second launch focuses the directory's window** (Mark), and `--new-window` opens another, in step 1.7<br><br>**Tab keys on Windows and Linux are `Ctrl+Shift`/`Alt`** (Mark), in step 1.8 |
| 2026-11-27 | 1.0     | Mark Stega & Claude | **Created**: Phase 0 (two steps) and Phase 1 (fourteen steps) to the MVP, the rules for every step, the toolchain, verification and risks; five open questions |
