// The renderer's fallback (src/renderer.ts), with stand-ins for xterm.js's Terminal and WebglAddon.
import { test } from "node:test";
import assert from "node:assert/strict";
import type { ITerminalAddon } from "@xterm/xterm";
import { useGpuRenderer, type GpuAddon, type Renderer } from "../src/renderer.ts";

class FakeAddon implements GpuAddon {
  disposed = false;
  private listeners: (() => void)[] = [];

  activate(): void {}
  dispose(): void {
    this.disposed = true;
  }
  readonly onContextLoss = (listener: () => void) => {
    this.listeners.push(listener);
    return {
      dispose: () => {
        this.listeners = this.listeners.filter((l) => l !== listener);
      },
    };
  };
  loseContext(): void {
    for (const listener of [...this.listeners]) listener();
  }
}

class FakeTerminal {
  loaded: ITerminalAddon[] = [];
  loadAddon(addon: ITerminalAddon): void {
    this.loaded.push(addon);
  }
}

function start(createAddon: () => GpuAddon) {
  const term = new FakeTerminal();
  const log: Renderer[] = [];
  useGpuRenderer(term, createAddon, (renderer) => log.push(renderer));
  return { term, log };
}

test("WebGL renders when it starts", () => {
  const addon = new FakeAddon();
  const { term, log } = start(() => addon);
  assert.deepEqual(term.loaded, [addon]);
  assert.deepEqual(log, ["webgl"]);
  assert.equal(addon.disposed, false);
});

test("a lost context falls back to the DOM renderer, once", () => {
  const addon = new FakeAddon();
  const { log } = start(() => addon);
  addon.loseContext();
  assert.equal(addon.disposed, true);
  assert.deepEqual(log, ["webgl", "dom"]);
  addon.loseContext();
  assert.deepEqual(log, ["webgl", "dom"]);
});

test("WebGL that cannot start leaves the DOM renderer", () => {
  const { term, log } = start(() => {
    throw new Error("no WebGL2 context");
  });
  assert.deepEqual(term.loaded, []);
  assert.deepEqual(log, ["dom"]);
});

test("WebGL that fails while loading leaves the DOM renderer", () => {
  const addon = new FakeAddon();
  const term = {
    loadAddon(): void {
      throw new Error("shader did not compile");
    },
  };
  const log: Renderer[] = [];
  useGpuRenderer(term, () => addon, (renderer) => log.push(renderer));
  assert.deepEqual(log, ["dom"]);
});
