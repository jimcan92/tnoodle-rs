use tnoodle::{
    puzzle::{CubeMove, CubePuzzle, CubeState, Face},
    scrambles::{AlgorithmBuilder, MergingMode, Puzzle, PuzzleState},
};

#[test]
fn naming_and_order() {
    use Face::*;
    assert_eq!(Face::ALL, [R, U, F, L, D, B]);
    for f in Face::ALL {
        assert_eq!(f.opposite_face().opposite_face(), f);
    }
    assert_eq!(CubeMove::new(R, 1, 0).name(3).as_deref(), Some("R"));
    assert_eq!(CubeMove::new(R, 3, 1).name(2).as_deref(), Some("Rw'"));
    assert_eq!(CubeMove::new(R, 2, 2).name(3).as_deref(), Some("x2"));
    assert_eq!(CubeMove::new(L, 2, 2).name(3), None);
    assert_eq!(CubeMove::new(B, 3, 2).name(6).as_deref(), Some("3Bw'"));
    let names: Vec<_> = CubeState::solved(2)
        .scramble_successors()
        .into_iter()
        .map(|(m, _)| m)
        .collect();
    assert_eq!(names, ["R", "R2", "R'", "U", "U2", "U'", "F", "F2", "F'"]);
    for size in 2..=11 {
        let puzzle = CubePuzzle::new(size);
        assert_eq!(puzzle.short_name(), format!("{size}{size}{size}"));
        assert_eq!(puzzle.long_name(), format!("{size}x{size}x{size}"));
        let count = if size % 2 == 0 {
            (size / 2 - 1) * 18 + 9
        } else {
            size / 2 * 18
        };
        assert_eq!(puzzle.solved_state().scramble_successors().len(), count);
        assert_eq!(
            puzzle.solved_state().canonical_moves_by_state().len(),
            count
        );
    }
}
#[test]
fn all_moves_invert_and_four_quarters_restore() {
    for size in 2..=11 {
        let solved = CubeState::solved(size);
        for f in Face::ALL {
            for inner in 0..size {
                for outer in 0..=inner {
                    let m = CubeMove {
                        face: f,
                        dir: 1,
                        inner_slice: inner,
                        outer_slice: outer,
                    };
                    let moved = solved.apply_move(m);
                    assert_eq!(moved.apply_move(CubeMove { dir: 3, ..m }), solved);
                    assert_eq!(moved.apply_move(m).apply_move(m).apply_move(m), solved);
                    assert_eq!(
                        moved.apply_move(m),
                        solved.apply_move(CubeMove { dir: 2, ..m })
                    );
                }
            }
        }
    }
}
#[test]
fn all_24_orientations_normalize_identically() {
    for size in 2..=11 {
        let puzzle = CubePuzzle::new(size);
        let base = puzzle
            .solved_state()
            .apply_algorithm("R U2 F' L D B2")
            .unwrap();
        let target = base.normalized();
        let mut orientations = std::collections::HashSet::new();
        for moves in puzzle.random_orientation_moves(size - 1) {
            let mut state = base.clone();
            for m in moves {
                state = state.apply_move(m);
            }
            assert_eq!(state.normalized(), target);
            assert!(state.normalized().is_normalized());
            assert_eq!(state.normalized().normalized(), target);
            orientations.insert(state.image().to_vec());
        }
        assert_eq!(orientations.len(), 24);
    }
}
#[test]
fn canonical_redundancy_and_3x3_face_cube() {
    let six = CubeState::solved(6);
    let names: Vec<_> = six
        .scramble_successors()
        .into_iter()
        .map(|(m, _)| m)
        .collect();
    for m in ["3Bw", "3Lw", "3Dw"] {
        assert!(!names.iter().any(|s| s == m));
    }
    let mut ab = AlgorithmBuilder::new(MergingMode::CanonicalizeMoves, CubeState::solved(4));
    ab.append_algorithm("Uw Dw").unwrap();
    assert_eq!(ab.to_string(), "Uw2");
    for size in 2..=7 {
        let solved = CubeState::solved(size);
        for (m, _) in solved.scramble_successors() {
            let mut ab = AlgorithmBuilder::new(MergingMode::NoMerging, solved.clone());
            ab.append_move(&m).unwrap();
            assert!(ab.is_redundant(&m).unwrap());
        }
    }
    assert_eq!(
        CubeState::solved(3).to_face_cube(),
        "UUUUUUUUURRRRRRRRRFFFFFFFFFDDDDDDDDDLLLLLLLLLBBBBBBBBB"
    );
    assert!(CubeState::solved(3).apply("not-a-move").is_err());
    assert!(CubeState::solved(2).apply("x").is_err());
}
#[test]
fn image_validation_and_hash() {
    assert!(CubeState::from_image(vec![]).is_err());
    assert!(CubeState::from_image(vec![vec![vec![6; 2]; 2]; 6]).is_err());
    assert!(CubeState::from_image(vec![vec![vec![0; 3]; 2]; 6]).is_err());
    let image: Vec<_> = (0..6).map(|f| vec![vec![f; 3]; 3]).collect();
    let state = CubeState::from_image(image).unwrap();
    assert_eq!(state, CubeState::solved(3));
    let mut hash = 1i32;
    for f in 0..6 {
        let row = 31i32.pow(3) + f * (31 * 31 + 31 + 1);
        let face = 31i32
            .pow(3)
            .wrapping_add(row.wrapping_mul(31 * 31 + 31 + 1));
        hash = hash.wrapping_mul(31).wrapping_add(face);
    }
    assert_eq!(state.java_hash_code(), hash);
}
