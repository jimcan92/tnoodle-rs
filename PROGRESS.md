# tnoodle-rs — progress

Resume here after any stop: read this file top to bottom, then `git log --oneline | head`.

## Current state

- **Phase:** 14a (extra: SVG — svglite, JDK17 Double.toString, cube drawings) — brief docs/briefs/phase14a-svg-core-cubes.md,
  Claude subagent claude-backend-tnoodle-svg. All requested phases (0-13) are done.
- **Next step:** verify 14a (SVG fixtures byte-exact for cube keys), commit, then 14b (other puzzles + wasm drawScramble).

| Phase | Status | Tests |
|-------|--------|-------|
| 0 Setup + harness + fixtures | done | fixtures deterministic (2 runs diffed) |
| 1 Core | done | 20 pass (rng fixtures: 600 bytes + 660 ops; AlgorithmBuilder/solve_in toy tests) |
| 2 2x2 | done | 222: 205/205 det + 205/205 upstream; solver tables fingerprint-equal to Java |
| 3 3x3 (+OH/BLD/FMC) | done | det exact 333/333ni/333fm 105/105 each; upstream: same state 10/10 each; 15 min2phase tables fingerprint-equal |
| 4 4x4 (+ni, fast) | done | det+upstream exact: 444 55/55, 444ni 35/35, 444fast 105/105; tables 0.45 s, 16 MB RSS, ~66 ms/scramble |
| 5 5x5–7x7 (+555ni) | done | det+upstream exact: 555 105, 666 55, 777 55, 555ni 55 |
| 6 Pyraminx | done | det exact 205/205; upstream same state 205/205 (tips incl.) |
| 7 Skewb | done | det exact 205/205; upstream same state + length 205/205 |
| 8 Megaminx | done | det+upstream exact 100/100 (7-line Pochmann scrambles) |
| 9 Square-1 | done | det+upstream exact 205/205; SquareOnePuzzleTest ported |
| 10 Clock | done | det+upstream exact 205/205 |
| 11 FTO | done | det+upstream exact 105/105; tables 0.6 s, ~14 MB (peak RSS 43 MiB) |
| 12 Multi-blind | done | mbld.json 4/4 cases exact (det); upstream same state 39/39 cubes; CLI `333mbf --cubes N` |
| 13 wasm-pack build | done | node smoke 38/38 (all 17 keys == fixtures); wasm 516 KB raw / 196 KB gzip; 444 first call ~0.75 s, fto ~1.1 s |
| 14 SVG drawing (extra) | done | 14a cubes + 14b others; all 17 keys draw, SVG fixtures exact |
| 15a correctly rounded trig | done | java::math sin/cos/acos; Python decimal oracle 3881/3881, in-Rust oracle 200300 sin/cos + 20053 acos; wasm smoke 56/56 strict (no tolerance) |
| 15b test suite | done | all 13 upstream JUnit classes ported (44 @Test + extras); scrambleanalysis module (`analysis` feature); property tests 17 keys x 25-300 seeds; thread tests; workspace 172 pass / 2 ignored; ignored statistical runs pass |

## Environment (coe-server)

- Rust: installed user-locally with rustup (`~/.cargo`, `~/.rustup`, no sudo, PATH not modified;
  `scripts/sb` adds `~/.cargo/bin`).
- JDK: portable Temurin 17 unpacked at `~/.local/opt/jdk-17.0.21.1+2` (no sudo). Only the fixture
  harness uses it. To use a system JDK instead the user can run:
  `sudo apt-get install -y openjdk-17-jdk-headless` and set `JAVA_HOME=/usr/lib/jvm/java-17-openjdk-amd64`.
- Upstream reference checkouts (read-only, not part of this repo):
  `~/dev/projects/tnoodle-ref/tnoodle-lib` (tag v0.20.1, adf797e) and `~/dev/projects/tnoodle-ref/tnoodle`.
- Harness jars (`harness/lib/*.jar`, git-ignored) come from Maven Central: gwtexporter 2.5.1
  (annotations only), slf4j-api/nop 2.0.17. Re-download commands are in the log below.
- wasm: target wasm32-unknown-unknown (rustup) and prebuilt wasm-pack 0.15.2 (github.com/wasm-bindgen/wasm-pack, musl
  binary copied to ~/.cargo/bin), both user-local.
- Every cargo/java build goes through `scripts/sb` (safe-build, build.slice, cargo `-j 2`, Telegram off).

## Assumptions and decisions

- A1. "TNoodle scramblers" = `tnoodle-lib` v0.20.1 (the library the TNoodle server pins).
- A2. Licensing: project is AGPL-3.0-or-later; ported tnoodle-lib code is GPL-3.0-derived and
  combined under GPLv3 §13 (see NOTICE). Attribution in NOTICE/README.
- A3. Fixtures use the public seeded API: `generateSeededScramble("tnoodle-rs-<i>")` and
  `generateSeededScrambles("tnoodle-rs-batch", 5)`. The Rust port must implement SHA1PRNG (SUN)
  seeded before first use, and JDK `Random` method algorithms on top of it.
- A4. OH uses the 3x3 scrambler (as in TNoodle); multi-blind = repeated `333ni` scrambles.
- A5. FTO is in upstream's registry, so it is ported too (phase 11) though not a WCA event.
- A6. SVG drawing is not in the requested order; it is an extra phase after wasm. Fixtures already
  contain 3 SVGs per puzzle.
- A8. Upstream is not fully deterministic for seeded scrambles: (a) min2phase `SearchWCA` stops on wall-clock
  time (60 s max, keeps shortening until 200 ms), so 333/333ni/333fm vary by machine speed; (b) Pyraminx and Skewb
  solvers order moves with an unseeded `new Random()`. Therefore two fixture sets:
  `fixtures/scrambles/` = upstream + `harness/patches/*.patch` (virtual clock: 1 tick per `initPhase2Pre`;
  solver RNG `new Random(0x7e57L)`) -> Rust must match exactly in its deterministic mode;
  `fixtures/upstream/scrambles/` = unmodified -> Rust (normal mode) must match strings for all other puzzles and
  must reach the same scrambled state for 333*/pyram/skewb. The Rust API exposes the deterministic mode as an option
  (e.g. a `Clock`/solver-RNG parameter); default behaviour mirrors upstream.
- A9. Core deviations from Java (no fixture impact): appending a pure rotation in CANONICALIZE_MOVES returns an
  error instead of Java's null/deletion failure; weighted-cost solution reconstruction in generic `solve_in` does not
  assume unit steps; Java HashMap treeified buckets (>8 collisions) are not emulated (`java_map_order` panics).
- A10. Unseeded `generate_scramble()` uses fresh OS entropy per call; on wasm the host must supply entropy (phase 13).
- A11. Phase 3 deviations (no fixture impact): min2phase optimal search/next()/isRec not ported (unused by TNoodle);
  fresh search state per call; `solve_in` maps any min2phase "Error" to None, generation errors -> Err;
  TNOODLE_333_MIN_DISTANCE env override not ported; 333oh = 333 (no own key upstream); on wasm32 normal mode
  currently falls back to the virtual clock (TODO phase 13: browser ms clock). CLI: crates/tnoodle-cli.
- A12. Upstream threephase keeps solver state between scrambles (one `Search` per puzzle per thread: `e12`'s
  initial `edgeo`, `add1`), so a 4x4 scramble depends on earlier scrambles made by the same puzzle instance.
  The port keeps this per instance (`Mutex<Option<Search>>`); a fresh `registry::get` = a fresh JVM. Our fixtures
  are a sequence (seeds 0..N, then batch) in one JVM per file, and the tests replay that order.
  444ni uses its own `applyOrientation` (plain append, NO_MERGING), not the discarding 333ni/555ni variant.
- A13. Multi-blind follows the TNoodle server (PuzzleData.generateEfficientScrambles + WCIFScrambleMatcher): one RNG,
  stream of 333ni scrambles, duplicates dropped, attempts*cubes taken, chunked per attempt, joined with "\n".
  Seeded variant = SHA1PRNG seeded like generateSeededScrambles. Fixtures: fixtures/mbld.json (+ upstream/).
- A14. wasm: lib has host hooks (`tnoodle::host::set_entropy_source`, `set_millis_clock`); tnoodle-wasm installs
  crypto.getRandomValues + Date.now(). Without hooks on wasm, unseeded/normal-mode calls return
  EntropyUnavailable/ClockUnavailable instead of silently using deterministic mode. `min2phase::solution_wca` now
  returns Result. Each JS call uses a fresh puzzle instance (A12). Demo: crates/tnoodle-wasm/www (not browser-tested).
- A7. Single library crate (`crates/tnoodle`) to keep compile time/RAM low; CLI and wasm crates added later.

## Log

- 2026-12-17: Phase 0 started. Repo created, LICENSE (AGPL-3.0 text), NOTICE, README, PLAN.
  Rust + JDK installed user-locally. Harness `harness/src/Fixtures.java` compiled against
  tnoodle-lib sources with plain javac (no Gradle). Jars:
  `curl -sSfLO https://repo1.maven.org/maven2/org/timepedia/exporter/gwtexporter/2.5.1/gwtexporter-2.5.1.jar`,
  `.../org/slf4j/slf4j-api/2.0.17/slf4j-api-2.0.17.jar`, `.../org/slf4j/slf4j-nop/2.0.17/slf4j-nop-2.0.17.jar`.
- 2026-12-17: Found upstream nondeterminism (see A8); added `harness/patches/` and the two-variant generator.
  Counts: 2x2/pyra/skewb/clock/sq1 200, 3x3 family 100, 4x4 50 (+ni 30), 5x5 100, 6x6/7x7/555ni 50, minx/fto/444fast 100.
  Generating everything takes ~2-3 min. Phase 0 done.
- 2026-12-17: Phase 1 done by codex-backend-tnoodle (session 01a28264-007e-7c83-b7af-6861389677f3): JavaRandom/JdkRandom/
  Sha1Prng (+own SHA-1), Puzzle/PuzzleState/DynPuzzle traits, AlgorithmBuilder, generic solve_in, choose, Java HashMap
  order helper, ScrambleOptions + VirtualClock, registry stub, fixture test helpers. Manager re-ran: 20/20 pass, guard clean.
- 2026-12-17: Phase 2 done by codex-backend-tnoodle: generic CubePuzzle (sizes 2-11), TwoByTwoSolver, TwoByTwoCubePuzzle;
  bonus 555/666/777 random-turn scrambles already exact. Manager re-ran: 33/33 pass, guard clean. Deviations: sizes 0/1
  rejected, exact-search length >= 20 returns an error instead of Java's array exception.
- 2026-12-17 13:50: Codex usage limit during Phase 3 (partial min2phase skeleton left uncommitted). Fallback per
  manager rules: Claude subagent continues Phase 3. If a resume finds uncommitted crates/ changes, run
  `scripts/sb cargo test -p tnoodle` and continue Phase 3 from them.
- 2026-12-17: Phase 3 done by Claude subagent claude-backend-tnoodle (Codex skeleton replaced): min2phase (tables 60-67 ms,
  Java 131 ms), 333/333ni/333fm, tnoodle-cli. ~6 ms/scramble deterministic, ~207 ms normal (200 ms timemin like upstream).
  Manager re-ran: 46/46 pass; CLI seed tnoodle-rs-0 == fixture.
- 2026-12-17: Phase 4 done by Claude subagent claude-backend-tnoodle-444: threephase port (Java PriorityQueue order
  reproduced), plain probe-limited min2phase path, 444/444ni/444fast. Manager re-ran: 50/50 pass; CLI == fixtures.
- 2026-12-17: Phase 5 done by Claude subagent claude-backend-tnoodle-555 (555ni reuses the discarding applyOrientation shared
  with 333ni). Added scripts/verify.sh (scope + tests + CLI-vs-fixture for every ported key). 51/51 pass, 11 keys OK.
- 2026-12-17: Phase 6 done by Claude subagent claude-backend-tnoodle-pyram. Solver RNG: det = JdkRandom(0x7e57) per solve,
  normal = entropy-seeded JdkRandom per solve (wasm32 TODO phase 13). verify.sh: 58/58, 12 keys OK.
- 2026-12-17: Phase 7 done by Claude subagent claude-backend-tnoodle-skewb (same solver-RNG design as Pyraminx).
  verify.sh: 65/65, 13 keys OK.
- 2026-12-17: Phase 8 done by Claude subagent claude-backend-tnoodle-minx. Successor order for +/++ moves derived from Java
  HashMap order (affects only which solution the existence check finds). verify.sh: 71/71, 14 keys OK.
- 2026-12-17: Phase 9 done by Claude subagent claude-backend-tnoodle-sq1 (sq12phase + SquareOnePuzzle; sq12phase Search keeps
  no cross-call state, so a fresh Search per call). verify.sh: 78/78, 15 keys OK.
- 2026-12-17: Phase 10 done by Claude subagent claude-backend-tnoodle-clock. verify.sh: 82/82, 16 keys OK.
- 2026-12-17: Phase 11 done by Claude subagent claude-backend-tnoodle-fto (fto3phase; stateless Search). All 17 upstream
  registry keys ported. verify.sh: 88/88, 17 keys OK.
- 2026-12-17: Phase 12 done by Claude subagent claude-backend-tnoodle-mbld (tnoodle::multi_bld, CLI 333mbf). Worker spotted a
  false OK in verify.sh (missing fixture == empty output); fixed: empty output/missing fixture now fail, real 333mbf check
  added. verify.sh: 92/92, 18 checks OK.
- 2026-12-17: Phase 13 done by Claude subagent claude-backend-tnoodle-wasm: crates/tnoodle-wasm (wasm-bindgen + js-sys),
  web + nodejs builds, node smoke test 38/38, demo page. Manager re-ran verify.sh (93/93), both builds, smoke 38/38.
  ALL REQUESTED PHASES DONE. Continuing with extra phase 14 (SVG drawing).
- 2026-12-17 14:58: server OOM (7.2 GB process outside this repo) killed the Phase 14a worker; its partial files were kept.
- 2026-12-17: Phase 14a done by Claude subagent claude-backend-tnoodle-svg (audited + finished the killed worker's java/,
  svglite/ files): JDK 17 Double.toString port (8039 oracle cases), JavaHashMap, svglite, Puzzle drawing API
  (NotYetDrawable for 14b puzzles), cube drawings, CLI --svg. SVG 33/33 deterministic + 33/33 upstream.
  Manager re-ran verify.sh (103/103, 18 checks OK), clippy clean, fmt clean, wasm32 lib build OK.
- 2026-12-17: Phase 14b done by claude-backend-tnoodle-svg: pyram/skewb/minx/sq1/clock/fto drawings, all 17 keys draw;
  SVG fixtures 3/3 per key per set; extra Java oracle (harness/oracles/SvgOracle.java, ignored test) 21/21 per key.
  wasm drawScramble + smoke 56/56; wasm 516 KB -> 666 KB (241 KB gzip). Manager re-ran verify.sh 110/110, smoke 56/56,
  clippy/fmt clean. ALL PHASES (incl. extra 14) DONE.
- A15. Megaminx SVG face order comes from a Java HashMap<Face,Path> keyed by enum identity hash -> not stable across
  JVMs upstream; port hard-codes the fixture order (FACE_DRAW_ORDER). Trig in the drawings goes through
  tnoodle::java::math (phase 15a): correctly rounded sin/cos/acos in pure Rust, identical on every target, so
  wasm SVGs are byte-identical to native (before 15a, wasm32 libm gave sin(toRadians(240)) = -0.8660254037844385,
  1 ulp off). Java HotSpot and glibc are NOT correctly rounded in general (glibc differed from the exact value in
  262 of 200300 random sin/cos cases, and in 14 of 20053 acos cases), but they agree with the correctly rounded value on every argument
  the drawings use (tests/trig.rs checks all of them), which is why the fixtures still match. A future drawing
  argument where Java is off by 1 ulp would show up as a fixture mismatch.
- A16. Test suite (15b): upstream JUnit tests are ported from tnoodle-lib v0.20.1 sources only (no other Rust port was
  read). SecureRandom / random master seeds become fixed seeds (FtoCubieTest: `TNOODLE_TEST_SEED` overrides).
  Not portable 1:1: HugeScrambleTest.testNames' GWT `@Export`/`Exportable` half, testThreads' LockHolder (Rust callers
  don't lock puzzles). `tnoodle::analysis` (feature `analysis`, off by default, no deps) ports scrambleanalysis plus the
  commons-math3 pieces it uses (chi-square, binomial, regularized gamma); logGamma uses Lanczos for all x >= 0.5 and the
  binomial pmf uses logGamma, so p-values match commons-math3 to ~1e-14, not bit for bit. Faithfully kept: the two-sided
  binomial p-value counts the centre twice when k = n/2, p = 0.5 (can exceed 1). CubeHelper's javadoc example "F moves
  UF to 5" is wrong upstream (the code returns 9 = FR); the test asserts the code's value. Upstream's App.java CLI is not
  ported (tnoodle-cli/Cargo.toml was out of scope); `cube_test::test_scrambles_report` + `scramble_provider` replace it.
- 2026-12-17: Public release prep: history rewritten before the first push to drop private absolute paths
  (briefs, verify.sh log path) and a note about unrelated local projects (AGENTS.md); pre-rewrite backup bundle
  kept outside the repo. .gitignore covers pkg/, pkg-node/, node_modules, jars, JDKs and reference checkouts;
  scripts/sb falls back to running directly when safe-build is absent; README credits TNoodle. verify.sh 110/110.
- 2026-12-17: Phase 15a done by Claude subagent claude-backend-tnoodle-trig: crates/tnoodle/src/java/math.rs
  (double-double fast path with Cody-Waite reduction + Ziv rounding test; big fixed-point fallback with Machin pi
  and exact long-division reduction for the whole double range; acos via Newton on sin). All .sin()/.cos()/.acos()
  in the drawing code replaced. Oracles: harness/trig_oracle.py (Python decimal, 110 digits) -> 3881 committed
  cases, all exact (glibc differs in 5); in-Rust big-number oracle: 100150 args x sin/cos + 20053 acos, all exact,
  0 fast-path fallbacks, glibc differs in 262 + 14; all 121 drawing arguments equal glibc. verify.sh 117/117, 18 OK;
  wasm smoke 56/56 with the 1-ulp tolerance removed; wasm 665869 -> 673334 bytes (+7.3 KB).
- 2026-12-17: Phase 15b done by Claude subagent claude-test-tnoodle-suite: all 13 upstream JUnit classes / 44 @Test
  ported (tests/junit_scrambles.rs, junit_fto3phase.rs, junit_scrambleanalysis.rs; one snake_case fn per @Test), the
  scrambleanalysis module as `tnoodle::analysis` (feature `analysis`, off by default), tests/properties.rs (17 keys x
  25-300 seeds: apply, inverse -> solved, upstream length/shape rules, determinism, well-formed SVG) and tests/threads.rs
  (51 threads cold start, shared instance, registry::get per thread; == single-thread). No library bug found.
  cargo test --workspace 172 pass / 2 ignored (was 117); --features analysis 190 pass / 4 ignored; ignored runs:
  6500 deterministic seeded 333 scrambles pass all 5 tests (28 s), 6500 normal-mode unseeded pass (21.7 min),
  CubeTestTest's 20000 random-move scrambles fail them as expected, benchmarking OK. verify.sh 172/172, 18 OK.
- 2026-12-17: Security hardening (codex-security): M1/M3 bound wasm batches to 1,000,
  multi-blind to 180 cubes x 100 attempts, validate finite integer counts before conversion,
  retain checked multiplication and cap initial allocations at 1,024. M2 uses performance.now
  with Date.now fallback, clamps HostClock backwards readings, and caps WCA searches at
  100,000 phase-2 entries independently of time (500x the standard 200-tick minimum and
  above the 60,000-tick maximum; also bounds the no-solution phase). L1/I1 use fail-closed
  /dev/urandom on Unix and reject all-zero entropy hooks; other native targets retain
  RandomState plus time. L2/L4 validate JS string arguments and cap drawing input at
  10,000 UTF-8 bytes. L3 truncates echoed input at 100 Unicode characters. L5 makes
  min2phase string parsing return Option on malformed tokens (existing test callers unwrap;
  expected values unchanged). L6 handles non-UTF-8 CLI arguments as usage errors and
  propagates entropy failures. L7 adds standalone npm build path remapping, home-path
  scanning and Node >=20 metadata. L8 uses a private mktemp verification log with cleanup.
  I2 XML-escapes SVG attribute/style/transform values and text. Added Rust and Node security
  regressions and safety documentation. No dependencies, version, fixtures or oracle changes.
  Verification: fmt --check and clippy --workspace --all-targets -D warnings pass;
  final verify.sh workspace run 179 passed / 0 failed (2 ignored), all 18 CLI fixture
  comparisons OK. Web + Node npm builds pass; Node v24.4.1 security checks 38/38
  (frozen clocks complete under a 10-second child timeout), existing wasm smoke 56/56,
  including all 102 SVG fixture comparisons byte-exact. All four built/copied wasm
  artifacts contain no /home/ paths. Generated declarations retain string/number types.
  Non-Unix fallback and forced /dev/urandom failure were not runtime-tested; no browser
  UI testing performed. No commit, push or publish.
- 2026-12-17: M2 manager-review follow-up (codex-security): replaced the total
  100,000 phase-two-entry ceiling above with STALL_LIMIT = 200,000 consecutive
  entries without clock progress. Track the last advancing elapsed-millisecond
  reading and reset the stall counter whenever it advances; backwards readings
  count as stalled. The manager measured roughly 200 entries per millisecond
  here (about 20,000 at 100 ms clock resolution), leaving room for fast machines
  and coarse clocks without imposing a total search ceiling. VirtualClock
  advances every entry and never accumulates stalls. Added frozen-clock timing
  output to native/Node regressions and updated the npm safety note.
  Follow-up verification: cargo test --workspace -- --nocapture: 179 passed,
  0 failed, 2 ignored; native frozen-clock generation 2.916 s (<10 s).
  verify.sh: 179 passed / 0 failed, all 18 CLI keys OK. npm web/Node builds pass;
  Node security 38/38, frozen-clock generation 5.493 s (<10 s child timeout);
  existing smoke 56/56, including 102 exact SVG comparisons. Normal unseeded
  333/333ni/333fm smoke calls each took 201 ms. Formatting and clippy -D warnings
  pass; all four wasm artifacts have zero /home/ matches. No commit.
