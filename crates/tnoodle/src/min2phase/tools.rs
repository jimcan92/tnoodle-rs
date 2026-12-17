//! Port of the parts of cs/min2phase/Tools.java that TNoodle uses.
use super::cubie_cube::{mult, sym_data, CubieCube};
use super::util::{get_n_parity, to_face_cube};
use crate::rng::JavaRandom;

/// Tools.randomCube(Random): a uniformly random solvable cube as a facelet
/// string (randomState with every part STATE_RANDOM).
pub fn random_cube(r: &mut dyn JavaRandom) -> String {
    let cp_val = r.next_int_bound(40320);
    let parity = get_n_parity(cp_val, 8);
    let ep_val = loop {
        let v = r.next_int_bound(479001600);
        if get_n_parity(v, 12) == parity {
            break v;
        }
    };
    // Java evaluates the constructor arguments left to right: twist before flip.
    let twist = r.next_int_bound(2187);
    let flip = r.next_int_bound(2048);
    to_face_cube(&CubieCube::new(cp_val, twist, ep_val, flip))
}

/// Tools.fromScramble(int[]): facelets of the state reached by the given
/// min2phase move indices (U U2 U' R ... B').
pub fn from_scramble_moves(scramble: &[usize]) -> String {
    let s = sym_data();
    let mut c = CubieCube::default();
    for &m in scramble {
        c = mult(&c, &s.move_cube[m]);
    }
    to_face_cube(&c)
}

/// Tools.fromScramble(String): only outer-face moves are recognised.
pub fn from_scramble(s: &str) -> String {
    let mut arr = Vec::new();
    let mut axis: i32 = -1;
    for ch in s.chars() {
        match ch {
            'U' => axis = 0,
            'R' => axis = 3,
            'F' => axis = 6,
            'D' => axis = 9,
            'L' => axis = 12,
            'B' => axis = 15,
            ' ' => {
                if axis != -1 {
                    arr.push(axis as usize);
                }
                axis = -1;
            }
            '2' => axis += 1,
            '\'' => axis += 2,
            _ => continue,
        }
    }
    if axis != -1 {
        arr.push(axis as usize);
    }
    from_scramble_moves(&arr)
}

/// Tools.verify(facelets): 0 if solvable, else Java's negative error code.
pub fn verify(facelets: &str) -> i32 {
    super::search::verify(facelets)
}
