# @jimcan92/tnoodle-rs

WCA scrambles and scramble images in the browser and Node.js, from
[tnoodle-rs](https://github.com/jimcan92/tnoodle-rs): a Rust port of
[TNoodle](https://github.com/thewca/tnoodle) (the official WCA scramble program), compiled to
WebAssembly. Seeded scrambles and SVG images are byte-for-byte identical to TNoodle's.

**Credit:** all algorithms, tables, scramble rules and drawing layouts are the work of the TNoodle
authors (Jeremy Fleischman, Chen Shuang, Gregor Billing, Clément Gallet, Lucas Garron, Levi Gibson,
Luis J. Iáñez and the WCA Software Team). This is an unofficial port by jimcan92, not endorsed by
the WCA, and not a replacement for TNoodle at official WCA competitions. It is not related to the
`tnoodle-rs` crate on crates.io, which is a separate port by another author.

## Install

    npm install @jimcan92/tnoodle-rs

## Browser / Vite / bundlers (ES module)

```js
import init, { scramble, drawScramble, puzzles } from '@jimcan92/tnoodle-rs';

await init();                       // loads the .wasm (once)
const s = scramble('333');          // "R2 U' F ..."
const svg = drawScramble('333', s); // "<svg ...>"
```

Calls are synchronous. The first 4x4 / 4x4 BLD / FTO scramble builds lookup tables (~0.7 s) and
3x3 scrambles take ~200 ms each (TNoodle's minimum search time), so in a web page run it in a
Web Worker. With Vite you can pass the wasm URL explicitly:

```js
import wasmUrl from '@jimcan92/tnoodle-rs/tnoodle_wasm_bg.wasm?url';
await init({ module_or_path: wasmUrl });
```

## Node.js

```js
import { scramble, drawScramble } from '@jimcan92/tnoodle-rs'; // no init() needed in Node
console.log(scramble('pyram'));
```

## API

| Function | Returns |
|---|---|
| `puzzles()` | `[{ key, name }]` for the 17 puzzles |
| `scramble(key)` / `scrambles(key, count)` | random-state scramble(s) |
| `seededScramble(key, seed, deterministic)` / `seededScrambles(key, seed, count, deterministic)` | TNoodle's `generateSeededScramble(s)` |
| `multiBld(cubes, attempts)` / `seededMultiBld(seed, cubes, attempts, deterministic)` | multi-blind (333ni) |
| `drawScramble(key, scramble)` | SVG text, TNoodle's default colours |

Puzzle keys: `222 333 444 555 666 777 333ni 444ni 555ni 333fm 444fast pyram skewb minx sq1 clock fto`
(3x3 OH uses `333`; BLD events use the `ni` keys).

## License

AGPL-3.0-or-later, the same as TNoodle (see LICENSE and NOTICE). If you ship this in a web app,
the AGPL requires you to offer that app's source code to its users.

## Limits and safety

Batch counts must be finite integers from 1 to 1,000. Multi-blind calls allow
1–180 cubes per attempt and 1–100 attempts. Drawing accepts at most 10,000
UTF-8 bytes per scramble. Invalid arguments throw JavaScript Errors.
Error messages may contain untrusted input text: display them with
`textContent`, not HTML. Run heavy synchronous calls in a worker, including on
servers, and apply application-level rate limits. Seeds containing lone UTF-16
surrogates are encoded as U+FFFD. A stalled host clock stops search after 200,000 consecutive phase-two
entries without clock progress; normal clocks use `performance.now()` when available.
