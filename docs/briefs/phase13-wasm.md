Worker: claude-backend-tnoodle-<n> / codex-backend-tnoodle; role: implementer
Project: tnoodle-rs. Phase 13: wasm-pack build for browsers.

Read AGENTS.md, PLAN.md, PROGRESS.md (A10, A11 and the wasm32 TODOs from phases 3/6/7) first. Phases 1–12 are committed.

Toolchain (installed by the manager, user-local): target `wasm32-unknown-unknown`, `~/.cargo/bin/wasm-pack` 0.15.2,
node v24 on PATH. `scripts/sb` puts ~/.cargo/bin on PATH. wasm-pack may download wasm-bindgen-cli/wasm-opt on
first run (network is available) — that is allowed; nothing else may be installed.

## Goal and acceptance criteria
1. Make `crates/tnoodle` build for `wasm32-unknown-unknown` with no target-specific behaviour hidden from the user:
   - Resolve every `TODO(phase 13)`: normal (non-deterministic) mode on wasm must not silently fall back to the
     deterministic seed/virtual clock. Add small pluggable hooks in the lib (std-only, no new lib deps), e.g.
     `set_entropy_source(fn(&mut [u8]))` and `set_millis_clock(fn() -> f64)` / a `Clock` impl, used when the target
     has no `std` time/entropy. Native behaviour must stay exactly as now.
   - `scripts/sb cargo build -p tnoodle --target wasm32-unknown-unknown` clean.
2. New crate `crates/tnoodle-wasm` (cdylib + rlib), deps `wasm-bindgen` and `js-sys` only (allowed: justify any
   other, e.g. `getrandom` with the `wasm_js` feature is acceptable if you prefer it over js-sys crypto).
   It installs the hooks (crypto.getRandomValues for entropy, `Date.now()`/`performance.now()` for the clock) and
   exports a small JS API:
   - `puzzles()` -> array of `{key, name}`;
   - `scramble(key)`, `scrambles(key, count)`;
   - `seededScramble(key, seed, deterministic)`, `seededScrambles(key, seed, count, deterministic)`;
   - `multiBld(cubes, attempts)` and `seededMultiBld(seed, cubes, attempts, deterministic)`.
   Errors become JS exceptions with readable messages.
3. Build: `scripts/sb wasm-pack build crates/tnoodle-wasm --target web --release` (and `--target nodejs` into a
   separate out-dir for the smoke test). Record the .wasm size (raw and gzip) and the first-call latency in node
   for 222, 333, 444, sq1 and fto (table build time).
4. Smoke test `crates/tnoodle-wasm/tests/smoke.mjs` (run with node against the nodejs build): for each key,
   `seededScramble(key, "tnoodle-rs-0", true)` equals `fixtures/scrambles/<key>.json` seeded[0], plus
   `seededMultiBld` case 1 equals fixtures/mbld.json; unseeded `scramble(key)` returns a non-empty string.
   A tiny script `scripts`-free: document the command in crates/tnoodle-wasm/README.md.
5. Demo page `crates/tnoodle-wasm/www/index.html` (+ small JS, no framework, no CDN): pick puzzle, count, optional
   seed, generate; shows timings. Keep it plain and readable.
6. `.gitignore`: ignore `crates/tnoodle-wasm/pkg*/`.

## Allowed files
`crates/**`, `Cargo.toml`, `Cargo.lock`, `.gitignore`.

## Forbidden
No commit/push; no installs except what wasm-pack downloads for itself; no sudo; nothing outside allowed files
(PROGRESS.md, PLAN.md, AGENTS.md, docs/, fixtures/, harness/, scripts/ are manager-owned). Every cargo/wasm-pack
command via `scripts/sb ...`, one at a time. Do not start long-running servers (no http server needed; node smoke
test is enough).

## Verification
`scripts/verify.sh` (native, must stay green), the wasm build command, the node smoke test,
`scripts/sb cargo clippy --workspace --tests`, `scripts/sb cargo fmt --all`.

## Report
Outcome; files changed; JS API; wasm size raw/gzip; per-puzzle first-call latency; smoke results N/N;
deviations; anything not verified (e.g. no real browser run).
