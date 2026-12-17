//! WebAssembly bindings for tnoodle-rs (wasm-bindgen).
//!
//! On module start this installs the `tnoodle::host` hooks: entropy from
//! `crypto.getRandomValues` and a millisecond clock from `Date.now()` (the
//! same resolution as Java's `System.currentTimeMillis()` used by min2phase).
//! Every call builds a fresh puzzle instance, so a seeded call gives the same
//! result as the first scramble of a fresh JVM / `tnoodle-cli` run.
//!
//! Errors are thrown as JS `Error`s with the library's message.
#![forbid(unsafe_code)]
use js_sys::{Array, Object, Reflect};
use tnoodle::{
    multi_bld,
    registry::{self, PuzzleRegistry},
    scrambles::{DynPuzzle, ScrambleOptions},
};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = crypto, js_name = getRandomValues, catch)]
    fn crypto_get_random_values(buf: &mut [u8]) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_namespace = console, js_name = error)]
    fn console_error(message: &str);
}

fn js_entropy(buf: &mut [u8]) -> bool {
    // getRandomValues accepts at most 65536 bytes per call.
    buf.chunks_mut(65536)
        .all(|chunk| crypto_get_random_values(chunk).is_ok())
}

fn js_millis() -> f64 {
    js_sys::Date::now()
}

/// Installs the host hooks. Runs automatically when the module starts; safe
/// to call again.
#[wasm_bindgen(start, js_name = installHooks)]
pub fn install_hooks() {
    tnoodle::host::set_entropy_source(Some(js_entropy));
    tnoodle::host::set_millis_clock(Some(js_millis));
    std::panic::set_hook(Box::new(|info| {
        console_error(&format!("tnoodle panic: {info}"))
    }));
}

fn err(e: tnoodle::scrambles::Error) -> JsError {
    JsError::new(&e.to_string())
}

fn puzzle(key: &str) -> Result<Box<dyn DynPuzzle>, JsError> {
    registry::get(key).map_err(err)
}

/// All registry puzzles as `[{key, name}]`, in upstream registry order.
#[wasm_bindgen]
pub fn puzzles() -> Result<Array, JsError> {
    let out = Array::new();
    for p in PuzzleRegistry::ALL {
        let name = p.get().map_err(err)?.long_name().to_string();
        let obj = Object::new();
        Reflect::set(&obj, &"key".into(), &p.key().into()).map_err(js_err)?;
        Reflect::set(&obj, &"name".into(), &name.into()).map_err(js_err)?;
        out.push(&obj);
    }
    Ok(out)
}

fn js_err(v: JsValue) -> JsError {
    JsError::new(&v.as_string().unwrap_or_else(|| format!("{v:?}")))
}

/// One unseeded scramble (fresh entropy, real-clock min2phase search).
#[wasm_bindgen]
pub fn scramble(key: &str) -> Result<String, JsError> {
    puzzle(key)?.generate_scramble().map_err(err)
}

/// `count` unseeded scrambles from one entropy-seeded RNG.
#[wasm_bindgen]
pub fn scrambles(key: &str, count: u32) -> Result<Vec<String>, JsError> {
    let p = puzzle(key)?;
    let mut r = tnoodle::rng::Sha1Prng::try_from_entropy().map_err(err)?;
    let opts = ScrambleOptions::default();
    (0..count)
        .map(|_| p.generate_wca_scramble(&mut r, &opts).map_err(err))
        .collect()
}

/// Puzzle.generateSeededScramble(seed). `deterministic` selects the virtual
/// clock / fixed solver RNG (bit-exact with the fixtures, see PROGRESS.md A8).
#[wasm_bindgen(js_name = seededScramble)]
pub fn seeded_scramble(key: &str, seed: &str, deterministic: bool) -> Result<String, JsError> {
    puzzle(key)?
        .generate_seeded_scramble_with(seed, &ScrambleOptions { deterministic })
        .map_err(err)
}

/// Puzzle.generateSeededScrambles(seed, count).
#[wasm_bindgen(js_name = seededScrambles)]
pub fn seeded_scrambles(
    key: &str,
    seed: &str,
    count: u32,
    deterministic: bool,
) -> Result<Vec<String>, JsError> {
    puzzle(key)?
        .generate_seeded_scrambles_with(seed, count as usize, &ScrambleOptions { deterministic })
        .map_err(err)
}

/// Multi-blind: `attempts` strings of `cubes` 333ni scrambles joined by "\n".
#[wasm_bindgen(js_name = multiBld)]
pub fn multi_bld(cubes: u32, attempts: u32) -> Result<Vec<String>, JsError> {
    multi_bld::generate_multi_bld_unseeded(attempts as usize, cubes as usize).map_err(err)
}

/// Seeded multi-blind (one SHA1PRNG seeded with `seed`).
#[wasm_bindgen(js_name = seededMultiBld)]
pub fn seeded_multi_bld(
    seed: &str,
    cubes: u32,
    attempts: u32,
    deterministic: bool,
) -> Result<Vec<String>, JsError> {
    multi_bld::generate_seeded_multi_bld(
        seed,
        attempts as usize,
        cubes as usize,
        &ScrambleOptions { deterministic },
    )
    .map_err(err)
}

/// `Puzzle.drawScramble(scramble, null).toString()`: the SVG drawing of
/// `scramble` applied to the solved puzzle, default colour scheme,
/// byte-identical to TNoodle. Throws for an invalid scramble.
#[wasm_bindgen(js_name = drawScramble)]
pub fn draw_scramble(key: &str, scramble: &str) -> Result<String, JsError> {
    puzzle(key)?.draw_scramble_svg(scramble).map_err(err)
}
