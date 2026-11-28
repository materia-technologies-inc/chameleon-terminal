---
kind: requirements
scope: product
status: draft
confidence: medium
version: '1.5'
created: 2026-11-27
updated: 2026-11-28
last-reviewed: 2026-11-27
owners:
  - Mark Stega
open-questions: []
blocked-on: null
related:
  - docs/product/build-test-deploy-plan.md
tags:
  - requirements
  - mvp
---

# ChamTerm Product Requirements: Lightweight Workspace & AI Terminal Harness

## 1. Overview & Vision
A fast, open-source (MIT), cross-platform terminal and lightweight workspace harness designed specifically to run CLI-based AI agents (like Claude Code) alongside build/test terminal sessions. Each window maps to a single project directory or Git worktree, avoiding the bloat, telemetry, and account requirements of modern commercial terminals.

## 2. Target Architecture & Tech Stack
To support **Windows**, **macOS**, and **Linux**, keep a small footprint, and easily integrate future UI features (file tree, code editor, markdown preview), the recommended stack is **Rust + Webview (Tauri v2)**:

* **Backend Core (Rust):** Process lifecycle, cross-platform PTY management (`portable-pty`), filesystem watching, and Git worktree detection.
* **Frontend UI (Webview / TypeScript):** Terminal rendering via `xterm.js` (with WebGL addon); the tab bar and other UI chrome built from Chameleon's `cw-*` web components; and future sidebar/editor panes (e.g., CodeMirror 6 or Monaco + a markdown parser).
* **Native OS Integration:** Native window management, taskbar/dock grouping, and OS notifications.

## 3. Core Functional Requirements (MVP / Phase 1)

### 3.1 Multi-Instance & Worktree Identity
* **One Window Per Directory/Worktree:** Launching the app with a path (e.g., `chamterm .` or `chamterm /path/to/worktree`) opens an independent window scoped to that directory.
* **No Path Means the Current Directory:** `chamterm` with no path behaves identically to `chamterm .`: the window's root is the working directory of the shell that launched it.
* **Desktop Launch Opens a Directory Picker:** Started from the Start menu, Dock, Finder or a desktop launcher, where no shell chose the working directory, ChamTerm opens a directory picker; cancelling it opens no window.
* **One Process Per Window:** Every window is its own process, so a crash in one window never takes down another window's sessions.
* **Taskbar Entries Follow the User's Taskbar:** Every window shares one app ID, as VS Code's do. A taskbar that lists windows separately (Start11, or Windows with "Combine taskbar buttons: Never") shows each window as its own entry; one that groups them shows a single ChamTerm entry. ChamTerm never forces either.
* **A Directory Has One Window:** `chamterm <path>` for a directory that already has a window focuses that window. `chamterm --new-window <path>` opens a second one.
* **Dynamic Window Title & Taskbar Identity:** The window title must format as `<DirectoryName> — ChamTerm` (or `<RepoName> [<Branch/Worktree>]`) so Windows Taskbar previews, macOS Window/Dock menus, and Linux desktop taskbars/overviews clearly distinguish parallel worktrees just like VS Code. On Linux, the app sets a stable application ID (Wayland `app_id` / X11 `WM_CLASS`) so windows group correctly.
* **Isolated Working Directories:** Every new tab spawned within a window inherits that window's root directory as its default `cwd`.

### 3.2 Terminal & Tab Management
* **Cross-Platform PTY:** Seamless shell spawning using ConPTY (`OpenConsole.exe`) on Windows (PowerShell, CMD, WSL) and Unix PTYs on macOS and Linux (`zsh`, `bash`, `fish`, or the user's login shell).
* **Simple Tab Bar:** Clean, minimal top tab bar per window. On macOS: `Cmd + T` to open, `Cmd + W` to close, `Cmd + 1–9` to switch. On Windows and Linux: `Ctrl + Shift + T`, `Ctrl + Shift + W` and `Alt + 1–9`, so `Ctrl + W` and `Ctrl + T` stay with the shell, as in Windows Terminal and GNOME Terminal.
* **A Window Closes With Its Last Shell:** when a tab's shell exits, the tab closes; when the last shell in a window exits, the window closes.
* **Standard Terminal Input:** Direct `xterm.js` keyboard handling without a separate Warp-style multiline input box, ensuring 100% compatibility with interactive TUIs like Claude Code, `vim`, or `htop`.
* **Process Activity & Completion Alerts:**
  * Visual indicator on background tabs when output is actively streaming or when a command finishes.
  * Optional desktop notification when a long-running command or Claude prompt finishes while the window is unfocused.

### 3.3 Configuration & CLI
* **CLI Entrypoint:** Support launching from any existing shell via CLI (`chamterm [path]`). With no path, the current directory is used; a directory picker appears only for a desktop launch (see 3.1).
* **Flat Config File:** Simple TOML or JSON config (`config.toml`) in the platform config directory — `%APPDATA%\chamterm\` on Windows, `~/.config/chamterm/` on macOS and Linux (honoring `$XDG_CONFIG_HOME`) — for default shell, font family/size, color theme, and keybindings.

## 4. Future Roadmap (Phase 2 & Beyond)
The architecture must keep the UI layout modular so a collapsible sidebar and split content area can be added without refactoring the PTY backend:

* **Phase 2 — File Browser:** A toggleable left sidebar showing the directory tree of the window's root worktree, with Git status badges (modified, untracked).
* **Phase 3 — Lightweight Editor:** Clicking a file opens it in a tab alongside terminal tabs, providing basic syntax highlighting, search, and quick edits without leaving the harness.
* **Phase 4 — Markdown Preview:** Side-by-side or toggled rendered Markdown preview (useful for reviewing `CLAUDE.md`, `README.md`, or AI-generated plans/specs).

## 5. Non-Functional Requirements
* **Performance:** Cold window startup under 300ms; responsive 60fps+ terminal scrolling via GPU acceleration.
* **Zero Bloat:** No cloud sync, no login walls, no telemetry, and full offline functionality. The only network access is an opt-in update check, off by default, which asks GitHub Releases for the latest version and never downloads anything.
* **Distribution:** GitHub Releases, unsigned, to start. Signing, notarization and package managers come later.
* **Contribution:** ChamTerm is open source under MIT. A contributor needs their own Chameleon license to build it. Materia reviews and approves every pull request and makes every release.
* **Cross-Platform Parity:** Consistent keyboard shortcuts (using `Cmd` on macOS and `Ctrl+Shift`/`Alt` on Windows and Linux) and native window decorations on all supported OSes.
* **Platform Support Tiers:**
  * **Tier 1 (Windows, macOS):** Fully supported and release-blocking; meets all performance targets.
  * **Tier 2 (Linux):** Built and tested in CI from day one; best-effort for the first release, promoted to Tier 1 once performance targets are verified.
* **Linux Considerations:**
  * The webview is WebKitGTK (`webkit2gtk-4.1`); its WebGL performance varies by GPU/driver, so the terminal must fall back to the xterm.js canvas renderer when WebGL is unavailable or slow.
  * Both Wayland and X11 sessions must work.
  * Packaging: `.deb`, `.rpm`, and AppImage. Flatpak is deferred, because its sandbox requires routing shell spawning through `flatpak-spawn --host`.

## 6. Change Log

| Date       | Version | Author | Change  |
| :--------- | :------ | :----- | :------ |
| 2026-11-28 | 1.5     | Mark Stega & Claude | **A window closes when its last shell exits** (Mark) |
| 2026-11-27 | 1.4     | Mark Stega & Claude | **Taskbar entries follow the user's taskbar** (Mark): one shared app ID, as VS Code does, so each window is its own entry in Start11 or with "Combine taskbar buttons: Never", and the user can still group them |
| 2026-11-27 | 1.3     | Mark Stega & Claude | **MIT license** (Mark)<br><br>**One process per window** (Mark), each with its own taskbar entry, so a crash in one window leaves the others running<br><br>**An opt-in update check** (Mark), off by default, is the only network access<br><br>**Distribution is GitHub Releases, unsigned** (Mark), to start<br><br>**Contributors need their own Chameleon license; Materia gates pull requests and releases** (Mark) |
| 2026-11-27 | 1.2     | Mark Stega & Claude | **A desktop launch opens a directory picker** (Mark); a shell launch never does<br><br>**A directory has one window** (Mark): a second `chamterm <path>` focuses it; `--new-window` opens another<br><br>**Tab keys on Windows and Linux are `Ctrl+Shift+T`/`W` and `Alt+1–9`** (Mark), leaving `Ctrl+W` and `Ctrl+T` to the shell; macOS keeps `Cmd`<br><br>**The UI chrome uses Chameleon's `cw-*` web components** (Mark) |
| 2026-11-27 | 1.1     | Mark Stega & Claude | **`chamterm` with no path is `chamterm .`** (Mark): the directory picker is removed from 3.3, and 3.1 says the root is the launching shell's working directory<br><br>**Front matter and this change log** added; four open questions recorded: the root for a launch from the desktop, a second launch for a directory that already has a window, whether an update check is allowed, and `Ctrl` versus `Ctrl+Shift` for the tab keys on Windows and Linux<br><br>**Related:** the [build-test-deploy plan](build-test-deploy-plan.md) |
| 2026-11-27 | 1.0     | Mark Stega & Claude | **Created** from `chameleon-terminal.md` as `docs/product/product-requirements.md`<br><br>**The product is ChamTerm** (Mark): `chamterm` for the CLI, binary and config directory, replacing the `myterm` and `<AppName>` placeholders<br><br>**Linux added** (Mark) as a Tier 2 platform, built and tested in CI from day one; WebKitGTK's canvas fallback, Wayland and X11, and `.deb`/`.rpm`/AppImage packaging in 5<br><br>**The config file** lives in the platform config directory |
