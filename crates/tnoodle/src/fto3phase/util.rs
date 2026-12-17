//! Port of levigibson.fto3phase.Util.
use super::cubie::FtoCubie;
use super::cubie::{B, BL, BLP, BP, BR, BRP, D, DP, F, FP, L, LP, R, RP, U, UP};

const FACTORIAL: [i32; 13] = [
    1, 1, 2, 6, 24, 120, 720, 5040, 40320, 362880, 3628800, 39916800, 479001600,
];
const CNK: [[i32; 13]; 13] = [
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [1, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [1, 3, 3, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [1, 4, 6, 4, 1, 0, 0, 0, 0, 0, 0, 0, 0],
    [1, 5, 10, 10, 5, 1, 0, 0, 0, 0, 0, 0, 0],
    [1, 6, 15, 20, 15, 6, 1, 0, 0, 0, 0, 0, 0],
    [1, 7, 21, 35, 35, 21, 7, 1, 0, 0, 0, 0, 0],
    [1, 8, 28, 56, 70, 56, 28, 8, 1, 0, 0, 0, 0],
    [1, 9, 36, 84, 126, 126, 84, 36, 9, 1, 0, 0, 0],
    [1, 10, 45, 120, 210, 252, 210, 120, 45, 10, 1, 0, 0],
    [1, 11, 55, 165, 330, 462, 462, 330, 165, 55, 11, 1, 0],
    [1, 12, 66, 220, 495, 792, 924, 792, 495, 220, 66, 12, 1],
];

/// n choose k (lookup table).
pub const fn n_cr(n: i32, k: i32) -> i32 {
    CNK[n as usize][k as usize]
}

/// n! for n <= 12.
pub const fn fact(n: i32) -> i32 {
    assert!(n <= 12, "fto3phase's internal factorial's max is n=12");
    FACTORIAL[n as usize]
}

/// (int) Math.pow(a, b) for the small non-negative values used here.
pub const fn pow(a: i32, b: i32) -> i32 {
    let mut r = 1;
    let mut i = 0;
    while i < b {
        r *= a;
        i += 1;
    }
    r
}

/// Parity of a permutation of {0..n-1}; true = odd.
pub fn is_parity(perm: &[i32]) -> bool {
    let mut perm = perm.to_vec();
    let n = perm.len();
    let mut swaps = 0;
    for i in 0..n {
        while perm[i] != i as i32 {
            let target = perm[i] as usize;
            perm.swap(i, target);
            swaps += 1;
        }
    }
    swaps % 2 == 1
}

/// Lehmer index of arr[0..size], halved when `parity` is set.
pub fn pack_perm(arr: &[i32], parity: bool) -> i32 {
    let size = arr.len() as i32;
    let mut index = 0;
    let mut seen = 0i32;
    for i in 0..size {
        let e = arr[i as usize];
        seen |= 1 << ((size - 1) - e);
        let lehmer_digit = e - (seen >> (size - e)).count_ones() as i32;
        index += FACTORIAL[((size - 1) - i) as usize] * lehmer_digit;
    }
    if parity {
        index / 2
    } else {
        index
    }
}

/// Inverse of pack_perm.
pub fn unpack_perm(arr: &mut [i32], mut idx: i32, parity: bool) {
    let size = arr.len();
    if parity {
        idx *= 2;
    }
    let mut used = [false; 12];
    for i in 0..size {
        let f = FACTORIAL[(size - 1) - i];
        let lehmer_digit = idx / f;
        idx %= f;
        let mut count = 0;
        let mut e = -1;
        for v in 0..size {
            if !used[v] {
                if count == lehmer_digit {
                    e = v as i32;
                    break;
                }
                count += 1;
            }
        }
        arr[i] = e;
        used[e as usize] = true;
    }
    if parity && is_parity(arr) {
        arr.swap(size - 2, size - 1);
    }
}

/// Combinatorial index of an ascending subset.
pub fn pack_subset(idx: &[i32]) -> i32 {
    for i in 0..idx.len() - 1 {
        assert!(idx[i] < idx[i + 1], "idx must be in ascending order");
    }
    let mut index = 0;
    for i in (0..idx.len()).rev() {
        index += n_cr(idx[i], i as i32 + 1);
    }
    index
}

/// Inverse of pack_subset.
pub fn unpack_subset(arr: &mut [i32], idx: i32) {
    let subset_size = arr.len();
    let mut k = subset_size as i32;
    let mut remaining = idx;
    for pos in 0..subset_size {
        let mut c = k - 1;
        while n_cr(c + 1, k) <= remaining {
            c += 1;
        }
        arr[subset_size - 1 - pos] = c;
        remaining -= n_cr(c, k);
        k -= 1;
    }
}

const FACE_NAMES: [&str; 8] = ["R", "L", "B", "U", "D", "F", "BR", "BL"];
const CW_MOVES: [i32; 8] = [R, L, B, U, D, F, BR, BL];
const CCW_MOVES: [i32; 8] = [RP, LP, BP, UP, DP, FP, BRP, BLP];

fn parse_move(s: &str) -> Option<i32> {
    for i in 0..8 {
        if s == FACE_NAMES[i] {
            return Some(CW_MOVES[i]);
        }
        if s.strip_suffix('\'') == Some(FACE_NAMES[i]) {
            return Some(CCW_MOVES[i]);
        }
    }
    None
}

/// Util.fromAlg: apply whitespace-separated moves to a solved cubie.
pub fn from_alg(alg: &str) -> Option<FtoCubie> {
    let mut fto = FtoCubie::new();
    if alg.is_empty() {
        return Some(fto);
    }
    for token in alg.split_whitespace() {
        fto.turn(parse_move(token)?);
    }
    Some(fto)
}

const INVERSE_MOVE_NAMES: [&str; 16] = [
    "R'", "R", "L'", "L", "B'", "B", "U'", "U", "D'", "D", "F'", "F", "BR'", "BR", "BL'", "BL",
];

/// Reverse and invert a move array into a scramble string.
pub fn move_array_to_inverted_string(moves: &[i32]) -> String {
    let mut sb = String::new();
    for (i, &m) in moves.iter().rev().enumerate() {
        if i > 0 {
            sb.push(' ');
        }
        sb.push_str(INVERSE_MOVE_NAMES[m as usize]);
    }
    sb
}
