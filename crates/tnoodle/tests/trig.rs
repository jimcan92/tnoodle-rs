//! Phase 15a: correctly rounded sin/cos/acos (tnoodle::java::math).
//!
//! 1. Every argument the drawing code uses gives the same result as the native libm (glibc, which is what
//!    Java HotSpot returned for these when the fixtures were made).
//! 2. An independent high-precision oracle (Python `decimal`, harness/trig_oracle.py, committed output in
//!    tests/data/trig_oracle.txt) agrees on every case.
use std::f64::consts::PI;
use tnoodle::java::java_to_radians as to_radians;
use tnoodle::java::math::{acos, cos, sin};

/// The trig arguments of square_one.rs, clock.rs, megaminx.rs, pyraminx.rs and svglite rotations,
/// built with the same floating-point expressions as the drawing code.
fn drawing_args() -> Vec<f64> {
    // square_one: 15, 75, +-105, 30/60-degree steps; clock: 30*k ticks and hand positions
    let mut v: Vec<f64> = (-48..=48).map(|i| to_radians((15 * i) as f64)).collect();
    v.extend([
        to_radians(90.0 + 15.0),
        to_radians(-90.0 - 15.0),
        to_radians(15.0),
        to_radians(75.0),
    ]);
    // megaminx: unfold constants and pentagon vertices
    v.extend([0.1 * PI, 0.2 * PI, 0.3 * PI, 0.6 * PI]);
    for a in [1.3, 1.7, 0.1, 0.5, 0.9] {
        v.push(a * PI);
        let mut b: f64 = a;
        b -= 0.2;
        v.push(b * PI);
    }
    // pyraminx triangles
    for a in [7.0 / 6.0, 11.0 / 6.0, 0.5] {
        v.push(a * PI);
        let mut b: f64 = a;
        b += 1.0 / 3.0;
        v.push(b * PI);
    }
    v
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn drawing_arguments_match_native_libm() {
    let args = drawing_args();
    for &x in &args {
        assert_eq!(sin(x).to_bits(), x.sin().to_bits(), "sin({x:e})");
        assert_eq!(cos(x).to_bits(), x.cos().to_bits(), "cos({x:e})");
    }
    // clock.rs arrow_angle
    let a = 2.0f64 / 10.0;
    assert_eq!(acos(a).to_bits(), a.acos().to_bits());
    println!(
        "drawing arguments: {} sin + {} cos + 1 acos match native libm",
        args.len(),
        args.len()
    );
}

#[test]
fn known_values() {
    // the token that differed on wasm32 (Rust libm returned ...385)
    assert_eq!(sin(to_radians(240.0)), -0.8660254037844384);
    assert_eq!(sin(to_radians(120.0)), 0.8660254037844387);
    assert_eq!(acos(0.2), 1.369438406004566);
    // huge arguments (slow path, exact reduction): published values sin(1e22) = -0.85220084976718880177...,
    // cos(1e22) = 0.52321478539513894549...
    assert_eq!(sin(1e22), -0.852_200_849_767_188_8);
    assert_eq!(cos(1e22), 0.523_214_785_395_139);
}

#[test]
fn python_decimal_oracle() {
    let data = include_str!("data/trig_oracle.txt");
    let (mut n, mut libm_diff) = (0, 0);
    for line in data.lines() {
        let mut it = line.split_whitespace();
        let f = it.next().unwrap();
        let x = f64::from_bits(u64::from_str_radix(it.next().unwrap(), 16).unwrap());
        let want = u64::from_str_radix(it.next().unwrap(), 16).unwrap();
        let (got, lib) = match f {
            "sin" => (sin(x), x.sin()),
            "cos" => (cos(x), x.cos()),
            "acos" => (acos(x), x.acos()),
            _ => panic!("bad line {line}"),
        };
        assert_eq!(
            got.to_bits(),
            want,
            "{f}({x:e}) = {got:e}, oracle {:e}",
            f64::from_bits(want)
        );
        if lib.to_bits() != want {
            libm_diff += 1;
        }
        n += 1;
    }
    assert!(n > 3000);
    println!(
        "python oracle: {n} cases, all exact; platform libm differs from the oracle in {libm_diff}"
    );
}
