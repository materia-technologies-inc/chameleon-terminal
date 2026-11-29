// The terminal's renderer: WebGL when the webview can, otherwise xterm.js's own DOM renderer.
// xterm.js 6 has no canvas renderer, so the DOM renderer is the fallback.
import type { IDisposable, IEvent, ITerminalAddon } from "@xterm/xterm";

export type Renderer = "webgl" | "dom";

/// The part of xterm.js's WebglAddon this module uses, so a test can stand in for it.
export interface GpuAddon extends ITerminalAddon {
  readonly onContextLoss: IEvent<void>;
}

/// The part of xterm.js's Terminal this module uses.
export interface AddonHost {
  loadAddon(addon: ITerminalAddon): void;
}

/// Renders `term` with WebGL, falling back to the DOM renderer when WebGL cannot start or its context is lost.
/// `log` hears the renderer in use each time it changes, with the reason for a fallback.
export function useGpuRenderer(
  term: AddonHost,
  createAddon: () => GpuAddon,
  log: (renderer: Renderer, reason?: string) => void,
): void {
  let addon: GpuAddon;
  try {
    addon = createAddon();
    term.loadAddon(addon);
  } catch (error) {
    log("dom", `WebGL did not start: ${String(error)}`);
    return;
  }
  // Disposing the addon returns the terminal to its DOM renderer.
  const lossListener: IDisposable = addon.onContextLoss(() => {
    lossListener.dispose();
    addon.dispose();
    log("dom", "the WebGL context was lost");
  });
  log("webgl");
}
