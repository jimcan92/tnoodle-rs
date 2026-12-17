//! Phase 14b: pyram, skewb, minx, sq1, clock and fto draw their fixture SVGs
//! byte for byte (`Puzzle.drawScramble(scramble, null).toString()`), in both
//! fixture sets.
mod common;
use common::{load, FixtureSet};
use tnoodle::registry;

fn check(key: &str) {
    let puzzle = registry::get(key).unwrap();
    let mut report = Vec::new();
    let mut failed = false;
    for set in [FixtureSet::Deterministic, FixtureSet::Upstream] {
        let fixture = load(key, set);
        assert!(!fixture.svg.is_empty(), "{key}: no svg fixtures");
        let mut ok = 0;
        for (i, e) in fixture.svg.iter().enumerate() {
            let got = puzzle.draw_scramble_svg(&e.scramble).unwrap();
            if got == e.svg {
                ok += 1;
                continue;
            }
            failed = true;
            let at = got
                .bytes()
                .zip(e.svg.bytes())
                .position(|(a, b)| a != b)
                .unwrap_or(got.len().min(e.svg.len()));
            let from = at.saturating_sub(80);
            eprintln!(
                "{key} svg #{i} ({:?}) differs at byte {at}:\n got: {}\n exp: {}",
                e.scramble,
                &got[from..(at + 80).min(got.len())],
                &e.svg[from..(at + 80).min(e.svg.len())]
            );
        }
        report.push(format!("{ok}/{}", fixture.svg.len()));
    }
    eprintln!("{key}: det {} upstream {}", report[0], report[1]);
    assert!(!failed, "{key}: SVG mismatch (see stderr)");
}

#[test]
fn pyram_svgs_match_fixtures() {
    check("pyram");
}
#[test]
fn skewb_svgs_match_fixtures() {
    check("skewb");
}
#[test]
fn minx_svgs_match_fixtures() {
    check("minx");
}
#[test]
fn sq1_svgs_match_fixtures() {
    check("sq1");
}
#[test]
fn clock_svgs_match_fixtures() {
    check("clock");
}
#[test]
fn fto_svgs_match_fixtures() {
    check("fto");
}

#[test]
fn face_names_and_sizes() {
    let size = |k: &str| registry::get(k).unwrap().preferred_size().unwrap();
    let faces = |k: &str| registry::get(k).unwrap().face_names().unwrap();
    assert_eq!(faces("pyram"), ["D", "F", "L", "R"]);
    assert_eq!(faces("skewb"), ["B", "D", "F", "L", "R", "U"]);
    let s = size("skewb");
    assert_eq!((s.width, s.height), (217, 187));
}

/// Extra reference data from `harness/oracles/SvgOracle.java` (all 17 keys,
/// random walks incl. states the fixtures never reach). Opt-in:
/// `TNOODLE_SVG_ORACLE=<file> cargo test --test svg_others -- --ignored`.
#[test]
#[ignore]
fn svg_oracle_file() {
    let path = std::env::var("TNOODLE_SVG_ORACLE").expect("set TNOODLE_SVG_ORACLE");
    let unescape = |s: &str| {
        let mut out = String::with_capacity(s.len());
        let mut it = s.chars();
        while let Some(c) = it.next() {
            if c == '\\' {
                match it.next() {
                    Some('n') => out.push('\n'),
                    Some('t') => out.push('\t'),
                    Some(o) => out.push(o),
                    None => {}
                }
            } else {
                out.push(c);
            }
        }
        out
    };
    let data = std::fs::read_to_string(path).unwrap();
    let mut counts: std::collections::BTreeMap<String, (usize, usize)> = Default::default();
    let mut minx_order_only = 0;
    for line in data.lines() {
        let mut parts = line.splitn(3, '\t');
        let (key, scramble, svg) = (
            parts.next().unwrap(),
            unescape(parts.next().unwrap()),
            unescape(parts.next().unwrap()),
        );
        let got = registry::get(key).unwrap().draw_scramble_svg(&scramble);
        let entry = counts.entry(key.to_string()).or_default();
        entry.1 += 1;
        let sorted_lines = |s: &str| {
            let mut v: Vec<&str> = s.lines().collect();
            v.sort_unstable();
            v.join("\n")
        };
        match got {
            Ok(got) if got == svg => entry.0 += 1,
            // Megaminx draws faces in Java HashMap<Face, Path> order, keyed by
            // JVM identity hashes: the order differs between JVM contexts
            // (the port uses the fixture harness order), the elements do not.
            Ok(got) if key == "minx" && sorted_lines(&got) == sorted_lines(&svg) => {
                entry.0 += 1;
                minx_order_only += 1;
            }
            Ok(_) => eprintln!("{key} MISMATCH for {scramble:?}"),
            Err(e) => eprintln!("{key} ERROR {e} for {scramble:?}"),
        }
    }
    for (k, (ok, n)) in &counts {
        eprintln!("oracle {k}: {ok}/{n}");
    }
    eprintln!("oracle minx: {minx_order_only} equal up to face order");
    assert!(counts.values().all(|(ok, n)| ok == n));
}
