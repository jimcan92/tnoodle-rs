//! Clock: both fixture sets exact (seeded + batch).
mod common;
use tnoodle::{
    puzzle::{ClockPuzzle, ClockState},
    registry,
    scrambles::{Puzzle, PuzzleState},
};

#[test]
fn both_sets_exact() {
    let puzzle = registry::get("clock").unwrap();
    common::assert_puzzle("clock", puzzle.as_ref(), |_, _| unreachable!());
    for set in [
        common::FixtureSet::Deterministic,
        common::FixtureSet::Upstream,
    ] {
        let f = common::load("clock", set);
        let n = f.seeded.len() + f.batch.scrambles.len();
        eprintln!("clock: {n}/{n} exact");
    }
}

#[test]
fn successor_order_and_names() {
    let names: Vec<String> = ClockState::solved()
        .successors_by_name()
        .into_iter()
        .map(|(m, _)| m)
        .collect();
    assert_eq!(names.len(), 109);
    assert_eq!(
        &names[..12],
        [
            "UR0+", "UR1+", "UR2+", "UR3+", "UR4+", "UR5+", "UR6+", "UR5-", "UR4-", "UR3-", "UR2-",
            "UR1-"
        ]
    );
    assert_eq!(names[96], "ALL0+");
    assert_eq!(names[108], "y2");
}

#[test]
fn moves_and_rotation() {
    let s = ClockState::solved();
    let ur = s.apply("UR1+").unwrap();
    assert_eq!(
        ur.posit(),
        &[0, 1, 1, 0, 1, 1, 0, 0, 0, 11, 0, 0, 0, 0, 0, 0, 0, 0]
    );
    assert_eq!(ur.apply("UR1-").unwrap(), s);
    let y = ur.apply("y2").unwrap();
    assert!(!y.right_side_up());
    assert_eq!(&y.posit()[..9], &ur.posit()[9..]);
    assert_eq!(y.apply("y2").unwrap().posit(), ur.posit());
    // Equality ignores orientation, like upstream.
    assert_eq!(s.apply("y2").unwrap(), s);
    assert_eq!(
        s.java_hash_code(),
        (0..18).fold(1i32, |h, _| h.wrapping_mul(31))
    );
}

#[test]
fn puzzle_basics() {
    let p = ClockPuzzle;
    assert_eq!(Puzzle::short_name(&p), "clock");
    assert_eq!(Puzzle::long_name(&p), "Clock");
    assert_eq!(p.random_move_count(), 19);
    assert_eq!(p.wca_min_scramble_distance(), 2);
    let s = ClockState::solved();
    assert_eq!(p.solve_in(&s, 0).unwrap(), Some(String::new()));
    let one = s.apply("ALL3-").unwrap();
    assert_eq!(p.solve_in(&one, 0).unwrap(), None);
    assert!(p.solve_in(&one, 1).unwrap().is_some());
    let two = s.apply_algorithm("UR1+ DL2+").unwrap();
    assert_eq!(p.solve_in(&two, 1).unwrap(), None);
    let f = common::load("clock", common::FixtureSet::Deterministic);
    let scrambled = s.apply_algorithm(&f.seeded[0].scramble).unwrap();
    assert!(!scrambled.right_side_up());
    assert_eq!(p.solve_in(&scrambled, 1).unwrap(), None);
}
