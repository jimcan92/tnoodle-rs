// Node smoke test for the `--target nodejs` build (pkg-node/).
// Run from the repo root:  node crates/tnoodle-wasm/tests/smoke.mjs
import { createRequire } from "node:module";
import { readFileSync, statSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "..", "..", "..");
const pkgDir = process.env.TNOODLE_PKG || join(here, "..", "pkg-node");
const require = createRequire(import.meta.url);
const t = require(join(pkgDir, "tnoodle_wasm.js"));

let pass = 0;
let fail = 0;
function check(name, ok, detail = "") {
  if (ok) pass++;
  else fail++;
  console.log(`${ok ? "ok  " : "FAIL"} ${name}${detail ? "  " + detail : ""}`);
}
function timed(f) {
  const t0 = performance.now();
  const v = f();
  return [v, performance.now() - t0];
}

const list = t.puzzles();
check("puzzles() lists 17", list.length === 17, list.map((p) => p.key).join(" "));

const timings = [];
for (const { key, name } of list) {
  const fixture = JSON.parse(readFileSync(join(root, "fixtures", "scrambles", `${key}.json`), "utf8"));
  const [got, ms] = timed(() => t.seededScramble(key, "tnoodle-rs-0", true));
  timings.push([key, ms]);
  const exp = fixture.seeded[0].scramble;
  check(`seeded ${key} (${name})`, got === exp, got === exp ? `${ms.toFixed(0)} ms` : `got ${JSON.stringify(got)} want ${JSON.stringify(exp)}`);
  const [u, ums] = timed(() => t.scramble(key));
  check(`unseeded ${key}`, typeof u === "string" && u.length > 0, `${ums.toFixed(0)} ms`);
}

// drawScramble: every fixture SVG (both fixture sets) byte for byte.
// Known wasm-only deviation (native builds match exactly): Rust's sin on
// wasm32-unknown-unknown (libm, a musl/fdlibm port) returns
// sin(4.1887902047863905) = sin(toRadians(240)) = -0.8660254037844385, 1 ulp from
// the correctly rounded -0.8660254037844384 that Java (HotSpot) and glibc return.
// Clock draws dial ticks at 240 degrees, so its SVGs may differ in exactly these
// tokens; any other difference still fails.
const KNOWN_WASM_TRIG = new Map([
  ["-0.8660254037844384", "-0.8660254037844385"],
  ["0.8660254037844384", "0.8660254037844385"],
]);
function onlyKnownTrigDiffs(got, exp) {
  const g = got.split(/([-\d.E]+)/);
  const x = exp.split(/([-\d.E]+)/);
  return g.length === x.length && g.every((v, i) => v === x[i] || KNOWN_WASM_TRIG.get(x[i]) === v);
}
let knownDeviations = 0;
for (const { key } of list) {
  let ok = 0;
  let known = 0;
  let total = 0;
  let firstBad = "";
  for (const set of ["scrambles", join("upstream", "scrambles")]) {
    const fixture = JSON.parse(readFileSync(join(root, "fixtures", set, `${key}.json`), "utf8"));
    for (const e of fixture.svg) {
      total++;
      const got = t.drawScramble(key, e.scramble);
      if (got === e.svg) ok++;
      else if (onlyKnownTrigDiffs(got, e.svg)) known++;
      else if (!firstBad) firstBad = JSON.stringify(e.scramble);
    }
  }
  knownDeviations += known;
  const detail = `${ok}/${total} exact${known ? `, ${known} differ only by the known 1-ulp sin(240 deg)` : ""}`;
  check(`drawScramble ${key}`, total > 0 && ok + known === total, `${detail}${firstBad ? " first mismatch " + firstBad : ""}`);
}
let drawThrew = "";
try {
  t.drawScramble("333", "R Q");
} catch (e) {
  drawThrew = e instanceof Error ? e.message : String(e);
}
check("drawScramble invalid scramble throws Error", drawThrew.includes("Invalid scramble"), drawThrew);

const mbld = JSON.parse(readFileSync(join(root, "fixtures", "mbld.json"), "utf8")).cases[1];
const gotM = t.seededMultiBld(mbld.seed, mbld.cubes, mbld.attempts, true);
check("seededMultiBld case 1", JSON.stringify(gotM) === JSON.stringify(mbld.scrambles));
const um = t.multiBld(2, 1);
check("multiBld(2, 1)", um.length === 1 && um[0].split("\n").length === 2);

let threw = "";
try {
  t.scramble("nope");
} catch (e) {
  threw = e instanceof Error ? e.message : String(e);
}
check("unknown key throws Error", threw.includes("Unknown puzzle"), threw);

const wasm = join(pkgDir, "tnoodle_wasm_bg.wasm");
console.log(`\nwasm size: ${statSync(wasm).size} bytes`);
console.log("first-call latency (seeded, deterministic, incl. table build):");
for (const [k, ms] of timings) console.log(`  ${k.padEnd(8)} ${ms.toFixed(1)} ms`);
if (knownDeviations) {
  console.log(`\nKNOWN DEVIATION: ${knownDeviations} SVG(s) differ only by sin(toRadians(240)) = -0.8660254037844385 (wasm libm) vs -0.8660254037844384 (Java/glibc)`);
}
console.log(`\n${pass}/${pass + fail} passed`);
process.exit(fail ? 1 : 0);
