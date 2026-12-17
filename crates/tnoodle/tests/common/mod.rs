//! Shared fixture loader for later puzzle phases. SVG data is retained for
//! the drawing phase. Generation tests run both patched and upstream fixtures.
#![allow(dead_code)]
use serde::Deserialize;
use tnoodle::scrambles::{DynPuzzle, ScrambleOptions};
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ScrambleFixture {
    pub registry: String,
    pub short_name: String,
    pub long_name: String,
    pub seeded: Vec<Seeded>,
    pub batch: Batch,
    pub svg: Vec<Svg>,
}
#[derive(Deserialize, Debug)]
pub struct Seeded {
    pub seed: String,
    pub scramble: String,
}
#[derive(Deserialize, Debug)]
pub struct Batch {
    pub seed: String,
    pub scrambles: Vec<String>,
}
#[derive(Deserialize, Debug)]
pub struct Svg {
    pub scramble: String,
    pub svg: String,
}
#[derive(Clone, Copy)]
pub enum FixtureSet {
    Deterministic,
    Upstream,
}
pub fn load(name: &str, set: FixtureSet) -> ScrambleFixture {
    assert!(!name.contains(['/', '\\']) && !name.contains(".."));
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures");
    let root = match set {
        FixtureSet::Deterministic => root,
        FixtureSet::Upstream => root.join("upstream"),
    };
    serde_json::from_str(
        &std::fs::read_to_string(root.join("scrambles").join(format!("{name}.json"))).unwrap(),
    )
    .unwrap()
}
/// Supply a state-equivalence assertion for upstream 333*/pyram/skewb, where
/// A8 permits different strings. All other comparisons are exact.
pub fn assert_puzzle(name: &str, puzzle: &dyn DynPuzzle, equivalent: impl Fn(&str, &str)) {
    for set in [FixtureSet::Deterministic, FixtureSet::Upstream] {
        let fixture = load(name, set);
        assert_eq!(puzzle.short_name(), fixture.short_name);
        assert_eq!(puzzle.long_name(), fixture.long_name);
        let deterministic = matches!(set, FixtureSet::Deterministic);
        let opts = ScrambleOptions { deterministic };
        let compare = |actual: &str, expected: &str| {
            if !deterministic && (name.starts_with("333") || matches!(name, "pyram" | "skewb")) {
                equivalent(actual, expected);
            } else {
                assert_eq!(actual, expected);
            }
        };
        for row in fixture.seeded {
            compare(
                &puzzle
                    .generate_seeded_scramble_with(&row.seed, &opts)
                    .unwrap(),
                &row.scramble,
            );
        }
        let actual = puzzle
            .generate_seeded_scrambles_with(
                &fixture.batch.seed,
                fixture.batch.scrambles.len(),
                &opts,
            )
            .unwrap();
        for (a, b) in actual.iter().zip(&fixture.batch.scrambles) {
            compare(a, b);
        }
    }
}
