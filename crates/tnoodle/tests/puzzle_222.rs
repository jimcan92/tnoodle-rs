mod common;
use tnoodle::{
    puzzle::{two_by_two_solver::*, CubePuzzle, CubeState, TwoByTwoCubePuzzle},
    registry,
    rng::JdkRandom,
    scrambles::{Puzzle, PuzzleState},
};

#[test]
fn fixtures_222_both_sets() {
    let puzzle = registry::get("222").unwrap();
    common::assert_puzzle("222", puzzle.as_ref(), |a, b| assert_eq!(a, b));
}
#[test]
fn coordinates_and_table_inverses_exhaustive() {
    let t = tables();
    for i in 0..N_PERM {
        assert_eq!(pack_perm(&unpack_perm(i)), i);
        assert!(t.prun_perm[i] >= 0);
        for m in 0..N_MOVES {
            let inverse = m / 3 * 3 + 2 - m % 3;
            assert_eq!(t.move_perm[t.move_perm[i][m] as usize][inverse] as usize, i);
        }
    }
    for i in 0..N_ORIENT {
        let cubies = unpack_orient(i);
        assert_eq!(pack_orient(&cubies), i);
        assert_eq!(cubies.iter().map(|v| v >> 3).sum::<u8>() % 3, 0);
        assert!(t.prun_orient[i] >= 0);
        for m in 0..N_MOVES {
            let inverse = m / 3 * 3 + 2 - m % 3;
            assert_eq!(
                t.move_orient[t.move_orient[i][m] as usize][inverse] as usize,
                i
            );
        }
    }
    assert_eq!(t.prun_perm[0], 0);
    assert_eq!(t.prun_orient[0], 0);
}

#[test]
fn tables_match_upstream_java_fingerprints() {
    // FNV-1a over Java big-endian int values; oracle source is retained in
    // harness/oracles/TwoByTwoTableHashes.java. Covers every table entry.
    fn hash(values: impl IntoIterator<Item = i32>) -> u64 {
        values
            .into_iter()
            .flat_map(i32::to_be_bytes)
            .fold(0xcbf29ce484222325u64, |h, b| {
                (h ^ b as u64).wrapping_mul(0x100000001b3)
            })
    }
    let t = tables();
    assert_eq!(
        hash(t.move_perm.iter().flatten().map(|&v| v as i32)),
        0xfa7f9b182624e325
    );
    assert_eq!(
        hash(t.move_orient.iter().flatten().map(|&v| v as i32)),
        0x26db54b52bcba757
    );
    assert_eq!(
        hash(t.prun_perm.iter().map(|&v| v as i32)),
        0x90882e8cc425b299
    );
    assert_eq!(
        hash(t.prun_orient.iter().map(|&v| v as i32)),
        0x1c0cf83b269818e5
    );
}
#[test]
fn sticker_model_agrees_with_solver_tables() {
    let mut state = CubeState::solved(2);
    let mut coordinate = TwoByTwoState::default();
    let t = tables();
    for i in 0..300 {
        let m = (i * 7 + i / 9) % 9;
        state = state.apply(MOVE_TO_STRING[m]).unwrap();
        coordinate = TwoByTwoState {
            permutation: t.move_perm[coordinate.permutation][m] as usize,
            orientation: t.move_orient[coordinate.orientation][m] as usize,
        };
        assert_eq!(state.to_two_by_two_state(), coordinate);
    }
}
#[test]
fn solver_bounds_and_generated_states() {
    let solver = TwoByTwoSolver;
    assert_eq!(
        solver.solve_in(TwoByTwoState::default(), 0).unwrap(),
        Some(String::new())
    );
    assert_eq!(
        solver.solve_in(TwoByTwoState::default(), i32::MAX).unwrap(),
        Some(String::new())
    );
    assert_eq!(solver.solve_in(TwoByTwoState::default(), -1).unwrap(), None);
    assert!(solver
        .generate_exactly(TwoByTwoState::default(), 20)
        .is_err());
    assert!(solver
        .solve_in(
            TwoByTwoState {
                permutation: N_PERM,
                orientation: 0
            },
            3
        )
        .is_err());
    assert!(solver
        .solve_in(
            TwoByTwoState {
                permutation: 0,
                orientation: N_ORIENT
            },
            3
        )
        .is_err());
    assert_eq!(
        solver
            .generate_exactly(TwoByTwoState::default(), 1)
            .unwrap(),
        None
    );
    let mut r = JdkRandom::new(42);
    for _ in 0..20 {
        let coordinate = solver.random_state(&mut r);
        let generator = solver.generate_exactly(coordinate, 11).unwrap().unwrap();
        assert_eq!(generator.split(' ').count(), 11);
        let state = CubeState::solved(2).apply_algorithm(&generator).unwrap();
        assert_eq!(state.to_two_by_two_state(), coordinate);
        let solution = solver.solve_in(coordinate, 11).unwrap().unwrap();
        assert!(state.apply_algorithm(&solution).unwrap().is_solved());
        let min = solution.split_whitespace().count() as i32;
        if min > 0 {
            assert_eq!(solver.solve_in(coordinate, min - 1).unwrap(), None);
        }
    }
    let puzzle = TwoByTwoCubePuzzle;
    assert_eq!(puzzle.wca_min_scramble_distance(), 4);
    assert!(puzzle
        .solve_in(&CubePuzzle::new(3).solved_state(), 3)
        .is_err());
    assert!(puzzle
        .solve_in(&puzzle.solved_state().apply("R").unwrap(), 0)
        .unwrap()
        .is_none());
}
