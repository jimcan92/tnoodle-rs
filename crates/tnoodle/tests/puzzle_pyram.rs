//! Pyraminx: deterministic fixtures exact; upstream fixtures same state.
mod common;
use common::FixtureSet;
use tnoodle::{
    puzzle::{pyraminx_solver::*, PyraminxPuzzle, PyraminxState},
    registry,
    rng::JdkRandom,
    scrambles::{Puzzle, PuzzleState, ScrambleOptions},
};

fn solved() -> PyraminxState {
    PyraminxState::solved()
}
/// Turns excluding tips, and unsolved tips, of a scramble string.
fn assert_length_rule(scramble: &str) {
    let moves: Vec<&str> = scramble.split(' ').collect();
    let tips = moves
        .iter()
        .filter(|m| m.starts_with(|c: char| c.is_ascii_lowercase()))
        .count();
    let state = solved().apply_algorithm(scramble).unwrap();
    assert_eq!(state.to_solver_state().unsolved_tips() as usize, tips);
    assert_eq!(moves.len() - tips, 11, "{scramble}");
}

#[test]
fn deterministic_pyram() {
    let puzzle = registry::get("pyram").unwrap();
    let fixture = common::load("pyram", FixtureSet::Deterministic);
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
        "pyram deterministic: {}/{} exact",
        fixture.seeded.len() + actual.len(),
        fixture.seeded.len() + fixture.batch.scrambles.len()
    );
}

#[test]
fn upstream_pyram_same_state() {
    let puzzle = registry::get("pyram").unwrap();
    let fixture = common::load("pyram", FixtureSet::Upstream);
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
    eprintln!("pyram upstream: {n}/{total} same state");
}

#[test]
fn both_sets_via_common_helper() {
    let puzzle = registry::get("pyram").unwrap();
    common::assert_puzzle("pyram", puzzle.as_ref(), |a, b| {
        assert_eq!(
            solved().apply_algorithm(a).unwrap(),
            solved().apply_algorithm(b).unwrap()
        );
    });
}

#[test]
fn coordinates_and_tables() {
    let t = tables();
    let mut edges = [0i32; 6];
    for i in 0..N_EDGE_PERM {
        unpack_edge_perm(i, &mut edges);
        assert_eq!(pack_edge_perm(&edges), i);
        for m in 0..N_MOVES {
            let inverse = m ^ 1;
            assert_eq!(
                t.move_edge_perm[t.move_edge_perm[i][m] as usize][inverse] as usize,
                i
            );
        }
    }
    assert_eq!(t.prun_perm.iter().filter(|&&p| p >= 0).count(), 360);
    for i in 0..N_EDGE_ORIENT {
        unpack_edge_orient(i, &mut edges);
        assert_eq!(pack_edge_orient(&edges), i);
    }
    let mut corners = [0i32; 4];
    for i in 0..N_CORNER_ORIENT {
        unpack_corner_orient(i, &mut corners);
        assert_eq!(pack_corner_orient(&corners), i);
    }
    assert!(t.prun_orient.iter().all(|&p| p >= 0));
    assert_eq!(t.prun_perm[0], 0);
    assert_eq!(t.prun_orient[0], 0);
}

#[test]
fn sticker_model_agrees_with_solver_tables() {
    let t = tables();
    let mut state = solved();
    let mut c = PyraminxSolverState::default();
    assert_eq!(state.to_solver_state(), c);
    for i in 0..300usize {
        let m = (i * 5 + i / 8) % 8;
        state = state.apply(MOVE_TO_STRING[m]).unwrap();
        c = PyraminxSolverState {
            edge_perm: t.move_edge_perm[c.edge_perm][m] as usize,
            edge_orient: t.move_edge_orient[c.edge_orient][m] as usize,
            corner_orient: t.move_corner_orient[c.corner_orient][m] as usize,
            tips: 0,
        };
        let s = state.to_solver_state();
        assert_eq!(
            (s.edge_perm, s.edge_orient, s.corner_orient),
            (c.edge_perm, c.edge_orient, c.corner_orient)
        );
    }
}

#[test]
fn solver_generated_states_and_solutions() {
    let solver = PyraminxSolver;
    let mut r = JdkRandom::new(42);
    for _ in 0..30 {
        let coordinate = solver.random_state(&mut r);
        let generator = solver
            .generate_exactly(coordinate, 11, false, true)
            .unwrap()
            .unwrap();
        let state = solved().apply_algorithm(&generator).unwrap();
        assert_eq!(state.to_solver_state(), coordinate);
        let solution = solver
            .solve_in(coordinate, 20, true, false)
            .unwrap()
            .unwrap();
        assert!(state.apply_algorithm(&solution).unwrap().is_solved());
        let min = solution.split_whitespace().count() as i32;
        if min > 0 {
            assert_eq!(
                solver.solve_in(coordinate, min - 1, true, true).unwrap(),
                None
            );
        }
    }
    assert!(solver
        .generate_exactly(PyraminxSolverState::default(), 21, false, true)
        .is_err());
    assert!(solver
        .solve_in(
            PyraminxSolverState {
                tips: N_TIPS,
                ..Default::default()
            },
            3,
            true,
            true
        )
        .is_err());
}

#[test]
fn puzzle_basics() {
    let p = PyraminxPuzzle;
    assert_eq!(Puzzle::short_name(&p), "pyram");
    assert_eq!(Puzzle::long_name(&p), "Pyraminx");
    assert_eq!(p.wca_min_scramble_distance(), 6);
    let names: Vec<String> = solved()
        .successors_by_name()
        .into_iter()
        .map(|(m, _)| m)
        .collect();
    assert_eq!(names.join(" "), "u u' U U' l l' L L' r r' R R' b b' B B'");
    assert_eq!(p.solve_in(&solved(), 0).unwrap(), Some(String::new()));
    let s = solved().apply_algorithm("U r'").unwrap();
    assert_eq!(p.solve_in(&s, 1).unwrap(), None);
    assert_eq!(p.solve_in(&s, 2).unwrap().as_deref(), Some("U' r"));
    // Upstream Arrays.deepHashCode of the solved image.
    let row = |v: i32| (0..9).fold(1i32, |h, _| h.wrapping_mul(31).wrapping_add(v));
    let expected = (0..4).fold(1i32, |h, f| h.wrapping_mul(31).wrapping_add(row(f)));
    assert_eq!(solved().java_hash_code(), expected);
}
