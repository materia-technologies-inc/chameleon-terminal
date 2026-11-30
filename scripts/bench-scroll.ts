// The scroll benchmark (step 1.4 of docs/product/build-test-deploy-plan.md).
//
//   bun scripts/bench-scroll.ts [file]
//
// Run it inside a development build of ChamTerm (`pnpm tauri dev`), with the window visible: a hidden window draws no
// frames. It prints `file`, or 300,000 generated lines of plain and colored text, as fast as the terminal takes them,
// and then prints the frame rate the terminal drew at, measured by src/bench.ts.
import { readFileSync } from "node:fs";
import { platform, release } from "node:os";

const OSC = 7701;
const REPLY = /\x1b\]7701;(renderer=[a-z]+;fps=[\d.]+;frames=\d+;seconds=[\d.]+);end\x07/;
const REPLY_TIMEOUT_MS = 120_000;

function generated(lines: number): Buffer {
  const words = "lorem ipsum dolor sit amet consectetur adipiscing elit sed do eiusmod tempor".split(" ");
  const out: string[] = [];
  for (let i = 0; i < lines; i++) {
    let line = `${String(i).padStart(6, "0")} `;
    for (let w = 0; w < 10; w++) line += `${words[(i * 7 + w * 3) % words.length]} `;
    // Every third line is colored, as compiler and test output is.
    out.push(i % 3 === 0 ? `\x1b[3${1 + (i % 6)}m${line}\x1b[0m` : line);
  }
  return Buffer.from(out.join("\r\n") + "\r\n");
}

function write(data: string | Buffer): Promise<void> {
  return new Promise((resolve, reject) =>
    process.stdout.write(data, (error) => (error ? reject(error) : resolve())),
  );
}

/// Reads the meter's answer from the terminal, which arrives as input.
function reply(): Promise<string> {
  return new Promise((resolve, reject) => {
    let heard = "";
    const timer = setTimeout(
      () => reject(new Error("no answer from the terminal: is this a development build of ChamTerm?")),
      REPLY_TIMEOUT_MS,
    );
    process.stdin.on("data", (chunk: Buffer) => {
      heard += chunk.toString("latin1");
      // Raw input turns off Ctrl+C's signal, so it is heard here.
      if (heard.includes("\x03")) {
        clearTimeout(timer);
        reject(new Error("interrupted"));
        return;
      }
      const match = REPLY.exec(heard);
      if (match) {
        clearTimeout(timer);
        resolve(match[1]);
      }
    });
  });
}

async function main(): Promise<number> {
  if (!process.stdin.isTTY || !process.stdout.isTTY) {
    console.error("bench-scroll must run in a terminal: it reads the terminal's answer from its input");
    return 2;
  }
  const path = process.argv[2];
  const content = path ? readFileSync(path) : generated(300_000);

  process.stdin.setRawMode(true);
  process.stdin.resume();
  const answer = reply();
  try {
    await write(`\x1b]${OSC};start\x07`);
    await write(content);
    await write(`\x1b]${OSC};end\x07`);
    const result = await answer;
    const megabytes = (content.length / 1e6).toFixed(1);
    await write(`\r\nbench-scroll: ${platform()} ${release()} ${megabytes} MB ${result.replaceAll(";", " ")}\r\n`);
    return 0;
  } catch (error) {
    console.error(`\nbench-scroll: ${error instanceof Error ? error.message : String(error)}`);
    return 1;
  } finally {
    process.stdin.setRawMode(false);
    process.stdin.pause();
  }
}

process.exit(await main());
