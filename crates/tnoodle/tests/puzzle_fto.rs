//! FTO: deterministic and upstream fixtures exact (no timing in fto3phase).
mod common;
use common::FixtureSet;
use tnoodle::{
    fto3phase::{self, FtoCubie, Search},
    puzzle::{FaceTurningOctahedronPuzzle, FaceTurningOctahedronState},
    registry,
    rng::JdkRandom,
    scrambles::{Puzzle, PuzzleState},
};

/// Fixtures are generated in one JVM per file (seeds, then batch); replay the
/// same order on one puzzle instance.
#[test]
fn fixtures_exact() {
    let start = std::time::Instant::now();
    fto3phase::tables();
    eprintln!("fto3phase tables built in {:?}", start.elapsed());
    let puzzle = registry::get("fto").unwrap();
    for set in [FixtureSet::Deterministic, FixtureSet::Upstream] {
        let fixture = common::load("fto", set);
        assert_eq!(fixture.registry, "FTO");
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
            "fto {}: {}/{} exact",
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
    let puzzle = registry::get("fto").unwrap();
    common::assert_puzzle("fto", puzzle.as_ref(), |a, b| assert_eq!(a, b));
}

#[test]
fn cubie_moves_and_packing() {
    let solved = FtoCubie::new();
    for mv in 0..16 {
        let mut f = solved;
        f.turn(mv);
        assert_ne!(f, solved, "move {mv}");
        f.turn(mv ^ 1);
        assert_eq!(f, solved, "move {mv} then inverse");
        let mut g = solved;
        for _ in 0..3 {
            g.turn(mv);
        }
        assert_eq!(g, solved, "move {mv} has order 3");
    }
    let mut r = JdkRandom::new(42);
    for _ in 0..50 {
        let f = FtoCubie::random_cube(&mut r);
        let mut g = FtoCubie::new();
        g.set_all_edges(f.pack_all_edges());
        assert_eq!(g.edges(), f.edges());
        g.set_all_triangles(f.pack_all_triangles(0), 0);
        g.set_all_triangles(f.pack_all_triangles(1), 1);
        assert_eq!(g.triangles_ufbrbl(), f.triangles_ufbrbl());
        assert_eq!(g.triangles_rlbd(), f.triangles_rlbd());
        g.g3_set_corners(f.g3_pack_corners());
        assert_eq!(g, f);
    }
}

#[test]
fn tables_shape() {
    let t = fto3phase::tables();
    assert_eq!(t.g1_prun.len(), 440 * 220);
    assert_eq!(t.g2_txe_prun.len(), 6720 * 1680);
    assert_eq!(t.g2_triple_prun.len(), 35200);
    assert_eq!(t.g3_corner_prun.len(), 11520);
    assert!(t.g1_prun.iter().all(|&p| p >= 0));
    assert!(t.g3_corner_prun.iter().all(|&p| p >= 0));
    assert_eq!(
        t.g1_prun(
            FtoCubie::new().g1_pack_edges(),
            FtoCubie::new().g1_pack_triangles()
        ),
        0
    );
}

#[test]
fn random_states_solve() {
    let mut r = JdkRandom::new(7);
    for _ in 0..5 {
        let cube = FtoCubie::random_cube(&mut r);
        let scramble = Search::new().solution(&cube).unwrap();
        assert!(fto3phase::validate_solution(&scramble, &cube));
        // The puzzle's sticker model agrees with the cubie model on the inverse.
        let state = FaceTurningOctahedronState::solved()
            .apply_algorithm(&scramble)
            .unwrap();
        let inverse: Vec<String> = scramble
            .split(' ')
            .rev()
            .map(|m| match m.strip_suffix('\'') {
                Some(base) => base.to_string(),
                None => format!("{m}'"),
            })
            .collect();
        assert!(state
            .apply_algorithm(&inverse.join(" "))
            .unwrap()
            .is_solved());
    }
}

#[test]
fn puzzle_basics() {
    let p = FaceTurningOctahedronPuzzle;
    assert_eq!(Puzzle::short_name(&p), "fto");
    assert_eq!(Puzzle::long_name(&p), "Face Turning Octahedron");
    assert_eq!(p.wca_min_scramble_distance(), 2);
    let solved = FaceTurningOctahedronState::solved();
    let successors = solved.successors_by_name();
    assert_eq!(successors.len(), 16);
    for (m, s) in &successors {
        assert_eq!(&solved.apply(m).unwrap(), s);
        assert!(!s.is_solved());
        let back = s.apply(m).unwrap().apply(m).unwrap();
        assert!(back.is_solved(), "{m} has order 3");
    }
    assert!(solved.apply("X").is_err());
    assert!(solved.apply("U2").is_err());
    let expected = (0..8).fold(1i32, |h, face| {
        let row = (0..9).fold(1i32, |rh, _| rh.wrapping_mul(31).wrapping_add(face));
        h.wrapping_mul(31).wrapping_add(row)
    });
    assert_eq!(solved.java_hash_code(), expected);
}
