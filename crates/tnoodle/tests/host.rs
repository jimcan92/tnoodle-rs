//! tnoodle::host hooks. One test function: the hooks are process-global.
use std::sync::atomic::{AtomicU64, Ordering};
use tnoodle::{
    host, multi_bld, registry,
    rng::Sha1Prng,
    scrambles::{Error, ScrambleOptions},
};

fn fixed_entropy(buf: &mut [u8]) -> bool {
    buf.fill(7);
    true
}
fn no_entropy(_: &mut [u8]) -> bool {
    false
}
static NOW: AtomicU64 = AtomicU64::new(0);
fn fast_clock() -> f64 {
    // Each read advances 50 ms, so min2phase's time limits pass quickly.
    NOW.fetch_add(50, Ordering::Relaxed) as f64
}

#[test]
fn host_hooks() {
    let p222 = registry::get("222").unwrap();
    // No hooks: native std entropy.
    assert!(!p222.generate_scramble().unwrap().is_empty());

    host::set_entropy_source(Some(fixed_entropy));
    let expected = p222
        .generate_wca_scramble(&mut Sha1Prng::seeded(&[7; 32]), &ScrambleOptions::default())
        .unwrap();
    assert_eq!(p222.generate_scramble().unwrap(), expected);
    assert_eq!(p222.generate_scramble().unwrap(), expected);

    host::set_entropy_source(Some(no_entropy));
    assert_eq!(p222.generate_scramble(), Err(Error::EntropyUnavailable));
    assert_eq!(
        registry::get("pyram").unwrap().generate_scramble(),
        Err(Error::EntropyUnavailable)
    );
    assert_eq!(
        multi_bld::generate_multi_bld_unseeded(1, 2),
        Err(Error::EntropyUnavailable)
    );
    // Seeded generation needs no entropy hook; deterministic needs no clock.
    let p333 = registry::get("333").unwrap();
    let opts = ScrambleOptions {
        deterministic: true,
    };
    assert!(p333.generate_seeded_scramble_with("x", &opts).is_ok());

    host::set_entropy_source(None);
    let before = NOW.load(Ordering::Relaxed);
    host::set_millis_clock(Some(fast_clock));
    let s = p333.generate_seeded_scramble("tnoodle-rs-0").unwrap();
    assert!(!s.is_empty());
    assert!(
        NOW.load(Ordering::Relaxed) > before,
        "clock hook was not used"
    );
    host::set_millis_clock(None);
}
