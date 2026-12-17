//! 333mbf: multi-blind attempts built from one 333ni stream (PROGRESS.md A13).
use serde::Deserialize;
use tnoodle::{
    multi_bld::{generate_multi_bld, generate_seeded_multi_bld, MAX_MULTI_CUBES},
    puzzle::CubeState,
    rng::Sha1Prng,
    scrambles::{Error, PuzzleState, ScrambleOptions},
};

#[derive(Deserialize)]
struct Fixture {
    puzzle: String,
    cases: Vec<Case>,
}
#[derive(Deserialize)]
struct Case {
    seed: String,
    attempts: usize,
    cubes: usize,
    scrambles: Vec<String>,
}

fn load(upstream: bool) -> Fixture {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures");
    let root = if upstream {
        root.join("upstream")
    } else {
        root
    };
    let f: Fixture =
        serde_json::from_str(&std::fs::read_to_string(root.join("mbld.json")).unwrap()).unwrap();
    assert_eq!(f.puzzle, "333ni");
    assert!(!f.cases.is_empty());
    f
}

#[test]
fn deterministic_mbld_exact() {
    let opts = ScrambleOptions {
        deterministic: true,
    };
    for (i, case) in load(false).cases.iter().enumerate() {
        let actual =
            generate_seeded_multi_bld(&case.seed, case.attempts, case.cubes, &opts).unwrap();
        assert_eq!(actual, case.scrambles, "case {i} seed {}", case.seed);
        eprintln!(
            "mbld deterministic case {i}: {n}/{n} attempts exact ({} cubes each)",
            case.cubes,
            n = case.attempts
        );
    }
}

#[test]
fn upstream_mbld_same_states() {
    let solved = CubeState::solved(3);
    for (i, case) in load(true).cases.iter().enumerate() {
        let actual =
            generate_seeded_multi_bld(&case.seed, case.attempts, case.cubes, &Default::default())
                .unwrap();
        assert_eq!(actual.len(), case.attempts);
        assert_eq!(case.scrambles.len(), case.attempts);
        let mut cubes = 0;
        for (a, e) in actual.iter().zip(&case.scrambles) {
            let a: Vec<&str> = a.split('\n').collect();
            let e: Vec<&str> = e.split('\n').collect();
            assert_eq!(a.len(), case.cubes);
            assert_eq!(e.len(), case.cubes);
            for (x, y) in a.iter().zip(&e) {
                // CubeState.equals is image equality (rotations included).
                assert_eq!(
                    solved.apply_algorithm(x).unwrap(),
                    solved.apply_algorithm(y).unwrap(),
                    "case {i} seed {}: {x} vs {y}",
                    case.seed
                );
                cubes += 1;
            }
        }
        eprintln!("mbld upstream case {i}: {cubes}/{cubes} cubes same state");
    }
}

#[test]
fn validation() {
    let opts = ScrambleOptions {
        deterministic: true,
    };
    let mut r = Sha1Prng::seeded(b"x");
    for (a, c) in [(0, 1), (1, 0), (1, MAX_MULTI_CUBES + 1), (0, 0)] {
        assert!(
            matches!(
                generate_multi_bld(a, c, &mut r, &opts),
                Err(Error::Invariant(_))
            ),
            "{a} x {c}"
        );
    }
    assert_eq!(MAX_MULTI_CUBES, 180);
}

#[test]
fn attempts_are_chunks_of_one_stream() {
    let opts = ScrambleOptions {
        deterministic: true,
    };
    let one = generate_seeded_multi_bld("chunk", 1, 6, &opts).unwrap();
    let three = generate_seeded_multi_bld("chunk", 3, 2, &opts).unwrap();
    assert_eq!(one[0], three.join("\n"));
    let cubes: Vec<&str> = one[0].split('\n').collect();
    let unique: std::collections::HashSet<_> = cubes.iter().collect();
    assert_eq!(unique.len(), cubes.len());
}
