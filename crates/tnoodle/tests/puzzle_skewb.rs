//! Skewb: deterministic fixtures exact; upstream fixtures same state.
mod common;
use common::FixtureSet;
use tnoodle::{
    puzzle::{skewb_solver::*, SkewbPuzzle, SkewbState},
    registry,
    rng::JdkRandom,
    scrambles::{Puzzle, PuzzleState, ScrambleOptions},
};

fn solved() -> SkewbState {
    SkewbState::solved()
}
fn assert_length_rule(scramble: &str) {
    assert_eq!(scramble.split(' ').count(), 11, "{scramble}");
}

#[test]
fn deterministic_skewb() {
    let puzzle = registry::get("skewb").unwrap();
    let fixture = common::load("skewb", FixtureSet::Deterministic);
    assert_eq!(puzzle.short_name(), fixture.short_name);
    assert_eq!(puzzle.long_name(), fixture.long_name);
    let opts = ScrambleOptions {
        deterministic: true,
    };
    for row in &fixture.seeded {
        let actual = puzzle
            .generate_seeded_scramble_with(&row.seed, &opts)
            .unwrap();
        assert_eq!(actual, row.scramble, "seed {}", row.seed);
    }
    let actual = puzzle
        .generate_seeded_scrambles_with(&fixture.batch.seed, fixture.batch.scrambles.len(), &opts)
        .unwrap();
    assert_eq!(actual, fixture.batch.scrambles);
    eprintln!(
        "skewb deterministic: {}/{} exact",
        fixture.seeded.len() + actual.len(),
        fixture.seeded.len() + fixture.batch.scrambles.len()
    );
}

#[test]
fn upstream_skewb_same_state() {
    let puzzle = registry::get("skewb").unwrap();
    let fixture = common::load("skewb", FixtureSet::Upstream);
    let mut n = 0;
    let mut check = |actual: &str, expected: &str| {
        let a = solved().apply_algorithm(actual).unwrap();
        let b = solved().apply_algorithm(expected).unwrap();
        assert_eq!(a, b, "{actual} vs {expected}");
        assert_length_rule(actual);
        assert_length_rule(expected);
        n += 1;
    };
    for row in &fixture.seeded {
        check(
            &puzzle.generate_seeded_scramble(&row.seed).unwrap(),
            &row.scramble,
        );
    }
    let actual = puzzle
        .generate_seeded_scrambles(&fixture.batch.seed, fixture.batch.scrambles.len())
        .unwrap();
    for (a, b) in actual.iter().zip(&fixture.batch.scrambles) {
        check(a, b);
    }
    let total = fixture.seeded.len() + fixture.batch.scrambles.len();
    assert_eq!(n, total);
    eprintln!("skewb upstream: {n}/{total} same state");
}

#[test]
fn both_sets_via_common_helper() {
    let puzzle = registry::get("skewb").unwrap();
    common::assert_puzzle("skewb", puzzle.as_ref(), |a, b| {
        assert_eq!(
            solved().apply_algorithm(a).unwrap(),
            solved().apply_algorithm(b).unwrap()
        );
    });
}

#[test]
#[allow(clippy::needless_range_loop)]
fn tables() {
    let t = tnoodle::puzzle::skewb_solver::tables();
    assert_eq!(t.permmv.len(), SKEWB_PERMUTATIONS);
    assert_eq!(t.twstmv.len(), TWIST_ORIENTATIONS);
    // Each move is a 3-cycle: applying it three times is the identity.
    for i in 0..SKEWB_PERMUTATIONS {
        for m in 0..N_MOVES {
            let mut q = i;
            for _ in 0..3 {
                q = t.permmv[q][m] as usize;
            }
            assert_eq!(q, i);
        }
    }
    for i in 0..TWIST_ORIENTATIONS {
        for m in 0..N_MOVES {
            let mut q = i;
            for _ in 0..3 {
                q = t.twstmv[q][m] as usize;
            }
            assert_eq!(q, i);
        }
    }
    assert_eq!(t.permprun[0], 0);
    assert_eq!(t.twstprun[0], 0);
    assert!(t.permprun.iter().all(|&p| (-1..=6).contains(&p)));
}

#[test]
fn solver_generated_states_and_solutions() {
    let solver = SkewbSolver;
    let mut r = JdkRandom::new(42);
    for _ in 0..30 {
        let coordinate = solver.random_state(&mut r);
        assert!(coordinate.is_solvable());
        let generator = solver
            .generate_exactly(coordinate, 11, true)
            .unwrap()
            .unwrap();
        let state = solved().apply_algorithm(&generator).unwrap();
        assert_eq!(state.to_solver_state(), coordinate);
        let solution = solver.solve_in(coordinate, 20, false).unwrap().unwrap();
        assert!(state.apply_algorithm(&solution).unwrap().is_solved());
        let min = solution.split_whitespace().count() as i32;
        if min > 0 {
            assert_eq!(solver.solve_in(coordinate, min - 1, true).unwrap(), None);
        }
    }
    assert!(solver
        .generate_exactly(SkewbSolverState::default(), 13, true)
        .is_err());
}

#[test]
fn sticker_model_agrees_with_solver() {
    let mut state = solved();
    assert_eq!(state.to_solver_state(), SkewbSolverState::default());
    let names = ["R", "U", "L", "B", "R'", "U'", "L'", "B'"];
    for i in 0..200usize {
        state = state.apply(names[(i * 5 + i / 8) % 8]).unwrap();
        let c = state.to_solver_state();
        assert!(c.is_solvable());
        let solution = SkewbSolver.solve_in(c, 11, true).unwrap().unwrap();
        assert!(state.apply_algorithm(&solution).unwrap().is_solved());
    }
}

#[test]
fn puzzle_basics() {
    let p = SkewbPuzzle;
    assert_eq!(Puzzle::short_name(&p), "skewb");
    assert_eq!(Puzzle::long_name(&p), "Skewb");
    assert_eq!(p.wca_min_scramble_distance(), 7);
    let names: Vec<String> = solved()
        .successors_by_name()
        .into_iter()
        .map(|(m, _)| m)
        .collect();
    assert_eq!(names.join(" "), "R R' U U' L L' B B'");
    assert_eq!(p.solve_in(&solved(), 0).unwrap(), Some(String::new()));
    let s = solved().apply_algorithm("R B'").unwrap();
    assert_eq!(p.solve_in(&s, 1).unwrap(), None);
    assert_eq!(p.solve_in(&s, 2).unwrap().as_deref(), Some("B R'"));
    let row = |v: i32| (0..5).fold(1i32, |h, _| h.wrapping_mul(31).wrapping_add(v));
    let expected = (0..6).fold(1i32, |h, f| h.wrapping_mul(31).wrapping_add(row(f)));
    assert_eq!(solved().java_hash_code(), expected);
}
