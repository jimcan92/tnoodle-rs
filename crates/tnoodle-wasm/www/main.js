// Demo for the `wasm-pack build --target web` output in ../pkg/.
import init, * as tnoodle from "../pkg/tnoodle_wasm.js";

const $ = (id) => document.getElementById(id);
const MBLD = "333mbf";

function setStatus(text, isError = false) {
  $("status").textContent = text;
  $("status").className = isError ? "error" : "";
}

function generate() {
  const key = $("puzzle").value;
  const count = Math.max(1, Number($("count").value) || 1);
  const seed = $("seed").value.trim();
  const det = $("deterministic").checked;
  if (key === MBLD) {
    const cubes = Math.max(1, Number($("cubes").value) || 1);
    return seed ? tnoodle.seededMultiBld(seed, cubes, count, det) : tnoodle.multiBld(cubes, count);
  }
  if (seed) return tnoodle.seededScrambles(key, seed, count, det);
  return count === 1 ? [tnoodle.scramble(key)] : tnoodle.scrambles(key, count);
}

async function main() {
  const t0 = performance.now();
  await init();
  for (const { key, name } of [...tnoodle.puzzles(), { key: MBLD, name: "3x3x3 Multi-Blind" }]) {
    $("puzzle").add(new Option(`${name} (${key})`, key));
  }
  $("puzzle").addEventListener("change", () => {
    $("cubes-label").hidden = $("puzzle").value !== MBLD;
  });
  $("go").disabled = false;
  setStatus(`Ready (wasm loaded in ${(performance.now() - t0).toFixed(0)} ms).`);

  $("form").addEventListener("submit", (ev) => {
    ev.preventDefault();
    $("go").disabled = true;
    setStatus("Generating… (the first scramble of a puzzle also builds its tables)");
    // Let the browser paint the status before the blocking call.
    setTimeout(() => {
      const start = performance.now();
      try {
        const list = generate();
        const ms = performance.now() - start;
        $("out").replaceChildren(...list.map((s) => Object.assign(document.createElement("li"), { textContent: s })));
        setStatus(`${list.length} scramble(s) in ${ms.toFixed(0)} ms (${(ms / list.length).toFixed(1)} ms each).`);
      } catch (e) {
        setStatus(e instanceof Error ? e.message : String(e), true);
      } finally {
        $("go").disabled = false;
      }
    }, 0);
  });
}

main().catch((e) => setStatus(`Failed to load wasm: ${e}`, true));
