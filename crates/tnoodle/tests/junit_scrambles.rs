//! Ports of tnoodle-lib's `scrambles` JUnit tests (v0.20.1), one module per
//! Java class, one function per `@Test` (snake_case names).
//!
//! Upstream draws its randomness from `SecureRandom`; the ports use seeded
//! SHA1PRNG/`JdkRandom` streams so failures are reproducible, and keep
//! upstream's normal (wall-clock) mode unless noted.
mod support;
use support::{for_each_puzzle, Visit};
use tnoodle::{
    min2phase,
    puzzle::{
        no_inspection_three_by_three_cube::apply_orientation, pyraminx_solver, two_by_two_solver,
        ClockState, CubeMove, CubePuzzle, CubeState, Face, MegaminxState,
        NoInspectionFiveByFiveCubePuzzle, NoInspectionThreeByThreeCubePuzzle, PyraminxState,
        SquareOnePuzzle, SquareOneState, ThreeByThreeCubeFewestMovesPuzzle, ThreeByThreeCubePuzzle,
        TwoByTwoCubePuzzle, TwoByTwoSolver,
    },
    rng::{JavaRandom, JdkRandom, Sha1Prng},
    scrambles::{
        choose, split_algorithm, AlgorithmBuilder, DynPuzzle, MergingMode, Puzzle, PuzzleState,
        ScrambleOptions,
    },
};

fn opposite(face: &str) -> &'static str {
    let i = "URFDLB".find(face).unwrap();
    &"DLBURF"[i..i + 1]
}

/// AlgorithmBuilderTest.java
mod algorithm_builder_test {
    use super::*;

    /// AlgorithmBuilderTest.testRedundantMoves: 6x6 scramble successors skip
    /// the 3Bw/3Lw/3Dw duplicates, and for every registry puzzle any move
    /// applied twice is redundant.
    #[test]
    fn test_redundant_moves() {
        let moves: Vec<String> = CubePuzzle::new(6)
            .solved_state()
            .scramble_successors()
            .into_iter()
            .map(|(m, _)| m)
            .collect();
        for m in ["3Bw", "3Lw", "3Dw"] {
            assert!(!moves.iter().any(|s| s == m), "{m}");
        }

        struct Redundant;
        impl Visit for Redundant {
            fn visit<P: Puzzle + Send + Sync + 'static>(&mut self, key: &str, make: fn() -> P) {
                let scrambler = make();
                let solved = scrambler.solved_state();
                for (m, _) in solved.successors_by_name() {
                    let mut ab = AlgorithmBuilder::new(MergingMode::NoMerging, solved.clone());
                    ab.append_algorithm(&m).unwrap();
                    // Right now, it is true to say that for every single WCA
                    // puzzle, applying the same move twice is redundant.
                    assert!(ab.is_redundant(&m).unwrap(), "{key}: {m}");
                }
            }
        }
        support::assert_covers_registry();
        for_each_puzzle(&mut Redundant);
    }
}

/// HugeScrambleTest.java
mod huge_scramble_test {
    use super::*;

    /// HugeScrambleTest.testScrambleFiltering: every generated WCA scramble
    /// is at least `wcaMinScrambleDistance` moves from solved.
    #[test]
    fn test_scramble_filtering() {
        struct Filtering(Sha1Prng);
        impl Visit for Filtering {
            fn visit<P: Puzzle + Send + Sync + 'static>(&mut self, key: &str, make: fn() -> P) {
                const SCRAMBLE_COUNT: usize = 10;
                let scrambler = make();
                for _ in 0..SCRAMBLE_COUNT {
                    let scramble = Puzzle::generate_wca_scramble(
                        &scrambler,
                        &mut self.0,
                        &ScrambleOptions::default(),
                    )
                    .unwrap();
                    let state = scrambler.solved_state().apply_algorithm(&scramble).unwrap();
                    let solution = scrambler
                        .solve_in(&state, scrambler.wca_min_scramble_distance() - 1)
                        .unwrap();
                    assert_eq!(solution, None, "{key}: {scramble}");
                }
            }
        }
        for_each_puzzle(&mut Filtering(Sha1Prng::seeded(b"huge-scramble-filtering")));
    }

    /// HugeScrambleTest.testSolveIn: the solved state solves in 0 moves,
    /// and 10 random 4-move walks per puzzle solve in at most 4.
    #[test]
    fn test_solve_in() {
        struct SolveIn(JdkRandom);
        impl Visit for SolveIn {
            fn visit<P: Puzzle + Send + Sync + 'static>(&mut self, key: &str, make: fn() -> P) {
                const SCRAMBLE_COUNT: usize = 10;
                const SCRAMBLE_LENGTH: i32 = 4;
                let scrambler = make();
                let solved = scrambler.solved_state();
                assert_eq!(
                    scrambler.solve_in(&solved, 0).unwrap().as_deref(),
                    Some(""),
                    "{key}"
                );
                for _ in 0..SCRAMBLE_COUNT {
                    let mut state = solved.clone();
                    let mut walk = vec![];
                    for _ in 0..SCRAMBLE_LENGTH {
                        let successors = state.successors_by_name();
                        let (m, next) = choose(&mut self.0, successors).unwrap();
                        walk.push(m);
                        state = next;
                    }
                    let solution = scrambler
                        .solve_in(&state, SCRAMBLE_LENGTH)
                        .unwrap()
                        .unwrap_or_else(|| {
                            panic!("Puzzle {key} solveIn method failed! {}", walk.join(" "))
                        });
                    assert!(
                        state.apply_algorithm(&solution).unwrap().is_solved(),
                        "Solution was not correct: {key} {} -> {solution}",
                        walk.join(" ")
                    );
                }
            }
        }
        for_each_puzzle(&mut SolveIn(JdkRandom::new(0x50_17e1)));
    }

    /// HugeScrambleTest.testThreads: per puzzle, the Java hash of the solved
    /// state is stable, an unseeded scramble generates and draws (also the
    /// empty scramble, Java's `null`), then two threads each generate and
    /// draw 10 scrambles on the same puzzle instance at once (Java's two
    /// ScrambleCachers; the LockHolder that holds the scrambler's monitor has
    /// no Rust counterpart, since Rust puzzles are not locked by callers).
    #[test]
    fn test_threads() {
        struct Threads;
        impl Visit for Threads {
            fn visit<P: Puzzle + Send + Sync + 'static>(&mut self, key: &str, make: fn() -> P) {
                const SCRAMBLE_COUNT: usize = 10;
                let scrambler = make();
                assert_eq!(
                    scrambler.solved_state().java_hash_code(),
                    scrambler.solved_state().java_hash_code()
                );
                let scramble = DynPuzzle::generate_scramble(&scrambler).unwrap();
                Puzzle::draw_scramble(&scrambler, &scramble, None).unwrap();
                Puzzle::draw_scramble(&scrambler, "", None).unwrap();
                let scrambler = &scrambler;
                std::thread::scope(|s| {
                    let cachers: Vec<_> = (0..2)
                        .map(|_| {
                            s.spawn(move || {
                                (0..SCRAMBLE_COUNT)
                                    .map(|_| {
                                        let scramble =
                                            DynPuzzle::generate_scramble(scrambler).unwrap();
                                        Puzzle::draw_scramble(scrambler, &scramble, None).unwrap();
                                        scramble
                                    })
                                    .collect::<Vec<_>>()
                            })
                        })
                        .collect();
                    for cacher in cachers {
                        let scrambles = cacher.join().unwrap();
                        assert_eq!(scrambles.len(), SCRAMBLE_COUNT, "{key}");
                        for scramble in scrambles {
                            scrambler.solved_state().apply_algorithm(&scramble).unwrap();
                        }
                    }
                });
            }
        }
        for_each_puzzle(&mut Threads);
    }

    /// HugeScrambleTest.testNames: each scrambler's short name is its
    /// registry key. The second half (the class implements GWT `Exportable`
    /// and carries `@Export`) is GWT-only and has no Rust counterpart.
    #[test]
    fn test_names() {
        struct Names;
        impl Visit for Names {
            fn visit<P: Puzzle + Send + Sync + 'static>(&mut self, key: &str, make: fn() -> P) {
                assert_eq!(Puzzle::short_name(&make()), key);
                assert_eq!(tnoodle::registry::get(key).unwrap().short_name(), key);
            }
        }
        support::assert_covers_registry();
        for_each_puzzle(&mut Names);
    }

    /// HugeScrambleTest.testClockPuzzle: solveIn(3) on "ALL2+ y2 ALL1-"
    /// ("This scramble is breaking the solveIn method...") must not fail;
    /// upstream prints the solution or "No solution".
    #[test]
    fn test_clock_puzzle() {
        let clock = tnoodle::puzzle::ClockPuzzle;
        let state = ClockState::solved()
            .apply_algorithm("ALL2+ y2 ALL1-")
            .unwrap();
        match clock.solve_in(&state, 3).unwrap() {
            None => println!("No solution"),
            Some(solution) => {
                println!("{solution}");
                assert!(state.apply_algorithm(&solution).unwrap().is_solved());
            }
        }
    }

    /// HugeScrambleTest.testCubePuzzle: runs the three tests below.
    #[test]
    fn test_cube_puzzle() {
        test_cube_normalization();
        test_twos_converter();
        test_twos_solver();
    }

    /// HugeScrambleTest.testCubeNormalization
    #[test]
    fn test_cube_normalization() {
        let solved = CubeState::solved(4);
        let state = solved.apply_algorithm("Rw Lw'").unwrap();
        let normalized_state = state.normalized();
        let normalized_solved_state = solved.normalized();
        assert_eq!(normalized_state, normalized_solved_state);
        assert_eq!(
            normalized_state.java_hash_code(),
            normalized_solved_state.java_hash_code()
        );

        let mut state = solved.apply_algorithm("Uw Dw'").unwrap();
        assert_eq!(state.normalized(), normalized_solved_state);

        let threes = CubeState::solved(3);
        let b_done = threes.apply("B").unwrap();
        let fw_done = threes.apply("Fw").unwrap();
        assert!(b_done.equals_normalized(&fw_done));

        let mut ab3 = AlgorithmBuilder::new(MergingMode::CanonicalizeMoves, threes);
        let alg = "D2 U' L2 B2 F2 D B2 U' B2 F D' F U' R F2 L2 D' B D F'";
        ab3.append_algorithm(alg).unwrap();
        assert_eq!(ab3.to_string(), alg);

        // Upstream continues the random walk from the 4x4 "Uw Dw'" state.
        let mut r = JdkRandom::new(0xc0be);
        for _ in 0..100 {
            state = choose(
                &mut r,
                state.successors_by_name().into_iter().map(|(_, s)| s),
            )
            .unwrap();
            let normalized_state = state.normalized();
            let rotated_state = state.apply_algorithm("Uw Dw'").unwrap().normalized();
            assert_eq!(normalized_state, rotated_state);
        }
    }

    /// HugeScrambleTest.testAlgorithmBuilder
    #[test]
    fn test_algorithm_builder() {
        let mut ab4 = AlgorithmBuilder::new(MergingMode::CanonicalizeMoves, CubeState::solved(4));
        let og_alg = "Rw Lw";
        ab4.append_algorithm(og_alg).unwrap();
        let shortened_alg = ab4.to_string();
        println!("{og_alg} -> {shortened_alg}");
        assert_eq!(split_algorithm(&shortened_alg).len(), 1);

        let mut ab_sq1 =
            AlgorithmBuilder::new(MergingMode::CanonicalizeMoves, SquareOneState::solved());
        ab_sq1.append_algorithm("(1,0) (0,1)").unwrap();
        assert_eq!(ab_sq1.to_string(), "(1,1)");

        let mut ab_sq1 =
            AlgorithmBuilder::new(MergingMode::CanonicalizeMoves, SquareOneState::solved());
        ab_sq1.append_algorithm("(0,1) (1,1)").unwrap();
        assert_eq!(ab_sq1.to_string(), "(1,2)");

        let mut ab5 = AlgorithmBuilder::new(MergingMode::NoMerging, CubeState::solved(5));
        let alg = "U R 4Rw'";
        ab5.append_algorithm(alg).unwrap();
        assert_eq!(alg, ab5.to_string());
    }

    /// HugeScrambleTest.testTwosConverter
    #[test]
    fn test_twos_converter() {
        let t = two_by_two_solver::tables();
        const MOVE_R: usize = 3;
        let mut orient = t.move_orient[0][MOVE_R] as usize;
        let mut permute = t.move_perm[0][MOVE_R] as usize;

        let state = CubeState::solved(2).apply("R").unwrap();
        let two_by_two_state = state.to_two_by_two_state();
        assert_eq!(two_by_two_state.orientation, orient);
        assert_eq!(two_by_two_state.permutation, permute);

        assert_eq!(
            TwoByTwoSolver
                .solve_in(two_by_two_state, 1)
                .unwrap()
                .as_deref(),
            Some("R'")
        );

        const MOVE_R_PRIME: usize = 5;
        orient = t.move_orient[orient][MOVE_R_PRIME] as usize;
        permute = t.move_perm[permute][MOVE_R_PRIME] as usize;
        assert_eq!(orient, 0);
        assert_eq!(permute, 0);
    }

    /// HugeScrambleTest.testTwosSolver (`new CubePuzzle(2)`: the generic
    /// cube solver, not TwoByTwoSolver).
    #[test]
    fn test_twos_solver() {
        let twos = CubePuzzle::new(2);
        let state = twos.solved_state();
        assert_eq!(twos.solve_in(&state, 0).unwrap().as_deref(), Some(""));
        let state = state.apply_algorithm("R2 B2 F2").unwrap();
        let solution = twos.solve_in(&state, 1).unwrap().expect("solution");
        assert!(state.apply_algorithm(&solution).unwrap().is_solved());
    }

    /// HugeScrambleTest.testPyraConverter: 1000 random 20-move walks; the
    /// sticker state converts to the same coordinates the solver tables reach.
    #[test]
    fn test_pyra_converter() {
        const SCRAMBLE_COUNT: usize = 1000;
        const SCRAMBLE_LENGTH: usize = 20;
        let move_to_string = pyraminx_solver::MOVE_TO_STRING;
        let t = pyraminx_solver::tables();

        let sstate = PyraminxState::solved().to_solver_state();
        assert_eq!(sstate.edge_perm, 0);
        assert_eq!(sstate.edge_orient, 0);
        assert_eq!(sstate.corner_orient, 0);
        assert_eq!(sstate.tips, 0);

        let mut r = JdkRandom::new(0x9e7a);
        for _ in 0..SCRAMBLE_COUNT {
            let (mut edge_perm, mut edge_orient, mut corner_orient) = (0usize, 0usize, 0usize);
            let mut state = PyraminxState::solved();
            for _ in 0..SCRAMBLE_LENGTH {
                let m = r.next_int_bound(move_to_string.len() as i32) as usize;
                edge_perm = t.move_edge_perm[edge_perm][m] as usize;
                edge_orient = t.move_edge_orient[edge_orient][m] as usize;
                corner_orient = t.move_corner_orient[corner_orient][m] as usize;
                state = state.apply(move_to_string[m]).unwrap();
            }
            let sstate = state.to_solver_state();
            assert_eq!(sstate.edge_perm, edge_perm);
            assert_eq!(sstate.edge_orient, edge_orient);
            assert_eq!(sstate.corner_orient, corner_orient);
        }
    }

    /// HugeScrambleTest.testMega: whole-puzzle spins normalize to solved.
    #[test]
    fn test_mega() {
        let solved = MegaminxState::solved();
        let spin_l = "R++ L2'";
        let spin_u = "D++ U2'";
        let mut state = solved.clone();
        for alg in [spin_l, spin_u, spin_u, spin_l, spin_l, spin_l, spin_u] {
            state = state.apply_algorithm(alg).unwrap();
        }
        assert!(state.equals_normalized(&solved));
    }

    /// HugeScrambleTest.benchmarking: 100 random-state min2phase solves
    /// (max 21 moves, probe limit 5000), then 100 WCA scrambles per puzzle,
    /// none solvable in <= 1 move. Timing-only upstream (logged, no limit).
    #[test]
    #[ignore = "benchmark (~7 min in release); run with --ignored --nocapture"]
    fn benchmarking() {
        const THREE_BY_THREE_SCRAMBLE_COUNT: usize = 100;
        let mut r = Sha1Prng::seeded(b"huge-scramble-benchmarking");
        min2phase::init();
        let start = std::time::Instant::now();
        for _ in 0..THREE_BY_THREE_SCRAMBLE_COUNT {
            let cube = min2phase::tools::random_cube(&mut r);
            let (solution, _) =
                min2phase::solution(&cube, 21, 5 * 1000, 0, min2phase::INVERSE_SOLUTION);
            assert!(!solution.starts_with("Error"), "{cube}: {solution}");
        }
        println!(
            "min2phase: {THREE_BY_THREE_SCRAMBLE_COUNT} random cubes in {:?}",
            start.elapsed()
        );

        struct Bench(Sha1Prng);
        impl Visit for Bench {
            fn visit<P: Puzzle + Send + Sync + 'static>(&mut self, key: &str, make: fn() -> P) {
                const SCRAMBLE_COUNT: usize = 100;
                let scrambler = make();
                let solved = scrambler.solved_state();
                let start = std::time::Instant::now();
                for _ in 0..SCRAMBLE_COUNT {
                    let scramble = Puzzle::generate_wca_scramble(
                        &scrambler,
                        &mut self.0,
                        &ScrambleOptions::default(),
                    )
                    .unwrap();
                    let state = solved.apply_algorithm(&scramble).unwrap();
                    assert_eq!(scrambler.solve_in(&state, 1).unwrap(), None, "{key}");
                }
                println!(
                    "{key}: {SCRAMBLE_COUNT} scrambles, none within 1 move, {:?}",
                    start.elapsed()
                );
            }
        }
        for_each_puzzle(&mut Bench(r));
    }
}

/// puzzle/NoInspectionThreeByThreeTest.java
mod no_inspection_three_by_three_test {
    use super::*;

    /// NoInspectionThreeByThreeTest.testSolveIn (a helper upstream, not a
    /// `@Test`): a solution of `scramble` must not start on the restricted
    /// axis (the face or its opposite).
    fn test_solve_in(scramble: &str, axis_restriction: &str) {
        let solved = NoInspectionThreeByThreeCubePuzzle.solved_state();
        let u = solved.apply(scramble).unwrap();
        let solution = ThreeByThreeCubePuzzle
            .solve_in_with(&u, 20, Some(axis_restriction), None, false)
            .unwrap()
            .unwrap();
        println!("Solution to {scramble} (restriction {axis_restriction}): {solution}");
        assert!(!solution.starts_with(axis_restriction), "{solution}");
        assert!(
            !solution.starts_with(opposite(axis_restriction)),
            "{solution}"
        );
        assert!(u.apply_algorithm(&solution).unwrap().is_solved());
    }

    /// NoInspectionThreeByThreeTest.testSomething
    #[test]
    fn test_something() {
        let mut canonical_moves: Vec<String> = TwoByTwoCubePuzzle
            .solved_state()
            .canonical_moves_by_state()
            .into_iter()
            .map(|(_, m)| m)
            .collect();
        canonical_moves.sort();
        let modifiers = ["", "'", "2"];
        let mut desired: Vec<String> = "RUF"
            .chars()
            .flat_map(|f| modifiers.map(|d| format!("{f}{d}")))
            .collect();
        desired.sort();
        assert_eq!(canonical_moves, desired);

        for p in modifiers {
            for face in ["U", "R", "F", "D", "L", "B"] {
                for axis_restriction in [face, opposite(face)] {
                    test_solve_in(&format!("{axis_restriction}{p}"), axis_restriction);
                }
            }
        }

        let threes = ThreeByThreeCubePuzzle;
        let solved = threes.solved_state();
        let scrambled = solved.apply_algorithm("L' R2 U D2 L2").unwrap();
        let solution = threes
            .solve_in_with(&scrambled, 20, Some("L"), None, false)
            .unwrap()
            .unwrap();
        assert!(!solution.starts_with('L'));
        assert!(scrambled.apply_algorithm(&solution).unwrap().is_solved());

        // min2phase can look at the inverse of a given cube and try to solve
        // it. This can screw up restricting the first turn; this scramble
        // and restriction tickled that behavior originally.
        let scrambled = solved
            .apply_algorithm("F D B L' U L' F D' L2 D L' B2 D F2 U B2 R2 U D2 L2")
            .unwrap();
        let solution = threes
            .solve_in_with(&scrambled, 20, Some("L"), None, false)
            .unwrap()
            .unwrap();
        assert!(!solution.starts_with('L'));
        assert!(!solution.starts_with('R'));
        assert!(scrambled.apply_algorithm(&solution).unwrap().is_solved());

        let ni = NoInspectionThreeByThreeCubePuzzle;
        let mut r = Sha1Prng::seeded(b"333ni-test");
        for _ in 0..10 {
            let scramble =
                Puzzle::generate_wca_scramble(&ni, &mut r, &ScrambleOptions::default()).unwrap();
            println!("{scramble}");
            solved.apply_algorithm(&scramble).unwrap();
        }
    }
}

/// puzzle/NoInspectionFiveByFiveTest.java
mod no_inspection_five_by_five_test {
    use super::*;

    /// NoInspectionFiveByFiveTest.testSomething
    #[test]
    fn test_something() {
        let fives = NoInspectionFiveByFiveCubePuzzle::new();
        let dummy_move = CubeMove::new(Face::U, 1, 3);
        let reorient = [dummy_move];
        assert_eq!(reorient[0].name(5).as_deref(), Some("4Uw"));

        let reoriented = |alg: &str| {
            let mut ab = AlgorithmBuilder::new(MergingMode::NoMerging, fives.solved_state());
            ab.append_algorithm(alg).unwrap();
            let psag1 = ab.get_state_and_generator();
            apply_orientation(5, &reorient, psag1, true)
                .unwrap()
                .generator
        };
        // The scramble (F R) and the reorient (4Uw) don't conflict.
        assert_eq!(reoriented("F R"), "F R 4Uw");
        // The scramble (F D) and the reorient (4Uw) are redundant: the
        // problematic D turn is removed.
        assert_eq!(reoriented("F D"), "F 4Uw");
        // The D turns of (D U D U) are removed.
        assert_eq!(reoriented("D U D U"), "U U 4Uw");
    }
}

/// puzzle/SquareOnePuzzleTest.java (also ported earlier in puzzle_sq1.rs as
/// `merging_mode` / `slashability_solutions`).
mod square_one_puzzle_test {
    use super::*;

    /// SquareOnePuzzleTest.testMergingMode
    #[test]
    fn test_merging_mode() {
        let sq1 = SquareOnePuzzle;
        let mut ab = AlgorithmBuilder::new(MergingMode::CanonicalizeMoves, sq1.solved_state());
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
        assert_eq!(sq1.solve_in(&state, 1).unwrap().as_deref(), Some("(-3,1)"));
        assert_eq!(sq1.solve_in(&state, 2).unwrap().as_deref(), Some("(-3,1)"));
    }

    /// SquareOnePuzzleTest.solveScrambleStringIn (helper).
    fn solve_scramble_string_in(scramble: &str, n: i32) -> Option<String> {
        let sq1 = SquareOnePuzzle;
        let mut ab = AlgorithmBuilder::new(MergingMode::CanonicalizeMoves, sq1.solved_state());
        ab.append_algorithm(scramble).unwrap();
        sq1.solve_in(ab.get_state(), n).unwrap()
    }

    /// SquareOnePuzzleTest.testSlashabilitySolutions
    #[test]
    fn test_slashability_solutions() {
        // slashability is (-1,0) which then cancels into (-3,0)
        assert!(solve_scramble_string_in("(3,0) / (4,0)", 3).is_some());
        // slashability is (-1, 0) which trivially doesn't cancel the / move
        assert!(solve_scramble_string_in("(3,0) / (1,0)", 3).is_some());
    }
}

/// puzzle/ThreeByThreeCubeFewestMovesTest.java
mod three_by_three_cube_fewest_moves_test {
    use super::*;

    /// ThreeByThreeCubeFewestMovesTest.testSolveIn (helper): the solution
    /// may neither start on `first` nor end on `last` axis.
    fn test_solve_in(scramble: &str, first: &str, last: &str) {
        let solved = ThreeByThreeCubeFewestMovesPuzzle.solved_state();
        let u = solved.apply(scramble).unwrap();
        let solution = ThreeByThreeCubePuzzle
            .solve_in_with(&u, 20, Some(first), Some(last), false)
            .unwrap()
            .unwrap();
        println!(
            "Solution to {scramble} (solution may not start with {first} axis and may not \
             end with {last} axis): {solution}"
        );
        assert!(u.apply_algorithm(&solution).unwrap().is_solved());
        let moves: Vec<&str> = solution.split(' ').collect();
        let (first_move, last_move) = (moves[0], moves[moves.len() - 1]);
        assert!(!first_move.starts_with(first) && !first_move.starts_with(opposite(first)));
        assert!(!last_move.starts_with(last) && !last_move.starts_with(opposite(last)));
    }

    /// ThreeByThreeCubeFewestMovesTest.testSomething
    #[test]
    fn test_something() {
        let three_fm = ThreeByThreeCubeFewestMovesPuzzle;
        let mut canonical_moves: Vec<String> = three_fm
            .solved_state()
            .canonical_moves_by_state()
            .into_iter()
            .map(|(_, m)| m)
            .collect();
        canonical_moves.sort();
        let modifiers = ["", "'", "2"];
        let mut desired: Vec<String> = "RUFLDB"
            .chars()
            .flat_map(|f| modifiers.map(|d| format!("{f}{d}")))
            .collect();
        desired.sort();
        assert_eq!(canonical_moves, desired);

        for p in modifiers {
            for first in ["U", "R", "F", "D", "L", "B"] {
                for last in ["U", "R", "F", "D", "L", "B"] {
                    test_solve_in(&format!("{first}{p}"), first, last);
                }
            }
        }

        let solved = three_fm.solved_state();
        let scrambled = solved.apply_algorithm("L' R2 U D2 L2").unwrap();
        let solution = ThreeByThreeCubePuzzle
            .solve_in_with(&scrambled, 20, Some("L"), Some("L"), false)
            .unwrap()
            .unwrap();
        assert!(scrambled.apply_algorithm(&solution).unwrap().is_solved());
        let moves: Vec<&str> = solution.split(' ').collect();
        assert!(!moves[0].starts_with('L'));
        assert!(!moves[moves.len() - 1].starts_with('L'));

        let mut r = Sha1Prng::seeded(b"333fm-test");
        for _ in 0..10 {
            let uncancelled_scramble =
                Puzzle::generate_wca_scramble(&three_fm, &mut r, &ScrambleOptions::default())
                    .unwrap();
            let mut ab =
                AlgorithmBuilder::new(MergingMode::CanonicalizeMoves, three_fm.solved_state());
            ab.append_algorithm(&uncancelled_scramble).unwrap();
            let scramble = ab.get_state_and_generator().generator;
            assert_eq!(scramble.len(), uncancelled_scramble.len());
            println!(
                "{} move 333fm scramble: {scramble}",
                scramble.split(' ').count()
            );
            assert!(scramble.starts_with("R' U' F"));
            assert!(scramble.ends_with("R' U' F"));
        }
    }
}
