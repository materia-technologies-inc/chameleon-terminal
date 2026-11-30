# Manual checks

The checks a person runs on each operating system, because no test reaches them. A step of the
[build, test and deploy plan](../product/build-test-deploy-plan.md) names the checks it needs; later steps repeat
them. Record a result in the step's **Done when**, with who checked, the date, and the build (a CI run or a local
`pnpm tauri dev`).

## The terminal (step 1.3)

Start ChamTerm from a shell in a directory you recognize (`pnpm tauri dev`, or the installed build). On a
Windows Server or an older Windows 10 machine, where one is available, the prompt appearing at all is the first
check: there the pseudo-console waits until xterm.js answers its cursor-position query.

| # | Do | Expect |
| :- | :- | :----- |
| 1 | Look at the window | The default shell's prompt, in the launch directory: `pwsh` (else Windows PowerShell) on Windows, the login shell on macOS and Linux. The background and text follow the OS's light or dark setting |
| 2 | Type `echo héllo €` and Enter | `héllo €` printed back, accented and euro characters intact |
| 3 | `vim`, then resize the window (not on Windows, Mark) | vim fills the window and redraws to the new size; `:q` returns to the prompt |
| 4 | `htop`, then resize (not on Windows, Mark) | It fills the window, redraws at the new size, and `q` quits |
| 5 | `claude`, then resize | Claude Code starts, its input box follows the width, and `/exit` returns to the prompt |
| 6 | `Ctrl+R` in the shell | The shell's reverse search, not a reload of the window |
| 7 | `Ctrl+F`, `Ctrl+P` | Whatever the shell does with them; no find bar or print dialog from the webview |
| 8 | Paste a few lines of text | They arrive as typed, in order. The shell runs each line: text with an unclosed quote leaves PowerShell waiting at `>>` for the rest, as it would typed |
| 9 | `exit` | The shell ends and the window closes. Under `pnpm tauri dev`, pnpm then reports exit code -1 even though ChamTerm itself exits with 0 |
| 10 | Look at colored output (PowerShell's commands are yellow, its strings cyan) in light and dark mode | Every color is easy to read on the background |
| 11 | In Claude Code, click a link, then Ctrl+click it (Cmd+click on macOS) | The click does nothing to the window; the Ctrl+click opens the link in the default browser, and the terminal keeps working |

## Rendering (step 1.4)

Start ChamTerm with `pnpm tauri dev`: the meter that measures the frame rate is in development builds only. Keep the
window visible and its size fixed while the benchmark runs; a hidden window draws no frames.

| # | Do | Expect |
| :- | :- | :----- |
| 12 | Open the webview's console (right-click, Inspect) | `ChamTerm renders with webgl`. On a machine without WebGL, `ChamTerm renders with dom` and the reason |
| 13 | `bun scripts/bench-scroll.ts` | 300,000 lines scroll past, then one line: the OS, the megabytes printed, the renderer and the frame rate. Record the line; 60 fps or better passes (a display's refresh rate caps it) |

## Change Log

| Date       | Version | Author | Change  |
| :--------- | :------ | :----- | :------ |
| 2026-11-29 | 1.3     | Mark Stega & Claude | **Rendering checks** for step 1.4: the renderer in use, and the scroll benchmark |
| 2026-11-29 | 1.2     | Mark Stega & Claude | **vim and `htop` are not checked on Windows** (Mark): not part of the workflow there. A check for links added |
| 2026-11-29 | 1.1     | Mark Stega & Claude | **The first run on Windows** (Mark): paste and `exit` described as they behave; a check for readable colors added |
| 2026-11-28 | 1.0     | Mark Stega & Claude | **Created** with the terminal checks of step 1.3 |
