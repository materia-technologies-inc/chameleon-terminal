// The scroll benchmark's meter (src/bench.ts), with a clock the test advances frame by frame.
import { test } from "node:test";
import assert from "node:assert/strict";
import { BENCH_OSC, installBenchMeter, type BenchHost, type Clock } from "../src/bench.ts";

class FakeClock implements Clock {
  time = 0;
  private pending: (() => void)[] = [];
  now(): number {
    return this.time;
  }
  requestFrame(callback: () => void): void {
    this.pending.push(callback);
  }
  /// Draws `count` frames, `ms` apart.
  frames(count: number, ms: number): void {
    for (let i = 0; i < count; i++) {
      this.time += ms;
      const due = this.pending;
      this.pending = [];
      for (const callback of due) callback();
    }
  }
}

class FakeTerminal implements BenchHost {
  replies: string[] = [];
  private handler: ((data: string) => boolean) | undefined;
  readonly parser = {
    registerOscHandler: (ident: number, callback: (data: string) => boolean) => {
      assert.equal(ident, BENCH_OSC);
      this.handler = callback;
      return { dispose: () => (this.handler = undefined) };
    },
  };
  input(data: string, wasUserInput?: boolean): void {
    assert.equal(wasUserInput, false);
    this.replies.push(data);
  }
  osc(data: string): boolean {
    return this.handler?.(data) ?? false;
  }
}

function setUp() {
  const term = new FakeTerminal();
  const clock = new FakeClock();
  installBenchMeter(term, () => "webgl", clock);
  return { term, clock };
}

test("the frames between start and end are counted and answered", () => {
  const { term, clock } = setUp();
  assert.equal(term.osc("start"), true);
  clock.frames(120, 1000 / 60);
  assert.equal(term.osc("end"), true);
  assert.deepEqual(term.replies, [
    `\x1b]${BENCH_OSC};renderer=webgl;fps=60.0;frames=120;seconds=2.00;end\x07`,
  ]);
});

test("frames after the end are not counted in the next run", () => {
  const { term, clock } = setUp();
  term.osc("start");
  clock.frames(10, 10);
  term.osc("end");
  term.osc("start");
  clock.frames(30, 20);
  term.osc("end");
  assert.match(term.replies[1], /;frames=30;seconds=0\.60;/);
});

test("an end without a start, and other data, are not the meter's", () => {
  const { term } = setUp();
  assert.equal(term.osc("end"), false);
  assert.equal(term.osc("anything"), false);
  assert.deepEqual(term.replies, []);
});
