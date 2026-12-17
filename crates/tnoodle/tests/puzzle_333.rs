//! 3x3x3 family: 333, 333ni (BLD), 333fm (FMC). OH = 333.
mod common;
use common::FixtureSet;
use tnoodle::{
    puzzle::{
        CubeState, NoInspectionThreeByThreeCubePuzzle, ThreeByThreeCubeFewestMovesPuzzle,
        ThreeByThreeCubePuzzle,
    },
    registry,
    scrambles::{DynPuzzle, PuzzleState, ScrambleOptions},
};

fn assert_deterministic(name: &str) {
    let puzzle = registry::get(name).unwrap();
    let fixture = common::load(name, FixtureSet::Deterministic);
    assert_eq!(puzzle.short_name(), fixture.short_name);
    assert_eq!(puzzle.long_name(), fixture.long_name);
    let opts = ScrambleOptions {
        deterministic: true,
    };
    let start = std::time::Instant::now();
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
    eprintln!(
        "{name} deterministic: {n}/{n} exact, {:.2} ms/scramble",
        start.elapsed().as_secs_f64() * 1000.0 / n as f64
    );
}

/// Upstream (wall-clock) fixtures: same scrambled state as Java, length rules.
fn assert_upstream(name: &str, seeds: usize) {
    let puzzle = registry::get(name).unwrap();
    let fixture = common::load(name, FixtureSet::Upstream);
    let solved = CubeState::solved(3);
    let mut exact = 0;
    let start = std::time::Instant::now();
    for row in fixture.seeded.iter().take(seeds) {
        let actual = puzzle.generate_seeded_scramble(&row.seed).unwrap();
        let a = solved.apply_algorithm(&actual).unwrap();
        let b = solved.apply_algorithm(&row.scramble).unwrap();
        // CubeState.equals is image equality (rotations included).
        assert_eq!(
            a, b,
            "{name} seed {}: {actual} vs {}",
            row.seed, row.scramble
        );
        let len = actual.split_whitespace().count();
        match name {
            "333fm" => {
                assert!(actual.starts_with("R' U' F ") && actual.ends_with(" R' U' F"));
            }
            "333" => assert!(len <= 21, "{actual}"),
            _ => {}
        }
        if actual == row.scramble {
            exact += 1;
        }
    }
    eprintln!(
        "{name} upstream: {seeds}/{seeds} same state ({exact} identical strings), {:.1} ms/scramble",
        start.elapsed().as_secs_f64() * 1000.0 / seeds as f64
    );
}

#[test]
fn deterministic_333() {
    assert_deterministic("333");
}
#[test]
fn deterministic_333ni() {
    assert_deterministic("333ni");
}
#[test]
fn deterministic_333fm() {
    assert_deterministic("333fm");
}
#[test]
fn upstream_333() {
    assert_upstream("333", 10);
}
#[test]
fn upstream_333ni() {
    assert_upstream("333ni", 10);
}
#[test]
fn upstream_333fm() {
    assert_upstream("333fm", 10);
}

#[test]
fn names() {
    assert_eq!(DynPuzzle::short_name(&ThreeByThreeCubePuzzle), "333");
    assert_eq!(
        DynPuzzle::short_name(&NoInspectionThreeByThreeCubePuzzle),
        "333ni"
    );
    assert_eq!(
        DynPuzzle::short_name(&ThreeByThreeCubeFewestMovesPuzzle),
        "333fm"
    );
}

fn opposite(face: &str) -> &'static str {
    let i = "URFDLB".find(face).unwrap();
    &"DLBURF"[i..i + 1]
}

/// Port of NoInspectionThreeByThreeTest.testSomething (deterministic parts).
#[test]
fn upstream_no_inspection_three_by_three_test() {
    let threes = ThreeByThreeCubePuzzle;
    let solved = CubeState::solved(3);
    for p in ["", "'", "2"] {
        for face in ["U", "R", "F", "D", "L", "B"] {
            for restriction in [face, opposite(face)] {
                let u = solved.apply(&format!("{face}{p}")).unwrap();
                let solution = threes
                    .solve_in_with(&u, 20, Some(restriction), None, true)
                    .unwrap()
                    .unwrap();
                assert!(!solution.starts_with(restriction), "{solution}");
                assert!(!solution.starts_with(opposite(restriction)), "{solution}");
                assert!(u.apply_algorithm(&solution).unwrap().is_solved());
            }
        }
    }
    let scrambled = solved.apply_algorithm("L' R2 U D2 L2").unwrap();
    let solution = threes
        .solve_in_with(&scrambled, 20, Some("L"), None, true)
        .unwrap()
        .unwrap();
    assert!(!solution.starts_with('L'));
    assert!(scrambled.apply_algorithm(&solution).unwrap().is_solved());
    let scrambled = solved
        .apply_algorithm("F D B L' U L' F D' L2 D L' B2 D F2 U B2 R2 U D2 L2")
        .unwrap();
    let solution = threes
        .solve_in_with(&scrambled, 20, Some("L"), None, true)
        .unwrap()
        .unwrap();
    assert!(!solution.starts_with('L') && !solution.starts_with('R'));
    assert!(scrambled.apply_algorithm(&solution).unwrap().is_solved());
}

/// Port of ThreeByThreeCubeFewestMovesTest.testSomething (deterministic parts;
/// seeded RNG instead of SecureRandom for the generation loop).
#[test]
fn upstream_three_by_three_fewest_moves_test() {
    let threes = ThreeByThreeCubePuzzle;
    let solved = CubeState::solved(3);
    let mut canonical: Vec<String> = solved
        .canonical_moves_by_state()
        .into_iter()
        .map(|(_, m)| m)
        .collect();
    canonical.sort();
    let mut desired: Vec<String> = "RUFLDB"
        .chars()
        .flat_map(|f| ["", "'", "2"].map(|d| format!("{f}{d}")))
        .collect();
    desired.sort();
    assert_eq!(canonical, desired);
    for p in ["", "'", "2"] {
        for first in ["U", "R", "F", "D", "L", "B"] {
            for last in ["U", "R", "F", "D", "L", "B"] {
                let u = solved.apply(&format!("{first}{p}")).unwrap();
                let solution = threes
                    .solve_in_with(&u, 20, Some(first), Some(last), true)
                    .unwrap()
                    .unwrap();
                assert!(u.apply_algorithm(&solution).unwrap().is_solved());
                let moves: Vec<&str> = solution.split(' ').collect();
                let (f, l) = (moves[0], moves[moves.len() - 1]);
                assert!(
                    !f.starts_with(first) && !f.starts_with(opposite(first)),
                    "{solution}"
                );
                assert!(
                    !l.starts_with(last) && !l.starts_with(opposite(last)),
                    "{solution}"
                );
            }
        }
    }
    let scrambled = solved.apply_algorithm("L' R2 U D2 L2").unwrap();
    let solution = threes
        .solve_in_with(&scrambled, 20, Some("L"), Some("L"), true)
        .unwrap()
        .unwrap();
    assert!(scrambled.apply_algorithm(&solution).unwrap().is_solved());
    let moves: Vec<&str> = solution.split(' ').collect();
    assert!(!moves[0].starts_with('L') && !moves[moves.len() - 1].starts_with('L'));

    let fm = ThreeByThreeCubeFewestMovesPuzzle;
    let opts = ScrambleOptions {
        deterministic: true,
    };
    for scramble in fm
        .generate_seeded_scrambles_with("fm-test", 10, &opts)
        .unwrap()
    {
        let mut ab = tnoodle::scrambles::AlgorithmBuilder::new(
            tnoodle::scrambles::MergingMode::CanonicalizeMoves,
            CubeState::solved(3),
        );
        ab.append_algorithm(&scramble).unwrap();
        let canon = ab.get_state_and_generator().generator;
        assert_eq!(canon.len(), scramble.len(), "{scramble}");
        assert!(canon.starts_with("R' U' F") && canon.ends_with("R' U' F"));
    }
}
