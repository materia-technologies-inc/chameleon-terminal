// The window's terminal: xterm.js bound to one PTY session in the Tauri host (src-tauri/src/terminal.rs).
import { Terminal, type ITheme } from "@xterm/xterm";
import { FitAddon } from "@xterm/addon-fit";
import { WebglAddon } from "@xterm/addon-webgl";
import "@xterm/xterm/css/xterm.css";
import { Channel, invoke } from "@tauri-apps/api/core";
import { useGpuRenderer, type Renderer } from "./renderer.ts";
import { installBenchMeter } from "./bench.ts";

// Installed fonts only: ChamTerm fetches nothing. The font becomes a setting in step 1.11.
const FONT_FAMILY =
  '"Cascadia Mono", "SF Mono", Menlo, Consolas, "DejaVu Sans Mono", "Liberation Mono", monospace';

/// The 16 ANSI colors for each scheme. xterm.js's own are made for a dark background, where its yellow is 1.3:1
/// against a light one. Every color a program writes text in is at least 4.5:1 (WCAG AA) against the theme's surface,
/// `#fff7ff` light and `#120b1a` dark; only black, white and bright white, used as backgrounds, are exempt. They
/// become settings in step 1.11.
const LIGHT_ANSI: ITheme = {
  black: "#1f1f1f", red: "#b3261e", green: "#116b00", yellow: "#7a5a00",
  blue: "#1a5fb4", magenta: "#8e2c99", cyan: "#00707a", white: "#d6d6d6",
  brightBlack: "#5e5e5e", brightRed: "#c01c28", brightGreen: "#1a7a00", brightYellow: "#8a6500",
  brightBlue: "#2457c5", brightMagenta: "#a13aae", brightCyan: "#007a85", brightWhite: "#f0f0f0",
};
const DARK_ANSI: ITheme = {
  black: "#3a3a3a", red: "#f2777a", green: "#8fd06a", yellow: "#e5c76b",
  blue: "#6cb6ff", magenta: "#d68cf0", cyan: "#5fd7d7", white: "#d0d0d0",
  brightBlack: "#8a8a8a", brightRed: "#ff9a9c", brightGreen: "#a8e890", brightYellow: "#ffe08a",
  brightBlue: "#9ccfff", brightMagenta: "#e8b0ff", brightCyan: "#8ff0f0", brightWhite: "#ffffff",
};

/// The terminal's background and text from the Chameleon theme, so the terminal matches the window.
/// The tokens hold `light-dark()` values, so each is resolved through an element's computed color.
function themeFromTokens(): ITheme {
  const probe = document.createElement("span");
  document.body.append(probe);
  const token = (role: string) => {
    probe.style.color = `var(--ct-sys-color-${role})`;
    return getComputedStyle(probe).color;
  };
  const dark = matchMedia("(prefers-color-scheme: dark)").matches;
  const theme = {
    ...(dark ? DARK_ANSI : LIGHT_ANSI),
    background: token("surface"),
    foreground: token("on-surface"),
    cursor: token("on-surface"),
    cursorAccent: token("surface"),
  };
  probe.remove();
  return theme;
}

/// Sends input in the order typed: one request at a time, with whatever was typed meanwhile joined into the next.
class Input {
  private pending: Uint8Array[] = [];
  private sending = false;

  constructor(private readonly report: (error: unknown) => void) {}

  send(bytes: Uint8Array): void {
    this.pending.push(bytes);
    if (!this.sending) void this.flush();
  }

  private async flush(): Promise<void> {
    this.sending = true;
    while (this.pending.length > 0) {
      const chunks = this.pending;
      this.pending = [];
      const bytes = new Uint8Array(chunks.reduce((n, c) => n + c.length, 0));
      let at = 0;
      for (const chunk of chunks) {
        bytes.set(chunk, at);
        at += chunk.length;
      }
      try {
        await invoke("terminal_write", bytes);
      } catch (error) {
        this.report(error);
      }
    }
    this.sending = false;
  }
}

export async function startTerminal(element: HTMLElement): Promise<void> {
  // Set below, once the terminal can show an error.
  let report: (error: unknown) => void = () => {};
  const term = new Terminal({
    // A link opens in the browser on Ctrl+click (Cmd+click on macOS), as in Windows Terminal and VS Code; a plain
    // click stays with the program. xterm.js's own handler would ask with confirm() and open the link in this
    // webview, replacing the terminal.
    linkHandler: {
      activate: (event, uri) => {
        if (event.ctrlKey || event.metaKey) invoke("open_link", { url: uri }).catch((e) => report(e));
      },
    },
    fontFamily: FONT_FAMILY,
    fontSize: 14,
    cursorBlink: true,
    theme: themeFromTokens(),
  });
  const fit = new FitAddon();
  term.loadAddon(fit);
  term.open(element);
  let renderer: Renderer = "dom";
  useGpuRenderer(term, () => new WebglAddon(), (now, reason) => {
    renderer = now;
    console.info(`ChamTerm renders with ${now}${reason ? `: ${reason}` : ""}`);
  });
  if (import.meta.env.DEV) installBenchMeter(term, () => renderer);
  fit.fit();

  // An error repeated by every keystroke is shown once.
  let lastReported = "";
  report = (error: unknown) => {
    const text = String(error);
    if (text === lastReported) return;
    lastReported = text;
    term.write(`\r\n\x1b[31mChamTerm: ${text}\x1b[0m\r\n`);
  };

  matchMedia("(prefers-color-scheme: dark)").addEventListener("change", () => {
    term.options.theme = themeFromTokens();
  });

  const output = new Channel<ArrayBuffer>();
  output.onmessage = (message) => term.write(new Uint8Array(message));

  const input = new Input(report);
  const encoder = new TextEncoder();
  term.onData((data) => input.send(encoder.encode(data)));
  // Some mouse reports are bytes above 0x7f that are not UTF-8; each character is one byte.
  term.onBinary((data) => input.send(Uint8Array.from(data, (c) => c.charCodeAt(0))));

  try {
    await invoke("terminal_start", { rows: term.rows, cols: term.cols, output });
  } catch (error) {
    report(error);
    return;
  }

  term.onResize(({ rows, cols }) => {
    invoke("terminal_resize", { rows, cols }).catch(report);
  });
  new ResizeObserver(() => fit.fit()).observe(element);
  term.focus();
}
