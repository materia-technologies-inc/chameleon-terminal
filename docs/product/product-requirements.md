# ChamTerm Product Requirements: Lightweight Workspace & AI Terminal Harness

## 1. Overview & Vision
A fast, open-source, cross-platform terminal and lightweight workspace harness designed specifically to run CLI-based AI agents (like Claude Code) alongside build/test terminal sessions. Each window maps to a single project directory or Git worktree, avoiding the bloat, telemetry, and account requirements of modern commercial terminals.

## 2. Target Architecture & Tech Stack
To support **Windows**, **macOS**, and **Linux**, keep a small footprint, and easily integrate future UI features (file tree, code editor, markdown preview), the recommended stack is **Rust + Webview (Tauri v2)**:

* **Backend Core (Rust):** Process lifecycle, cross-platform PTY management (`portable-pty`), filesystem watching, and Git worktree detection.
* **Frontend UI (Webview / TypeScript):** Terminal rendering via `xterm.js` (with WebGL addon), lightweight tab bar, and future sidebar/editor panes (e.g., CodeMirror 6 or Monaco + a markdown parser).
* **Native OS Integration:** Native window management, taskbar/dock grouping, and OS notifications.

## 3. Core Functional Requirements (MVP / Phase 1)

### 3.1 Multi-Instance & Worktree Identity
* **One Window Per Directory/Worktree:** Launching the app with a path (e.g., `app .` or `app /path/to/worktree`) opens an independent window scoped to that directory.
* **Dynamic Window Title & Taskbar Identity:** The window title must format as `<DirectoryName> — ChamTerm` (or `<RepoName> [<Branch/Worktree>]`) so Windows Taskbar previews, macOS Window/Dock menus, and Linux desktop taskbars/overviews clearly distinguish parallel worktrees just like VS Code. On Linux, the app sets a stable application ID (Wayland `app_id` / X11 `WM_CLASS`) so windows group correctly.
* **Isolated Working Directories:** Every new tab spawned within a window inherits that window's root directory as its default `cwd`.

### 3.2 Terminal & Tab Management
* **Cross-Platform PTY:** Seamless shell spawning using ConPTY (`OpenConsole.exe`) on Windows (PowerShell, CMD, WSL) and Unix PTYs on macOS and Linux (`zsh`, `bash`, `fish`, or the user's login shell).
* **Simple Tab Bar:** Clean, minimal top tab bar per window (`Ctrl/Cmd + T` to open, `Ctrl/Cmd + W` to close, `Ctrl/Cmd + 1–9` to switch).
* **Standard Terminal Input:** Direct `xterm.js` keyboard handling without a separate Warp-style multiline input box, ensuring 100% compatibility with interactive TUIs like Claude Code, `vim`, or `htop`.
* **Process Activity & Completion Alerts:**
  * Visual indicator on background tabs when output is actively streaming or when a command finishes.
  * Optional desktop notification when a long-running command or Claude prompt finishes while the window is unfocused.

### 3.3 Configuration & CLI
* **CLI Entrypoint:** Support launching from any existing shell via CLI (`chamterm [path]`) and opening a directory picker if launched with no arguments.
* **Flat Config File:** Simple TOML or JSON config (`config.toml`) in the platform config directory — `%APPDATA%\chamterm\` on Windows, `~/.config/chamterm/` on macOS and Linux (honoring `$XDG_CONFIG_HOME`) — for default shell, font family/size, color theme, and keybindings.

## 4. Future Roadmap (Phase 2 & Beyond)
The architecture must keep the UI layout modular so a collapsible sidebar and split content area can be added without refactoring the PTY backend:

* **Phase 2 — File Browser:** A toggleable left sidebar showing the directory tree of the window's root worktree, with Git status badges (modified, untracked).
* **Phase 3 — Lightweight Editor:** Clicking a file opens it in a tab alongside terminal tabs, providing basic syntax highlighting, search, and quick edits without leaving the harness.
* **Phase 4 — Markdown Preview:** Side-by-side or toggled rendered Markdown preview (useful for reviewing `CLAUDE.md`, `README.md`, or AI-generated plans/specs).

## 5. Non-Functional Requirements
* **Performance:** Cold window startup under 300ms; responsive 60fps+ terminal scrolling via GPU acceleration.
* **Zero Bloat:** No cloud sync, no login walls, no telemetry, and full offline functionality.
* **Cross-Platform Parity:** Consistent keyboard shortcuts (using `Cmd` on macOS and `Ctrl`/`Alt` on Windows and Linux) and native window decorations on all supported OSes.
* **Platform Support Tiers:**
  * **Tier 1 (Windows, macOS):** Fully supported and release-blocking; meets all performance targets.
  * **Tier 2 (Linux):** Built and tested in CI from day one; best-effort for the first release, promoted to Tier 1 once performance targets are verified.
* **Linux Considerations:**
  * The webview is WebKitGTK (`webkit2gtk-4.1`); its WebGL performance varies by GPU/driver, so the terminal must fall back to the xterm.js canvas renderer when WebGL is unavailable or slow.
  * Both Wayland and X11 sessions must work.
  * Packaging: `.deb`, `.rpm`, and AppImage. Flatpak is deferred, because its sandbox requires routing shell spawning through `flatpak-spawn --host`.
