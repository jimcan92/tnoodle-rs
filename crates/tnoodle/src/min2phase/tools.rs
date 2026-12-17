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

/// Tools.fromScramble(String): whitespace-separated outer-face moves only.
/// Returns None for malformed tokens rather than indexing outside the move table.
pub fn from_scramble(s: &str) -> Option<String> {
    let mut moves = Vec::new();
    for token in s.split_whitespace() {
        let mut chars = token.chars();
        let face = "URFDLB".find(chars.next()?)?;
        let power = match chars.next() {
            None => 0,
            Some('2') => 1,
            Some('\'') => 2,
            _ => return None,
        };
        if chars.next().is_some() {
            return None;
        }
        moves.push(face * 3 + power);
    }
    Some(from_scramble_moves(&moves))
}

/// Tools.verify(facelets): 0 if solvable, else Java's negative error code.
pub fn verify(facelets: &str) -> i32 {
    super::search::verify(facelets)
}
