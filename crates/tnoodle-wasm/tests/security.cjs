// Run after scripts/sb bash scripts/build-npm.sh. A child timeout bounds hang regressions.
const assert = require('node:assert/strict');
const { spawnSync } = require('node:child_process');
const api = require('../../../npm/dist/node/tnoodle_wasm.js');
if (process.argv[2] === 'frozen') {
  Date.now = () => 0;
  Object.defineProperty(globalThis.performance, 'now', { value: () => 0 });
  const start = process.hrtime.bigint();
  assert.ok(api.scramble('333').length);
  console.log('WASM frozen-clock generation:', Number(process.hrtime.bigint() - start) / 1e6, 'ms');
  process.exit(0);
}
let passed = 0;
function check(fn) { fn(); passed++; }
function rejects(fn, pattern) {
  check(() => assert.throws(fn, e => e instanceof Error &&
    !(e instanceof WebAssembly.RuntimeError) && pattern.test(e.message)));
}
for (const n of [-1, 4294967298, 0, 1.5, NaN, Infinity, 1001]) {
  rejects(() => api.scrambles('222', n), /count/);
  rejects(() => api.seededScrambles('222', 'seed', n, true), /count/);
}
rejects(() => api.multiBld(180, 2000000), /attempts/);
rejects(() => api.multiBld(181, 1), /cubes/);
rejects(() => api.seededMultiBld('seed', 1, -1, true), /attempts/);
for (const value of [42, null, undefined, {}, []]) {
  rejects(() => api.scramble(value), /expected a string for key/);
  rejects(() => api.drawScramble('333', value), /expected a string for scramble/);
  rejects(() => api.seededScramble('333', value, true), /expected a string for seed/);
}
rejects(() => api.drawScramble('333', ' '.repeat(10001)), /10000 bytes/);
check(() => assert.throws(() => api.drawScramble('333', '<x>'.repeat(100)),
  e => e.message.includes('…') && e.message.length < 300));
check(() => assert.ok(api.scramble('333').length));
check(() => assert.equal(api.seededScramble('333', 'tnoodle-rs-0', true),
  require('../../../fixtures/scrambles/333.json').seeded[0].scramble));
check(() => assert.equal(api.seededScramble('222', '\ud800', true),
  api.seededScramble('222', '\ufffd', true)));
check(() => {
  const child = spawnSync(process.execPath, [__filename, 'frozen'], { timeout: 10000, encoding: 'utf8' });
  assert.equal(child.status, 0, String(child.error || child.stderr));
  process.stdout.write(child.stdout);
});
console.log('security:', passed, 'passed, 0 failed');
