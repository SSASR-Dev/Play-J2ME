// Plays a script with the original game in WebAssembly: node tests/wasm.mjs original.bin script log; see check.sh
import { readFileSync, writeFileSync } from 'node:fs';
import { Core } from '../web/core.js';

const [files, script, log] = process.argv.slice(2);
const none = () => {};
const wasm = readFileSync(new URL('../target/wasm32-unknown-unknown/release/ssasr_j2me.wasm', import.meta.url));
const core = await Core.load(wasm, { create: none, start: none, stop: none, close: none, vibrate: none });
const { x } = core;
core.send(readFileSync(files));
x.use_files();
x.original_start(1000000);
let n = 0, dt = 83, busy = 0, max = 0;
const lines = [];
const run = (count) => {
  while (count-- > 0 && x.original_value(1) >= 0) {
    const t = performance.now();
    x.original_frame(dt);
    const e = performance.now() - t;
    busy += e;
    max = Math.max(max, e);
    lines.push(`${++n} ${x.original_value(0)} ${x.original_value(1)} ${(x.original_value(2) >>> 0).toString(16)}`);
  }
};
for (const l of readFileSync(script, 'utf8').split('\n')) {
  const s = l.split('#')[0].trim().split(/\s+/), a = +s[1], b = +s[2];
  if (s[0] === 'dt') dt = a;
  else if (s[0] === 'frames') run(a);
  else if (s[0] === 'down') x.original_key(a, 1);
  else if (s[0] === 'up') x.original_key(a, 0);
  else if (s[0] === 'key') { x.original_key(a, 1); run(1); x.original_key(a, 0); run(1); }
  else if (s[0] === 'hold') { x.original_key(a, 1); run(b); x.original_key(a, 0); }
  else if (s[0] === 'tap') { x.original_pointer(a, b, 0); run(1); x.original_pointer(a, b, 1); run(1); }
  else if (s[0] === 'press') x.original_pointer(a, b, 0);
  else if (s[0] === 'drag') x.original_pointer(a, b, 2);
  else if (s[0] === 'release') x.original_pointer(a, b, 1);
}
writeFileSync(log, lines.join('\n') + '\n');
console.log(`${n} frames, state ${x.original_value(0)}, avg ${(busy / n).toFixed(2)} ms, max ${max.toFixed(1)} ms, memory ${(x.memory.buffer.byteLength / 1048576).toFixed(0)} MB`);
