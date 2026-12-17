// In-process benchmark of the tnoodle-wasm nodejs build (crates/tnoodle-wasm/pkg-node).
// Usage: node bench/bench-wasm.mjs <puzzle-key> <N> [max-warm-seconds]
//        node bench/bench-wasm.mjs --startup        (load + instantiate the module, no scramble)
// Prints one JSON line (same fields as crates/tnoodle/examples/bench.rs). Each scramble(key)
// call is the public JS API: fresh puzzle instance + fresh entropy; tables are module-global.
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";

const here = dirname(fileURLToPath(import.meta.url));
const pkgDir = process.env.TNOODLE_PKG || join(here, "..", "crates", "tnoodle-wasm", "pkg-node");
const require = createRequire(import.meta.url);
const t = require(join(pkgDir, "tnoodle_wasm.js"));

function peakRssMb() {
  try {
    const line = readFileSync("/proc/self/status", "utf8").split("\n").find((l) => l.startsWith("VmHWM:"));
    return Math.round((parseInt(line.split(/\s+/)[1], 10) / 1024) * 10) / 10;
  } catch {
    return -1;
  }
}
const r3 = (x) => Math.round(x * 1000) / 1000;

const [key, nArg, maxArg] = process.argv.slice(2);
if (key === "--startup") {
  console.log(JSON.stringify({ engine: "rust-wasm", startup: true, peak_rss_mb: peakRssMb() }));
  process.exit(0);
}
const n = parseInt(nArg ?? "50", 10);
const maxMs = parseFloat(maxArg ?? "120") * 1000;

let t0 = performance.now();
const first = t.scramble(key);
const cold = performance.now() - t0;
if (!first) throw new Error("empty scramble");

const times = [];
const ws = performance.now();
for (let i = 0; i < n; i++) {
  const s0 = performance.now();
  t.scramble(key);
  times.push(performance.now() - s0);
  if (performance.now() - ws > maxMs) break;
}
const done = times.length;
const mean = times.reduce((a, b) => a + b, 0) / Math.max(done, 1);
times.sort((a, b) => a - b);
const median = done === 0 ? 0 : done % 2 ? times[(done - 1) / 2] : (times[done / 2 - 1] + times[done / 2]) / 2;
console.log(JSON.stringify({
  engine: "rust-wasm", key, n_requested: n, n: done, cold_ms: r3(cold), warm_median_ms: r3(median),
  warm_mean_ms: r3(mean), warm_min_ms: r3(times[0] ?? 0), warm_max_ms: r3(times[done - 1] ?? 0),
  peak_rss_mb: peakRssMb(),
}));
