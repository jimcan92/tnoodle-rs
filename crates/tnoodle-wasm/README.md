# tnoodle-wasm

wasm-bindgen bindings for tnoodle-rs (AGPL-3.0-or-later; based on TNoodle, see the repo NOTICE).

On start the module installs `tnoodle::host` hooks: entropy from `crypto.getRandomValues`, a millisecond
clock from `Date.now()` (min2phase's time limits, like Java's `currentTimeMillis`). Every call uses a fresh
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
| `installHooks()` | runs automatically on start; re-installs the hooks |

`deterministic: true` uses the virtual min2phase clock and the fixed Pyraminx/Skewb solver RNG, which makes
seeded output bit-exact with `fixtures/` (PROGRESS.md A8). Errors are thrown as JS `Error`s.
Calls are synchronous; the first call for 4x4/FTO builds tables (~0.7-1.5 s), so in a page consider a Web Worker.

## Build and test (repo root)

    scripts/sb wasm-pack build crates/tnoodle-wasm --target web --release                         # -> pkg/
    scripts/sb wasm-pack build crates/tnoodle-wasm --target nodejs --release --out-dir pkg-node  # -> pkg-node/
    node crates/tnoodle-wasm/tests/smoke.mjs

The smoke test checks `seededScramble(key, "tnoodle-rs-0", true)` against `fixtures/scrambles/<key>.json`
for all 17 keys, unseeded `scramble(key)`, `seededMultiBld` against `fixtures/mbld.json` case 1, and errors.

## Demo

`www/index.html` + `www/main.js` load `../pkg/tnoodle_wasm.js` (web build). Serve the `crates/tnoodle-wasm/`
directory with any static file server (ES modules do not load from `file://`) and open `/www/`.
