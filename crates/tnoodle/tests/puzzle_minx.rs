//! Megaminx: both fixture sets exact (multi-line scrambles).
mod common;
use tnoodle::{
    puzzle::{MegaminxFace, MegaminxPuzzle, MegaminxState},
    registry,
    scrambles::{Puzzle, PuzzleState},
};

fn solved() -> MegaminxState {
    MegaminxState::solved()
}

#[test]
fn both_sets_exact() {
    let puzzle = registry::get("minx").unwrap();
    common::assert_puzzle("minx", puzzle.as_ref(), |_, _| unreachable!());
    for set in [
        common::FixtureSet::Deterministic,
        common::FixtureSet::Upstream,
    ] {
        let f = common::load("minx", set);
        let n = f.seeded.len() + f.batch.scrambles.len();
        eprintln!("minx: {n}/{n} exact");
    }
}

#[test]
fn scramble_shape() {
    let f = common::load("minx", common::FixtureSet::Deterministic);
    let s = &f.seeded[0].scramble;
    let lines: Vec<&str> = s.split('\n').collect();
    assert_eq!(lines.len(), 7);
    for line in lines {
        let tokens: Vec<&str> = line.split(' ').collect();
        assert_eq!(tokens.len(), 11);
        // Final U direction follows the last D move.
        assert_eq!(tokens[10] == "U'", tokens[9] == "D--", "{line}");
    }
}

#[test]
fn moves_have_order_five() {
    let names: Vec<String> = solved()
        .successors_by_name()
        .into_iter()
        .map(|(m, _)| m)
        .collect();
    assert_eq!(names.len(), 56);
    assert_eq!(&names[..4], ["U", "U2", "U2'", "U'"]);
    assert_eq!(
        &names[48..],
        ["R+", "R++", "R--", "R-", "D+", "D++", "D--", "D-"]
    );
    // A scrambled base state, so a move that only permutes equal stickers cannot pass by accident.
    let base = solved()
        .apply_algorithm("R++ D-- R-- D++ U BL2 DBR' F")
        .unwrap();
    for m in &names {
        let mut s = base.clone();
        for i in 0..5 {
            s = s.apply(m).unwrap();
            if i < 4 {
                assert_ne!(s, base, "{m} x{}", i + 1);
            }
        }
        assert_eq!(s, base, "{m} x5");
    }
    // Inverse pairs.
    for (a, b) in [("R++", "R--"), ("D+", "D-"), ("U", "U'"), ("DL2", "DL2'")] {
        assert_eq!(base.apply(a).unwrap().apply(b).unwrap(), base);
    }
}

#[test]
fn spins_normalize_to_solved() {
    // spinMinx(face, 1) = face turn + opposite big turn the other way: a rotation.
    let s = solved().apply("U").unwrap().apply("D-").unwrap();
    assert!(!s.is_normalized());
    assert!(s.is_solved());
    // L (a face of the DBR axis) + R- (big DBR) rotates the puzzle.
    let rotated = solved().apply("L").unwrap().apply("R-").unwrap();
    assert_ne!(rotated, solved());
    assert!(!rotated.is_normalized());
    assert!(rotated.is_solved());
    assert_eq!(rotated.normalized(), solved());
    // A rotated scrambled state normalises to the unrotated one.
    let scrambled = solved().apply_algorithm("U F2 DBL' R BR2").unwrap();
    let rotated = scrambled.apply("L").unwrap().apply("R-").unwrap();
    assert!(scrambled.is_normalized());
    assert!(rotated.equals_normalized(&scrambled));
    assert!(!solved().apply("R++").unwrap().is_solved());
}

#[test]
fn puzzle_basics() {
    let p = MegaminxPuzzle;
    assert_eq!(Puzzle::short_name(&p), "minx");
    assert_eq!(Puzzle::long_name(&p), "Megaminx");
    assert_eq!(p.random_move_count(), 77);
    assert_eq!(p.wca_min_scramble_distance(), 2);
    assert_eq!(MegaminxFace::F.opposite_face(), MegaminxFace::B);
    assert_eq!(MegaminxFace::L.opposite_face(), MegaminxFace::DBR);
    assert_eq!(p.solve_in(&solved(), 0).unwrap(), Some(String::new()));
    let one = solved().apply("R++").unwrap();
    assert_eq!(p.solve_in(&one, 0).unwrap(), None);
    assert!(p.solve_in(&one, 1).unwrap().is_some());
    let two = solved().apply_algorithm("R++ D++").unwrap();
    assert_eq!(p.solve_in(&two, 1).unwrap(), None);
    let names: Vec<String> = solved()
        .scramble_successors()
        .into_iter()
        .map(|(m, _)| m)
        .collect();
    assert_eq!(names.len(), 8);
    let row = |v: i32| (0..11).fold(1i32, |h, _| h.wrapping_mul(31).wrapping_add(v));
    let expected = (0..12).fold(1i32, |h, f| h.wrapping_mul(31).wrapping_add(row(f)));
    assert_eq!(solved().java_hash_code(), expected);
}

#[test]
fn pochmann_scrambled_state_normalizes() {
    // Big turns move centers; normalisation brings U and F centers home.
    let s = solved().apply_algorithm("R++ D-- R-- D++ U").unwrap();
    assert!(!s.is_normalized());
    let n = s.normalized();
    assert!(n.is_normalized());
    assert!(n.equals_normalized(&s));
    assert!(!s.is_solved());
}
