# 0001 — Use Tauri v2

- **Status:** Accepted
- **Date:** 2026-11-28
- **Deciders:** Mark Stega

## Context

ChamTerm must run on Windows, macOS and Linux, start a window in under 300 ms, render a terminal at 60 fps, and later
grow a file browser, an editor and a Markdown preview beside its terminals
([requirements](../product/product-requirements.md), sections 2, 4 and 5).

## Decision

ChamTerm is a Tauri v2 application:

- **Backend in Rust:** PTY sessions (`portable-pty`), repository and worktree detection, and configuration, in
  crates under `crates/` that do not depend on Tauri.
- **Frontend in TypeScript** in the system webview (WebView2, WKWebView, WebKitGTK): `xterm.js` for the terminal and
  Chameleon's `cw-*` web components for the rest of the interface.
- **One process per window**, so a crash stays in its window.

## Consequences

- The system webview keeps the download and memory small compared with Electron's bundled Chromium, but the three
  webviews differ; WebKitGTK's WebGL is the weakest, so the terminal needs a canvas fallback.
- Web technology makes the later editor and Markdown preview straightforward: CodeMirror or Monaco, and a Markdown
  renderer.
- Keeping the crates free of Tauri means the backend can be tested on its own, and the later phases do not change it.

## Alternatives considered

- **Electron:** the same frontend, but a bundled Chromium per app, against the footprint and startup goals.
- **A native GPU terminal (as Alacritty or WezTerm are built):** the fastest rendering, but every later pane
  (file browser, editor, preview) would have to be built from scratch.
