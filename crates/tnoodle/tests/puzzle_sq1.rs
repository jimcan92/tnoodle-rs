//! Square-1: deterministic and upstream fixtures exact (no timing in sq12phase).
mod common;
use common::FixtureSet;
use tnoodle::{
    puzzle::{SquareOnePuzzle, SquareOneState},
    registry,
    rng::JdkRandom,
    scrambles::{AlgorithmBuilder, MergingMode, Puzzle, PuzzleState},
    sq12phase::{self, FullCube, Search, INVERSE_SOLUTION, N_PERMS, N_SHAPES},
};

fn solved() -> SquareOneState {
    SquareOneState::solved()
}

/// Fixtures are generated in one JVM per file (seeds, then batch); replay the
/// same order on one puzzle instance.
#[test]
fn fixtures_exact() {
    let puzzle = registry::get("sq1").unwrap();
    for set in [FixtureSet::Deterministic, FixtureSet::Upstream] {
        let fixture = common::load("sq1", set);
        assert_eq!(puzzle.short_name(), fixture.short_name);
        assert_eq!(puzzle.long_name(), fixture.long_name);
        for row in &fixture.seeded {
            let actual = puzzle.generate_seeded_scramble(&row.seed).unwrap();
            assert_eq!(actual, row.scramble, "seed {}", row.seed);
        }
        let actual = puzzle
            .generate_seeded_scrambles(&fixture.batch.seed, fixture.batch.scrambles.len())
            .unwrap();
        assert_eq!(actual, fixture.batch.scrambles);
        eprintln!(
            "sq1 {}: {}/{} exact",
            if matches!(set, FixtureSet::Deterministic) {
                "deterministic"
            } else {
                "upstream"
            },
            fixture.seeded.len() + actual.len(),
            fixture.seeded.len() + fixture.batch.scrambles.len()
        );
    }
}

#[test]
fn both_sets_via_common_helper() {
    let puzzle = registry::get("sq1").unwrap();
    common::assert_puzzle("sq1", puzzle.as_ref(), |a, b| assert_eq!(a, b));
}

/// SquareOnePuzzleTest.testMergingMode.
#[test]
fn merging_mode() {
    let mut ab = AlgorithmBuilder::new(MergingMode::CanonicalizeMoves, solved());
    assert_eq!(ab.get_total_cost(), 0);
    for (m, cost) in [
        ("(1,0)", 1),
        ("(2,0)", 1),
        ("(0,-1)", 1),
        ("/", 2),
        ("/", 1),
    ] {
        ab.append_move(m).unwrap();
        assert_eq!(ab.get_total_cost(), cost, "after {m}");
    }
    let state = ab.get_state().clone();
    let p = SquareOnePuzzle;
    assert_eq!(p.solve_in(&state, 1).unwrap().as_deref(), Some("(-3,1)"));
    assert_eq!(p.solve_in(&state, 2).unwrap().as_deref(), Some("(-3,1)"));
}

/// SquareOnePuzzleTest.testSlashabilitySolutions.
#[test]
fn slashability_solutions() {
    let p = SquareOnePuzzle;
    for scramble in ["(3,0) / (4,0)", "(3,0) / (1,0)"] {
        let mut ab = AlgorithmBuilder::new(MergingMode::CanonicalizeMoves, solved());
        ab.append_algorithm(scramble).unwrap();
        let state = ab.get_state().clone();
        assert!(!state.can_slash(), "{scramble}");
        let solution = p.solve_in(&state, 3).unwrap().expect(scramble);
        assert!(
            state.apply_algorithm(&solution).unwrap().is_solved(),
            "{scramble}: {solution}"
        );
    }
}

#[test]
fn tables() {
    let t = sq12phase::tables();
    assert_eq!(t.shape.shape_idx.len(), N_SHAPES);
    assert!(t.shape.shape_idx.windows(2).all(|w| w[0] < w[1]));
    assert!(t.shape.shape_prun.iter().all(|&p| p >= 0));
    assert!(t.shape.shape_prun_opt.iter().all(|&p| p >= 0));
    assert_eq!(t.square.square_prun.len(), N_PERMS * 2);
    assert_eq!(t.square.square_prun[0], 0);
    assert!(t.square.square_prun.iter().all(|&p| p >= 0));
    for i in 0..N_PERMS {
        assert_eq!(
            t.square.twist_move[t.square.twist_move[i] as usize] as usize,
            i
        );
        let mut q = i;
        for _ in 0..4 {
            q = t.square.top_move[q] as usize;
        }
        assert_eq!(q, i);
    }
}

#[test]
fn random_states_solve() {
    let mut r = JdkRandom::new(7);
    for _ in 0..20 {
        let cube = FullCube::random_cube(&mut r);
        let generator = Search::new().solution(&cube, INVERSE_SOLUTION).unwrap();
        let state = solved().apply_algorithm(generator.trim()).unwrap();
        assert!(state.can_slash());
        let solution = Search::new().solution(&cube, 0).unwrap();
        assert!(state.apply_algorithm(solution.trim()).unwrap().is_solved());
        // Model round trip: solving toFullCube() also solves the state.
        let solution = Search::new().solution(&state.to_full_cube(), 0).unwrap();
        assert!(state.apply_algorithm(solution.trim()).unwrap().is_solved());
    }
}

#[test]
fn puzzle_basics() {
    let p = SquareOnePuzzle;
    assert_eq!(Puzzle::short_name(&p), "sq1");
    assert_eq!(Puzzle::long_name(&p), "Square-1");
    assert_eq!(p.wca_min_scramble_distance(), 11);
    let names: Vec<String> = solved()
        .successors_by_name()
        .into_iter()
        .map(|(m, _)| m)
        .collect();
    assert_eq!(names.len(), 144);
    assert_eq!(names[0], "(-5,-5)");
    assert_eq!(names[143], "/");
    for (m, s) in solved().successors_by_name() {
        assert_eq!(solved().apply(&m).unwrap(), s);
    }
    for bad in [
        "(0,0)", "(7,0)", "(+1,0)", "(01,0)", "( 1,0)", "1,0", "(-6,0)",
    ] {
        assert!(solved().apply(bad).is_err(), "{bad}");
    }
    // Unslashable states have no "/" successor.
    let s = solved().apply("(-1,0)").unwrap();
    assert!(!s.can_slash());
    assert!(s.apply("/").is_err());
    assert!(s.scramble_successors().iter().all(|(_, x)| x.can_slash()));
    assert_eq!(p.solve_in(&solved(), 0).unwrap().as_deref(), Some(""));
    let expected = SOLVED
        .iter()
        .fold(1i32, |h, &v| h.wrapping_mul(31).wrapping_add(v))
        ^ 1;
    assert_eq!(solved().java_hash_code(), expected);
}

const SOLVED: [i32; 24] = [
    0, 0, 1, 2, 2, 3, 4, 4, 5, 6, 6, 7, 8, 9, 9, 10, 11, 11, 12, 13, 13, 14, 15, 15,
];
