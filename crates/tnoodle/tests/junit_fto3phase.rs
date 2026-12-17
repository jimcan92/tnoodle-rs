//! Port of tnoodle-lib's fto3phase JUnit test `FtoCubieTest.java` (v0.20.1).
//!
//! Upstream seeds `java.util.Random` with a random master seed, or with the
//! `test.seed` system property. Here the master seed is fixed (reproducible)
//! unless `TNOODLE_TEST_SEED=<i64>` is set; it is printed either way.
use std::sync::Mutex;
use tnoodle::{
    fto3phase::{
        from_alg, FtoCubie, Search, B, BL, BLP, BP, BR, BRP, D, DP, F, FP, G3_MOVESET, L, LP, R,
        RP, U, UP,
    },
    rng::{JavaRandom, JdkRandom},
};

const DEFAULT_MASTER_SEED: i64 = 0x0f70_c0be;

/// `setupMasterSeed` + the shared static `random` (one stream for the whole
/// class in Java; one stream per test here, since Rust tests run in
/// parallel and in no fixed order).
fn random() -> JdkRandom {
    static PRINTED: Mutex<bool> = Mutex::new(false);
    let master_seed = std::env::var("TNOODLE_TEST_SEED")
        .ok()
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().expect("TNOODLE_TEST_SEED must be an i64"))
        .unwrap_or(DEFAULT_MASTER_SEED);
    let mut printed = PRINTED.lock().unwrap();
    if !*printed {
        println!("--> Using Master Seed: {master_seed}");
        *printed = true;
    }
    JdkRandom::new(master_seed)
}

const CW_MOVES: [i32; 8] = [R, L, B, D, U, F, BR, BL];
const CCW_MOVES: [i32; 8] = [RP, LP, BP, DP, UP, FP, BRP, BLP];
const NAMES: [&str; 8] = ["R", "L", "B", "D", "U", "F", "BR", "BL"];
/// R, RP, L, LP, B, BP, U, UP, D, DP (upstream comments the same set as
/// "R,RP,L,LP,B,BP,D,DP,U,UP"; the constants are R=0 .. DP=9 either way).
const SAFE_MOVES: [i32; 10] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];

fn scrambled(random: &mut JdkRandom, moves: &[i32]) -> FtoCubie {
    let mut cube = FtoCubie::new();
    for _ in 0..100 {
        cube.turn(moves[random.next_int_bound(moves.len() as i32) as usize]);
    }
    cube
}

const ALL_MOVES: [i32; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];

/// FtoCubieTest.testAllMoves3ReturnToSolved
#[test]
fn test_all_moves3_return_to_solved() {
    for (&cw, name) in CW_MOVES.iter().zip(NAMES) {
        let mut cube = FtoCubie::new();
        cube.turn(cw);
        cube.turn(cw);
        cube.turn(cw);
        assert_eq!(FtoCubie::new(), cube, "{name}^3 should return to solved");
    }
}

/// FtoCubieTest.testAllMovesFollowedByInverseReturnToSolved
#[test]
fn test_all_moves_followed_by_inverse_return_to_solved() {
    for ((&cw, &ccw), name) in CW_MOVES.iter().zip(&CCW_MOVES).zip(NAMES) {
        let mut cube = FtoCubie::new();
        cube.turn(cw);
        cube.turn(ccw);
        assert_eq!(
            FtoCubie::new(),
            cube,
            "{name} followed by {name}' should return to solved"
        );
    }
}

/// FtoCubieTest.testEdgeIndex
#[test]
fn test_edge_index() {
    let mut random = random();
    for _ in 0..10000 {
        let fto_cubie = scrambled(&mut random, &ALL_MOVES);
        let idx = fto_cubie.pack_all_edges();
        let mut test_cube = FtoCubie::new();
        test_cube.set_all_edges(idx);
        assert_eq!(idx, test_cube.pack_all_edges());
        assert_eq!(fto_cubie.edges(), test_cube.edges());
    }
}

/// FtoCubieTest.testTriangleIndex
#[test]
fn test_triangle_index() {
    let mut random = random();
    for _ in 0..10000 {
        let fto_cubie = scrambled(&mut random, &ALL_MOVES);
        let idx = fto_cubie.pack_all_triangles(0);
        let mut test_cube = FtoCubie::new();
        test_cube.set_all_triangles(idx, 0);
        assert_eq!(idx, test_cube.pack_all_triangles(0));
        assert_eq!(fto_cubie.triangles_ufbrbl(), test_cube.triangles_ufbrbl());
    }
}

/// FtoCubieTest.testCornerPermutationIndex
#[test]
fn test_corner_permutation_index() {
    let mut random = random();
    for _ in 0..10000 {
        let fto_cubie = scrambled(&mut random, &ALL_MOVES);
        let idx = fto_cubie.pack_all_corner_permutation();
        let mut test_cube = FtoCubie::new();
        test_cube.set_all_corner_permutation(idx);
        assert_eq!(idx, test_cube.pack_all_corner_permutation());
        assert_eq!(fto_cubie.corner_perm(), test_cube.corner_perm());
    }
}

/// FtoCubieTest.testCornerOrientationIndex
#[test]
fn test_corner_orientation_index() {
    let mut random = random();
    for _ in 0..10000 {
        let fto_cubie = scrambled(&mut random, &ALL_MOVES);
        let idx = fto_cubie.pack_all_corner_orientation();
        let mut test_cube = FtoCubie::new();
        test_cube.set_all_corner_orientation(idx);
        assert_eq!(idx, test_cube.pack_all_corner_orientation());
        assert_eq!(fto_cubie.corner_ori(), test_cube.corner_ori());
    }
}

/// FtoCubieTest.testG1EdgeIndex (100000 iterations, as upstream)
#[test]
fn test_g1_edge_index() {
    let mut random = random();
    for _ in 0..100000 {
        let fto_cubie = scrambled(&mut random, &ALL_MOVES);
        let idx = fto_cubie.g1_pack_edges();
        let mut test_cube = FtoCubie::new();
        test_cube.g1_set_edges(idx);
        assert_eq!(idx, test_cube.g1_pack_edges());
    }
}

/// FtoCubieTest.testPhaseOneTriangleIndex
#[test]
fn test_phase_one_triangle_index() {
    let mut random = random();
    for _ in 0..10000 {
        let fto_cubie = scrambled(&mut random, &ALL_MOVES);
        let idx = fto_cubie.g1_pack_triangles();
        let mut test_cube = FtoCubie::new();
        test_cube.g1_set_triangles(idx);
        assert_eq!(idx, test_cube.g1_pack_triangles());
    }
}

/// FtoCubieTest.testEveryMoveHasCorrectInverse. (Upstream also builds an
/// unused `new Random(trial)`; the scramble uses the master stream.)
#[test]
fn test_every_move_has_correct_inverse() {
    let mut random = random();
    for trial in 0..50 {
        let mut state = FtoCubie::new();
        for _ in 0..50 {
            state.turn(random.next_int_bound(16));
        }
        for mv in (0..16).step_by(2) {
            let (cw, ccw) = (mv, mv + 1);
            for (first, second) in [(cw, ccw), (ccw, cw)] {
                let mut result = state;
                result.turn(first);
                result.turn(second);
                let ctx = format!("trial {trial} move {first}+{second}");
                assert_eq!(
                    state.corner_perm(),
                    result.corner_perm(),
                    "{ctx}: cp mismatch"
                );
                assert_eq!(
                    state.corner_ori(),
                    result.corner_ori(),
                    "{ctx}: co mismatch"
                );
                assert_eq!(state.edges(), result.edges(), "{ctx}: edges mismatch");
                assert_eq!(
                    state.triangles_ufbrbl(),
                    result.triangles_ufbrbl(),
                    "{ctx}: centers1 mismatch"
                );
                assert_eq!(
                    state.triangles_rlbd(),
                    result.triangles_rlbd(),
                    "{ctx}: centers2 mismatch"
                );
            }
        }
    }
}

/// FtoCubieTest.testPhaseTwoTrisIndex
#[test]
fn test_phase_two_tris_index() {
    let mut random = random();
    for _ in 0..10000 {
        let fto_cubie = scrambled(&mut random, &SAFE_MOVES);
        let idx = fto_cubie.g2_pack_triangles();
        let mut test_cube = FtoCubie::new();
        test_cube.g2_set_triangles(idx);
        assert_eq!(idx, test_cube.g2_pack_triangles());
        assert_eq!(fto_cubie.triangles_rlbd(), test_cube.triangles_rlbd());
    }
}

/// FtoCubieTest.testPhaseTwoEdgesIndex
#[test]
fn test_phase_two_edges_index() {
    let mut random = random();
    for _ in 0..10000 {
        let fto_cubie = scrambled(&mut random, &SAFE_MOVES);
        let idx = fto_cubie.g2_pack_edges();
        let mut test_cube = FtoCubie::new();
        test_cube.g2_set_edges(idx);
        assert_eq!(idx, test_cube.g2_pack_edges());
    }
}

/// FtoCubieTest.testPhaseTwoTriples
#[test]
fn test_phase_two_triples() {
    let mut random = random();
    for _ in 0..10000 {
        let fto_cubie = scrambled(&mut random, &SAFE_MOVES);
        for color in 0..4 {
            let idx = fto_cubie.g2_pack_triples(color);
            let mut test_cube = FtoCubie::new();
            test_cube.g2_set_triples(idx, color);
            assert_eq!(idx, test_cube.g2_pack_triples(color));
        }
    }
}

/// FtoCubieTest.testPhaseThreeCorners
#[test]
fn test_phase_three_corners() {
    let mut random = random();
    for _ in 0..10000 {
        let fto_cubie = scrambled(&mut random, &G3_MOVESET);
        let idx = fto_cubie.g3_pack_corners();
        let mut test_cube = FtoCubie::new();
        test_cube.g3_set_corners(idx);
        assert_eq!(idx, test_cube.g3_pack_corners());
    }
}

/// FtoCubieTest.testSolvedStartingStates: states already in G1, G2 and G3
/// solve ("solution() will panic if it doesn't work").
#[test]
fn test_solved_starting_states() {
    let solved_g1 = from_alg("R U L D B U B L D B R L B D").unwrap();
    let solved_g2 = from_alg("R L D B U B L B R L B").unwrap();
    let solved_g3 = from_alg("").unwrap();
    let search = Search::new();
    for state in [solved_g1, solved_g2, solved_g3] {
        let solution = search.solution(&state).expect("solution");
        assert!(tnoodle::fto3phase::validate_solution(&solution, &state));
    }
}

/// FtoCubieTest.performanceTest: 100 random states solve (upstream prints
/// the average time and length only). Every solution is checked here.
#[test]
fn performance_test() {
    let n = 100;
    let mut random = random();
    let start = std::time::Instant::now();
    let mut total_moves = 0;
    let search = Search::new();
    for _ in 0..n {
        let rs = FtoCubie::random_cube(&mut random);
        let solution = search.solution(&rs).expect("solution");
        let sollen = solution.split(' ').count();
        assert!(tnoodle::fto3phase::validate_solution(&solution, &rs));
        total_moves += sollen;
    }
    println!(
        "Average Time per Scramble: {}ms",
        start.elapsed().as_millis() / n as u128
    );
    println!(
        "Average Moves per Scramble: {}",
        total_moves as f32 / n as f32
    );
}
