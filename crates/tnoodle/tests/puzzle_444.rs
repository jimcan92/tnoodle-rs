//! 4x4x4 family: 444 (threephase), 444ni, 444fast. threephase is
//! deterministic, so both fixture sets must match exactly. Each fixture file
//! is checked with a fresh puzzle instance: upstream keeps one solver per
//! puzzle instance whose state carries over between scrambles, and the
//! fixtures were generated in a fresh JVM in file order (seeded, then batch).
mod common;
use common::FixtureSet;
use std::time::Instant;
use tnoodle::{registry, scrambles::ScrambleOptions};

fn vm_hwm_kb() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    status
        .lines()
        .find(|l| l.starts_with("VmHWM:"))?
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()
}

/// Check all seeded rows then the batch, in fixture order, on a fresh puzzle
/// instance.
fn check(name: &str, set: FixtureSet) {
    let fixture = common::load(name, set);
    let puzzle = registry::get(name).unwrap();
    assert_eq!(puzzle.short_name(), fixture.short_name);
    assert_eq!(puzzle.long_name(), fixture.long_name);
    let opts = ScrambleOptions {
        deterministic: matches!(set, FixtureSet::Deterministic),
    };
    let start = Instant::now();
    let mut n = 0;
    for row in &fixture.seeded {
        let actual = puzzle
            .generate_seeded_scramble_with(&row.seed, &opts)
            .unwrap();
        assert_eq!(actual, row.scramble, "{name} seed {}", row.seed);
        n += 1;
    }
    let actual = puzzle
        .generate_seeded_scrambles_with(&fixture.batch.seed, fixture.batch.scrambles.len(), &opts)
        .unwrap();
    assert_eq!(actual, fixture.batch.scrambles, "{name} batch");
    n += actual.len();
    let set_name = match set {
        FixtureSet::Deterministic => "det",
        FixtureSet::Upstream => "upstream",
    };
    eprintln!(
        "{name} {set_name}: {n}/{n} exact, {:.1} ms/scramble, VmHWM {:?} kB",
        start.elapsed().as_secs_f64() * 1000.0 / n as f64,
        vm_hwm_kb()
    );
}

#[test]
fn threephase_tables() {
    let start = Instant::now();
    tnoodle::threephase::init();
    eprintln!(
        "threephase+min2phase tables: {:.0} ms, VmHWM {:?} kB",
        start.elapsed().as_secs_f64() * 1000.0,
        vm_hwm_kb()
    );
}

#[test]
fn fixtures_444_full() {
    check("444", FixtureSet::Deterministic);
    check("444", FixtureSet::Upstream);
}

#[test]
fn fixtures_444ni_full() {
    check("444ni", FixtureSet::Deterministic);
    check("444ni", FixtureSet::Upstream);
}

#[test]
fn fixtures_444fast_both_sets() {
    check("444fast", FixtureSet::Deterministic);
    check("444fast", FixtureSet::Upstream);
}
