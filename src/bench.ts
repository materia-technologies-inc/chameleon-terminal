// The meter for the scroll benchmark (scripts/bench-scroll.ts). Development builds only.
//
// The script writes `OSC 7701 ; start BEL`, a large file, then `OSC 7701 ; end BEL`. Between the two, this counts the
// frames the webview draws, then answers the way a terminal answers a query: as input to the program,
// `OSC 7701 ; renderer=…;fps=…;frames=…;seconds=…;end BEL`.
import type { IDisposable } from "@xterm/xterm";

export const BENCH_OSC = 7701;

/// The part of xterm.js's Terminal the meter uses.
export interface BenchHost {
  readonly parser: {
    registerOscHandler(ident: number, callback: (data: string) => boolean): IDisposable;
  };
  input(data: string, wasUserInput?: boolean): void;
}

export interface Clock {
  now(): number;
  requestFrame(callback: () => void): void;
}

const browserClock: Clock = {
  now: () => performance.now(),
  requestFrame: (callback) => requestAnimationFrame(callback),
};

export function installBenchMeter(
  term: BenchHost,
  renderer: () => string,
  clock: Clock = browserClock,
): IDisposable {
  let run: { started: number; frames: number } | undefined;
  // Each run counts its own frames, so a frame still pending from an earlier run is not counted twice.
  const countFrames = (counting: { frames: number }) => {
    const frame = () => {
      if (run !== counting) return;
      counting.frames += 1;
      clock.requestFrame(frame);
    };
    clock.requestFrame(frame);
  };
  return term.parser.registerOscHandler(BENCH_OSC, (data) => {
    if (data === "start") {
      run = { started: clock.now(), frames: 0 };
      countFrames(run);
    } else if (data === "end" && run) {
      const seconds = (clock.now() - run.started) / 1000;
      const fps = seconds > 0 ? run.frames / seconds : 0;
      const reply = `renderer=${renderer()};fps=${fps.toFixed(1)};frames=${run.frames};seconds=${seconds.toFixed(2)};end`;
      run = undefined;
      term.input(`\x1b]${BENCH_OSC};${reply}\x07`, false);
    } else {
      return false;
    }
    return true;
  });
}
