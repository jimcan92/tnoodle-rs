# tnoodle-wasm

wasm-bindgen bindings for tnoodle-rs (AGPL-3.0-or-later; based on TNoodle, see the repo NOTICE).

On start the module installs `tnoodle::host` hooks: entropy from `crypto.getRandomValues`, a millisecond
clock from `performance.now()` when available, otherwise `Date.now()`. Every call uses a fresh
puzzle instance, so a seeded call equals the first scramble of `tnoodle-cli --seed ...`.

## JS API

| Function | Returns |
|----------|---------|
| `puzzles()` | `[{key, name}]`, the 17 registry puzzles |
| `scramble(key)` | one unseeded scramble |
| `scrambles(key, count)` | `count` unseeded scrambles (one entropy-seeded RNG) |
| `seededScramble(key, seed, deterministic)` | `generateSeededScramble(seed)` |
| `seededScrambles(key, seed, count, deterministic)` | `generateSeededScrambles(seed, count)` |
| `multiBld(cubes, attempts)` | `attempts` strings, each `cubes` 333ni scrambles joined by `"\n"` |
| `seededMultiBld(seed, cubes, attempts, deterministic)` | seeded multi-blind |
| `drawScramble(key, scramble)` | SVG text of `scramble` on the solved puzzle (TNoodle `drawScramble(scramble, null)`, default colours) |
| `installHooks()` | runs automatically on start; re-installs the hooks |

`deterministic: true` uses the virtual min2phase clock and the fixed Pyraminx/Skewb solver RNG, which makes
seeded output bit-exact with `fixtures/` (PROGRESS.md A8). Errors are thrown as JS `Error`s.
Calls are synchronous; the first call for 4x4/FTO builds tables (~0.7-1.5 s), so in a page consider a Web Worker.

## Build and test (repo root)

    scripts/sb wasm-pack build crates/tnoodle-wasm --target web --release                         # -> pkg/
    scripts/sb wasm-pack build crates/tnoodle-wasm --target nodejs --release --out-dir pkg-node  # -> pkg-node/
    node crates/tnoodle-wasm/tests/smoke.mjs

The smoke test checks `seededScramble(key, "tnoodle-rs-0", true)` against `fixtures/scrambles/<key>.json`
for all 17 keys, unseeded `scramble(key)`, `drawScramble` against every `svg` entry of both fixture sets
(`fixtures/scrambles/` and `fixtures/upstream/scrambles/`), `seededMultiBld` against `fixtures/mbld.json`
case 1, and errors.

Trig in the drawings uses `tnoodle::java::math` (correctly rounded `sin`/`cos`/`acos` in pure Rust), so wasm
SVGs are byte-identical to native builds and to the fixtures; the smoke test compares them exactly.

## Demo

`www/index.html` + `www/main.js` load `../pkg/tnoodle_wasm.js` (web build). Each scramble is shown
with its drawing underneath (multi-blind: one 333ni drawing per cube). Serve the `crates/tnoodle-wasm/`
directory with any static file server (ES modules do not load from `file://`) and open `/www/`.

## Input limits

String parameters are checked at runtime and retain TypeScript `string` types.
Counts remain TypeScript `number`: finite integers only, 1–1,000 for batches,
1–180 cubes and 1–100 attempts for multi-blind. `drawScramble` accepts up to
10,000 UTF-8 bytes. Invalid inputs throw ordinary JS Errors; display their
messages as text because they may include untrusted input. Lone surrogates in
seeds become U+FFFD. Run heavy calls in workers on browsers and servers.

Run `node crates/tnoodle-wasm/tests/security.cjs` after building the npm package
to check argument validation and frozen-clock termination.
