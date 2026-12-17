//! Ports of tnoodle-lib's `scrambleanalysis` JUnit tests (v0.20.1), plus
//! checks of the commons-math3 port and the full statistical runs.
//! Needs the `analysis` feature:
//!
//! ```sh
//! scripts/sb cargo test -p tnoodle --features analysis --test junit_scrambleanalysis
//! # the statistical runs over thousands of 3x3x3 scrambles (ignored by default):
//! scripts/sb cargo test -p tnoodle --release --features analysis -- --ignored
//! ```
use tnoodle::{
    analysis::{
        cube_helper, cube_test,
        scramble_provider::{self, convert_to_cube_states},
        statistics::{distribution, inference},
        utils::{math_utils, string_utils},
        AnalysisError,
    },
    puzzle::{CubePuzzle, CubeState, ThreeByThreeCubePuzzle},
    scrambles::{DynPuzzle, PuzzleState, ScrambleOptions},
};

fn representation(scramble: &str) -> String {
    CubeState::solved(3)
        .apply_algorithm(scramble)
        .unwrap()
        .to_face_cube()
}

/// ScrambleProviderTest.java
mod scramble_provider_test {
    use super::*;

    /// ScrambleProviderTest.test ("Ew, not null tests."): two unseeded WCA
    /// 3x3x3 scrambles.
    #[test]
    fn test() {
        let scrambles = scramble_provider::generate_default_wca_scrambles(2).unwrap();
        assert_eq!(scrambles.len(), 2);
        assert!(scrambles.iter().all(|s| !s.is_empty()));
        // Every scramble is a valid 3x3x3 algorithm.
        assert_eq!(convert_to_cube_states(&scrambles).unwrap().len(), 2);
    }

    /// Rust addition: getScrambles reads trimmed, non-empty lines.
    #[test]
    fn get_scrambles_reads_trimmed_lines() {
        let dir = std::env::temp_dir().join(format!("tnoodle-analysis-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("scrambles.txt");
        std::fs::write(&file, "  R U F \n\n\tD2 L'\r\n   \n").unwrap();
        let scrambles = scramble_provider::get_scrambles(&file).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(scrambles, ["R U F", "D2 L'"]);
        assert!(scramble_provider::get_scrambles(dir.join("missing")).is_err());
    }
}

/// CubeTestTest.java
mod cube_test_test {
    use super::*;

    /// CubeTestTest.test: 20000 random-move (not random-state) 3x3x3
    /// scrambles must fail `testScrambles`. Upstream notes a very slim
    /// chance of a false positive; with a fixed seed here the outcome is
    /// reproducible. (`new CubePuzzle(3).generateScramble()` with a seeded
    /// SHA1PRNG instead of SecureRandom.)
    #[test]
    fn test() {
        let n = 20000;
        let random_move_three_by_three = CubePuzzle::new(3);
        let scrambles = random_move_three_by_three
            .generate_seeded_scrambles("scrambleanalysis-random-moves", n)
            .unwrap();
        let representations = convert_to_cube_states(&scrambles).unwrap();
        assert!(!cube_test::test_scrambles(&representations).unwrap());
    }

    /// Rust addition: the sample-size and size checks.
    #[test]
    fn rejects_small_or_non_3x3_samples() {
        let few = vec![CubeState::solved(3); 6143];
        assert!(matches!(
            cube_test::test_scrambles(&few),
            Err(AnalysisError::IllegalArgument(_))
        ));
        let fours = vec![CubeState::solved(4); 6144];
        assert!(matches!(
            cube_test::test_scrambles(&fours),
            Err(AnalysisError::IllegalArgument(_))
        ));
    }
}

/// CubeHelperTest.java
mod cube_helper_test {
    use super::*;

    /// CubeHelperTest.orientationTest: misoriented edges are even and the
    /// corner orientation sum is a multiple of 3 (upstream: n = 1 SecureRandom
    /// scramble; here 20 seeded, deterministic-mode scrambles).
    #[test]
    fn orientation_test() {
        let opts = ScrambleOptions {
            deterministic: true,
        };
        let scrambles = ThreeByThreeCubePuzzle
            .generate_seeded_scrambles_with("cube-helper-orientation", 20, &opts)
            .unwrap();
        for scramble in scrambles {
            let representation = representation(&scramble);
            let misoriented_edges = cube_helper::count_misoriented_edges(&representation).unwrap();
            let corner_sum = cube_helper::corner_orientation_sum(&representation).unwrap();
            // Upstream logs hasParity too; it must at least not fail.
            cube_helper::has_parity(&representation).unwrap();
            assert_eq!(misoriented_edges % 2, 0, "{scramble}");
            assert_eq!(corner_sum % 3, 0, "{scramble}");
        }
    }

    /// CubeHelperTest.hasParityTest
    #[test]
    fn has_parity_test() {
        assert!(cube_helper::has_parity(&representation("U")).unwrap());
        assert!(cube_helper::has_parity(&representation("U'")).unwrap());
        assert!(!cube_helper::has_parity(&representation("U2")).unwrap());
        let y_perm = "F R U' R' U' R U R' F' R U R' U' R' F R F'";
        assert!(cube_helper::has_parity(&representation(y_perm)).unwrap());
        let u_perm = "R2 U' R' U' R U R U R U' R";
        assert!(!cube_helper::has_parity(&representation(u_perm)).unwrap());
        // Rust addition: Java's RuntimeException for an invalid cube.
        // Twist the URF corner in place (stickers U9, R1, F3): error -5.
        let mut twisted = representation("").into_bytes();
        let (u, r, f) = (twisted[8], twisted[9], twisted[20]);
        (twisted[8], twisted[9], twisted[20]) = (r, f, u);
        assert!(matches!(
            cube_helper::has_parity(std::str::from_utf8(&twisted).unwrap()),
            Err(AnalysisError::Min2phase(-5))
        ));
    }

    /// CubeHelperTest.countMisorientedEdgesTest
    #[test]
    fn count_misoriented_edges_test() {
        let solved = CubeState::solved(3);
        let state1 = solved.apply_algorithm("F").unwrap();
        let state2 = solved.apply_algorithm("F' B").unwrap();
        let state3 = solved.apply_algorithm("F U F").unwrap();
        let result1 = cube_helper::count_misoriented_edges(&state1.to_face_cube()).unwrap();
        let result2 = cube_helper::count_misoriented_edges(&state2.to_face_cube()).unwrap();
        let result3 = cube_helper::count_misoriented_edges(&state3.to_face_cube()).unwrap();
        assert_eq!(result1, 4);
        assert_eq!(result2, 8);
        assert_eq!(result3, 2);
        for (state, result) in [(&state1, result1), (&state2, result2), (&state3, result3)] {
            assert_eq!(
                cube_helper::count_misoriented_edges_of_state(state).unwrap(),
                result
            );
        }
    }

    /// CubeHelperTest.isOrientedEdgeTest
    #[test]
    fn is_oriented_edge_test() {
        let representation = representation("F B'");
        for i in [1, 2, 5, 6] {
            assert!(
                cube_helper::is_oriented_edge(&representation, i).unwrap(),
                "{i}"
            );
        }
        for i in [0, 3, 4, 7, 8, 9, 10, 11] {
            assert!(
                !cube_helper::is_oriented_edge(&representation, i).unwrap(),
                "{i}"
            );
        }
    }

    /// CubeHelperTest.getFinalPositionTest
    #[test]
    fn get_final_position_test() {
        let representation1 = representation("U2");
        let representation2 = representation("R U R' U R U2 R'");
        assert_eq!(
            cube_helper::get_final_position_of_edge(&representation1, 0).unwrap(),
            3
        );
        assert_eq!(
            cube_helper::get_final_position_of_edge(&representation2, 0).unwrap(),
            1
        );
        assert_eq!(
            cube_helper::get_final_position_of_corner(&representation1, 0).unwrap(),
            3
        );
        assert_eq!(
            cube_helper::get_final_position_of_corner(&representation2, 0).unwrap(),
            3
        );
        assert_eq!(
            cube_helper::get_final_position_of_corner(&representation("R"), 1).unwrap(),
            7
        );
        assert_eq!(
            cube_helper::get_final_position_of_corner(&representation("R'"), 1).unwrap(),
            3
        );
    }

    /// Rust addition: the documented examples, index tables, argument checks
    /// and the solved cube.
    #[test]
    fn helper_examples_and_errors() {
        // Javadoc: after U, UB (0) is at UR (2); after F, UF (3) is at FR (9 in
        // this order; the javadoc's "5" counts stickers of the representation).
        assert_eq!(
            cube_helper::get_final_position_of_edge(&representation("U"), 0).unwrap(),
            2
        );
        assert_eq!(
            cube_helper::get_final_position_of_edge(&representation("F"), 3).unwrap(),
            9
        );
        let solved = representation("");
        for i in 0..12 {
            assert!(cube_helper::is_oriented_edge(&solved, i).unwrap());
            assert_eq!(
                cube_helper::get_final_position_of_edge(&solved, i).unwrap(),
                i
            );
        }
        for i in 0..8 {
            assert_eq!(
                cube_helper::get_corner_orientation_number(&solved, i).unwrap(),
                0
            );
            assert_eq!(
                cube_helper::get_final_position_of_corner(&solved, i).unwrap(),
                i
            );
        }
        assert_eq!(cube_helper::count_misoriented_edges(&solved).unwrap(), 0);
        assert_eq!(cube_helper::corner_orientation_sum(&solved).unwrap(), 0);
        assert!(!cube_helper::has_parity(&solved).unwrap());
        // R twists four corners: sum 1 + 2 + 1 + 2 = 6.
        assert_eq!(
            cube_helper::corner_orientation_sum(&representation("R")).unwrap(),
            6
        );
        assert_eq!(cube_helper::get_edges_index()[11], 50);
        assert_eq!(cube_helper::get_attached_edges_index()[0], 46);
        assert!(matches!(
            cube_helper::get_final_position_of_edge(&solved, 12),
            Err(AnalysisError::IllegalArgument(_))
        ));
        assert!(matches!(
            cube_helper::get_final_position_of_corner(&solved, 8),
            Err(AnalysisError::IllegalArgument(_))
        ));
        assert!(matches!(
            cube_helper::count_misoriented_edges("UUU"),
            Err(AnalysisError::IllegalArgument(_))
        ));
        // An edge whose two stickers are both U/D-free F/B colours.
        let mut bad = solved.into_bytes();
        bad[1] = b'F'; // UB's U sticker
        bad[46] = b'B'; // UB's B sticker
        let bad = String::from_utf8(bad).unwrap();
        assert_eq!(
            cube_helper::is_oriented_edge(&bad, 0),
            Err(AnalysisError::Representation)
        );
    }
}

/// statistics/DistributionTest.java
mod distribution_test {
    use super::*;

    /// DistributionTest.minimumSampleSizeTest
    #[test]
    fn minimum_sample_size_test() {
        assert!(distribution::minimum_sample_size() > 0);
        assert_eq!(distribution::minimum_sample_size(), 6144);
    }

    /// Rust addition: the expected distributions sum to 1 and have the
    /// known values (2^11 = 2048 edge orientations, 3^7 = 2187 corner ones).
    #[test]
    fn expected_distributions() {
        let eo = distribution::expected_edges_orientation_probability();
        assert!((eo.iter().sum::<f64>() - 1.0).abs() < 1e-15);
        assert_eq!(eo[0], 1.0 / 2048.0);
        assert_eq!(eo[6], 1.0 / 2048.0);
        assert_eq!(eo[3], 924.0 / 2048.0);
        let co = distribution::expected_corners_orientation_probability();
        assert!((co.iter().sum::<f64>() - 1.0).abs() < 1e-15);
        assert_eq!(co[0], 1.0 / 2187.0);
        assert_eq!(distribution::expected_edges_final_position(6500), [541; 12]);
        assert_eq!(
            distribution::expected_corners_final_position(6500),
            [812; 8]
        );
    }
}

/// utils/MathUtilsTest.java
mod math_utils_test {
    use super::*;

    /// MathUtilsTest.test
    #[test]
    fn test() {
        assert_eq!(math_utils::n_cp(8, 2), 28);
        // Rust additions.
        assert_eq!(math_utils::n_cp(12, 0), 1);
        assert_eq!(math_utils::n_cp(12, 12), 1);
        assert_eq!(math_utils::n_cp(12, 6), 924);
        assert_eq!(math_utils::n_cp(66, 33), 7219428434016265740);
    }
}

/// utils/StringUtilsTest.java
mod string_utils_test {
    use super::*;

    /// StringUtilsTest.test
    #[test]
    fn test() {
        assert!(string_utils::string_compare_ignoring_order("FRU", "RUF"));
        assert!(string_utils::string_compare_ignoring_order("UBL", "LBU"));
        assert!(string_utils::string_compare_ignoring_order("ABC", "BAC"));
        assert!(!string_utils::string_compare_ignoring_order("FRU", "FRR"));
        assert!(!string_utils::string_compare_ignoring_order("AA", "AAA"));
        assert!(!string_utils::string_compare_ignoring_order("FRU", "fru"));
    }
}

/// Rust additions: the commons-math3 port against closed forms and
/// published values (no commons-math3 jar is available offline).
mod inference_test {
    use super::*;

    #[test]
    fn log_gamma_matches_reference_values() {
        // Python math.lgamma (correctly rounded to ~1 ulp).
        let cases = [
            (0.5, 0.5723649429247004),
            (1.0, 0.0),
            (1.5, -0.12078223763524543),
            (2.5, 0.2846828704729196),
            (3.0, std::f64::consts::LN_2), // ln(2!)
            (5.5, 3.9578139676187165),
            (6.0, 4.787491742782047),
            (10.0, 12.801827480081467),
            (100.5, 361.4355404677776),
            (3250.5, 23031.75232051499),
            (6501.0, 50572.432193325905),
        ];
        for (x, expected) in cases {
            let got = inference::log_gamma(x);
            assert!(
                (got - expected).abs() <= 5e-14 * expected.abs().max(1.0),
                "lgamma({x}) = {got}, expected {expected}"
            );
        }
        assert!(inference::log_gamma(0.0).is_nan());
        assert!(inference::log_gamma(-1.0).is_nan());
    }

    #[test]
    fn chi_squared_cdf_closed_forms_and_tables() {
        // Even degrees of freedom: P = 1 - e^(-x/2) * sum_{i < df/2} (x/2)^i / i!.
        for df in [2u32, 4, 6, 10] {
            for x in [0.1, 1.0, 3.5, 7.0, 12.0, 30.0, 60.0] {
                let h: f64 = x / 2.0;
                let mut term = 1.0;
                let mut sum = 0.0;
                for i in 0..df / 2 {
                    if i > 0 {
                        term *= h / i as f64;
                    }
                    sum += term;
                }
                let expected = 1.0 - (-h).exp() * sum;
                let got = inference::chi_squared_cdf(df as f64, x);
                assert!(
                    (got - expected).abs() < 1e-13,
                    "df {df} x {x}: {got} vs {expected}"
                );
            }
        }
        // Upper 1% critical values (chi2.ppf(0.99, df)), incl. odd df as used
        // by CubeTest (7 edge-orientation bins: df 6; 6 corner bins: df 5;
        // 12 edges: df 11; 8 corners: df 7).
        for (df, critical) in [
            (1.0, 6.634896601021214),
            (5.0, 15.08627246938899),
            (6.0, 16.811893829770927),
            (7.0, 18.475306906582357),
            (11.0, 24.724970311318277),
        ] {
            let p = 1.0 - inference::chi_squared_cdf(df, critical);
            assert!((p - 0.01).abs() < 1e-7, "df {df}: {p}");
        }
        assert_eq!(inference::chi_squared_cdf(3.0, 0.0), 0.0);
    }

    #[test]
    fn chi_square_tests() {
        // Perfect fit: statistic 0, p = 1.
        let expected = [0.25, 0.25, 0.5];
        assert_eq!(
            inference::chi_square(&expected, &[25, 25, 50]).unwrap(),
            0.0
        );
        assert!(!inference::chi_square_test(&expected, &[25, 25, 50], 0.01).unwrap());
        // Rescaled expected counts: (10-25)^2/25 + (40-25)^2/25 + 0 = 18.
        let stat = inference::chi_square(&expected, &[10, 40, 50]).unwrap();
        assert!((stat - 18.0).abs() < 1e-12);
        let p = inference::chi_square_test_p_value(&expected, &[10, 40, 50]).unwrap();
        assert!((p - (-9.0f64).exp()).abs() < 1e-15); // df 2
        assert!(inference::chi_square_test(&expected, &[10, 40, 50], 0.01).unwrap());
        // Data sets: equal totals -> sum (a-b)^2/(a+b) = 100/30 + 100/50.
        let stat = inference::chi_square_data_sets_comparison(&[10, 30], &[20, 20]).unwrap();
        assert!((stat - (100.0 / 30.0 + 2.0)).abs() < 1e-12);
        // Unequal totals: weighted; identical proportions give 0.
        let stat = inference::chi_square_data_sets_comparison(&[10, 30], &[20, 60]).unwrap();
        assert!(stat.abs() < 1e-12);
        assert!(inference::chi_square_data_sets_comparison(&[0, 3], &[0, 4]).is_err());
        assert!(inference::chi_square_test(&expected, &[1, 2], 0.01).is_err());
        assert!(inference::chi_square_test(&expected, &[1, 2, 3], 0.6).is_err());
        assert!(inference::chi_square_test(&[0.0, 1.0], &[1, 2], 0.01).is_err());
    }

    #[test]
    fn binomial_tests() {
        use inference::AlternativeHypothesis::*;
        // n = 10, k = 2: two-sided p = 2 * (1 + 10 + 45) / 1024.
        let p = inference::binomial_test_p_value(10, 2, 0.5, TwoSided).unwrap();
        assert!((p - 112.0 / 1024.0).abs() < 1e-14, "{p}");
        // n = 20, k = 5: 2 * (1 + 20 + 190 + 1140 + 4845 + 15504) / 2^20.
        let p = inference::binomial_test_p_value(20, 5, 0.5, TwoSided).unwrap();
        assert!((p - 43400.0 / 1048576.0).abs() < 1e-14, "{p}");
        assert!(inference::binomial_test(20, 5, 0.5, TwoSided, 0.05).unwrap());
        assert!(!inference::binomial_test(20, 5, 0.5, TwoSided, 0.01).unwrap());
        // Middle value: commons-math3's loop adds the centre twice when
        // k = n/2 and p = 0.5, giving 1 + P(n/2) (> 1); kept as upstream.
        let p = inference::binomial_test_p_value(6500, 3250, 0.5, TwoSided).unwrap();
        let centre = inference::binomial_probability(6500, 0.5, 3250);
        assert!((p - (1.0 + centre)).abs() < 1e-9, "{p}");
        // Exact: C(6500, 3250) / 2^6500 (Python fractions).
        assert!((centre - 0.009896159344369574).abs() < 1e-13, "{centre}");
        // One-sided.
        let p = inference::binomial_test_p_value(20, 5, 0.5, LessThan).unwrap();
        assert!((p - 21700.0 / 1048576.0).abs() < 1e-14);
        let p = inference::binomial_test_p_value(20, 15, 0.5, GreaterThan).unwrap();
        assert!((p - 21700.0 / 1048576.0).abs() < 1e-13);
        // Asymmetric probability: n = 4, p = 0.25, k = 3.
        // P = [81, 108, 54, 12, 1] / 256; two-sided sums P <= P(3): 12 + 1.
        let p = inference::binomial_test_p_value(4, 3, 0.25, TwoSided).unwrap();
        assert!((p - 13.0 / 256.0).abs() < 1e-14, "{p}");
        assert!(inference::binomial_test_p_value(3, 4, 0.5, TwoSided).is_err());
        assert!(inference::binomial_test_p_value(3, 1, 1.5, TwoSided).is_err());
    }
}

/// The statistical runs over random-state scrambles. Ignored by default (a
/// few thousand 3x3x3 scrambles); run with
/// `scripts/sb cargo test -p tnoodle --release --features analysis -- --ignored`.
mod statistical {
    use super::*;

    fn report(scrambles: &[String]) -> cube_test::CubeTestReport {
        let states = convert_to_cube_states(scrambles).unwrap();
        let report = cube_test::test_scrambles_report(&states).unwrap();
        println!("{report}\nMain test passed? {}", report.passed());
        report
    }

    /// App.java's main test with seeded, deterministic-mode generation
    /// (same random states as normal mode would scramble; ~6 ms each instead
    /// of ~200 ms): 6500 random-state 3x3x3 scrambles must pass.
    #[test]
    #[ignore = "6500 3x3x3 scrambles (~1 min); run with --ignored"]
    fn app_main_seeded_deterministic() {
        let opts = ScrambleOptions {
            deterministic: true,
        };
        let scrambles = scramble_provider::generate_seeded_wca_scrambles(
            &ThreeByThreeCubePuzzle,
            "scrambleanalysis-app",
            6500,
            &opts,
        )
        .unwrap();
        assert!(report(&scrambles).passed());
    }

    /// App.java's main test exactly: 6500 unseeded, normal-mode 3x3x3
    /// scrambles (~200 ms each, ~22 min). At alpha = 0.01 over 23 tests a
    /// truly random sample still fails now and then (upstream has the same
    /// property), so a failure here deserves a re-run before a bug hunt.
    #[test]
    #[ignore = "6500 normal-mode 3x3x3 scrambles (~22 min); run with --ignored"]
    fn app_main() {
        let scrambles = scramble_provider::generate_default_wca_scrambles(6500).unwrap();
        assert!(report(&scrambles).passed());
    }
}
