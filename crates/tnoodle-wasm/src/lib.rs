//! WebAssembly bindings for tnoodle-rs (wasm-bindgen).
//!
//! On module start this installs the `tnoodle::host` hooks: entropy from
//! `crypto.getRandomValues` and a millisecond clock from `performance.now()`, falling back to `Date.now()`.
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
    let global = js_sys::global();
    if let Ok(performance) = Reflect::get(&global, &"performance".into()) {
        if let Ok(now) = Reflect::get(&performance, &"now".into()) {
            if let Some(now) = now.dyn_ref::<js_sys::Function>() {
                if let Ok(value) = now.call0(&performance) {
                    if let Some(value) = value.as_f64().filter(|v| v.is_finite()) {
                        return value;
                    }
                }
            }
        }
    }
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

pub const MAX_SCRAMBLES_PER_CALL: usize = 1000;
pub const MAX_SCRAMBLE_BYTES: usize = 10_000;

fn string(value: JsValue, param: &str) -> Result<String, JsError> {
    value
        .as_string()
        .ok_or_else(|| JsError::new(&format!("expected a string for {param}")))
}

fn validate_count(value: f64, param: &str, max: usize) -> Result<usize, JsError> {
    if !value.is_finite() || value.fract() != 0.0 || value < 1.0 || value > max as f64 {
        return Err(JsError::new(&format!(
            "{param} must be a finite integer in 1..={max}"
        )));
    }
    Ok(value as usize)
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
pub fn scramble(
    #[wasm_bindgen(unchecked_param_type = "string")] key: JsValue,
) -> Result<String, JsError> {
    puzzle(&string(key, "key")?)?
        .generate_scramble()
        .map_err(err)
}

/// `count` unseeded scrambles from one entropy-seeded RNG.
#[wasm_bindgen]
pub fn scrambles(
    #[wasm_bindgen(unchecked_param_type = "string")] key: JsValue,
    count: f64,
) -> Result<Vec<String>, JsError> {
    let count = validate_count(count, "count", MAX_SCRAMBLES_PER_CALL)?;
    let p = puzzle(&string(key, "key")?)?;
    let mut r = tnoodle::rng::Sha1Prng::try_from_entropy().map_err(err)?;
    let opts = ScrambleOptions::default();
    (0..count)
        .map(|_| p.generate_wca_scramble(&mut r, &opts).map_err(err))
        .collect()
}

/// Puzzle.generateSeededScramble(seed). `deterministic` selects the virtual
/// clock / fixed solver RNG (bit-exact with the fixtures, see PROGRESS.md A8).
#[wasm_bindgen(js_name = seededScramble)]
pub fn seeded_scramble(
    #[wasm_bindgen(unchecked_param_type = "string")] key: JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] seed: JsValue,
    deterministic: bool,
) -> Result<String, JsError> {
    puzzle(&string(key, "key")?)?
        .generate_seeded_scramble_with(&string(seed, "seed")?, &ScrambleOptions { deterministic })
        .map_err(err)
}

/// Puzzle.generateSeededScrambles(seed, count).
#[wasm_bindgen(js_name = seededScrambles)]
pub fn seeded_scrambles(
    #[wasm_bindgen(unchecked_param_type = "string")] key: JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] seed: JsValue,
    count: f64,
    deterministic: bool,
) -> Result<Vec<String>, JsError> {
    let count = validate_count(count, "count", MAX_SCRAMBLES_PER_CALL)?;
    puzzle(&string(key, "key")?)?
        .generate_seeded_scrambles_with(
            &string(seed, "seed")?,
            count,
            &ScrambleOptions { deterministic },
        )
        .map_err(err)
}

/// Multi-blind: `attempts` strings of `cubes` 333ni scrambles joined by "\n".
#[wasm_bindgen(js_name = multiBld)]
pub fn multi_bld(cubes: f64, attempts: f64) -> Result<Vec<String>, JsError> {
    multi_bld::generate_multi_bld_unseeded(
        validate_count(attempts, "attempts", multi_bld::MAX_MULTI_ATTEMPTS)?,
        validate_count(cubes, "cubes", multi_bld::MAX_MULTI_CUBES)?,
    )
    .map_err(err)
}

/// Seeded multi-blind (one SHA1PRNG seeded with `seed`).
#[wasm_bindgen(js_name = seededMultiBld)]
pub fn seeded_multi_bld(
    #[wasm_bindgen(unchecked_param_type = "string")] seed: JsValue,
    cubes: f64,
    attempts: f64,
    deterministic: bool,
) -> Result<Vec<String>, JsError> {
    multi_bld::generate_seeded_multi_bld(
        &string(seed, "seed")?,
        validate_count(attempts, "attempts", multi_bld::MAX_MULTI_ATTEMPTS)?,
        validate_count(cubes, "cubes", multi_bld::MAX_MULTI_CUBES)?,
        &ScrambleOptions { deterministic },
    )
    .map_err(err)
}

/// `Puzzle.drawScramble(scramble, null).toString()`: the SVG drawing of
/// `scramble` applied to the solved puzzle, default colour scheme,
/// byte-identical to TNoodle. Throws for an invalid scramble.
#[wasm_bindgen(js_name = drawScramble)]
pub fn draw_scramble(
    #[wasm_bindgen(unchecked_param_type = "string")] key: JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] scramble: JsValue,
) -> Result<String, JsError> {
    let scramble = string(scramble, "scramble")?;
    if scramble.len() > MAX_SCRAMBLE_BYTES {
        return Err(JsError::new("scramble must be at most 10000 bytes"));
    }
    puzzle(&string(key, "key")?)?
        .draw_scramble_svg(&scramble)
        .map_err(err)
}
