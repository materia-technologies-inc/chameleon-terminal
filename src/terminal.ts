// The window's terminal: xterm.js bound to one PTY session in the Tauri host (src-tauri/src/terminal.rs).
import { Terminal, type ITheme } from "@xterm/xterm";
import { FitAddon } from "@xterm/addon-fit";
import "@xterm/xterm/css/xterm.css";
import { Channel, invoke } from "@tauri-apps/api/core";

// Installed fonts only: ChamTerm fetches nothing. The font becomes a setting in step 1.11.
const FONT_FAMILY =
  '"Cascadia Mono", "SF Mono", Menlo, Consolas, "DejaVu Sans Mono", "Liberation Mono", monospace';

/// The terminal's background and text from the Chameleon theme, so the terminal matches the window.
/// The tokens hold `light-dark()` values, so each is resolved through an element's computed color.
function themeFromTokens(): ITheme {
  const probe = document.createElement("span");
  document.body.append(probe);
  const token = (role: string) => {
    probe.style.color = `var(--ct-sys-color-${role})`;
    return getComputedStyle(probe).color;
  };
  const theme = {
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
  const term = new Terminal({
    fontFamily: FONT_FAMILY,
    fontSize: 14,
    cursorBlink: true,
    theme: themeFromTokens(),
  });
  const fit = new FitAddon();
  term.loadAddon(fit);
  term.open(element);
  fit.fit();

  const report = (error: unknown) => term.write(`\r\n\x1b[31mChamTerm: ${String(error)}\x1b[0m\r\n`);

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
