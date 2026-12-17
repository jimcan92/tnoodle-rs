//! Port of `scrambleanalysis/statistics/Distribution.java`: expected
//! distributions of a random-state 3x3x3.
use crate::analysis::utils::math_utils::n_cp;

const EDGES: usize = 12;
const CORNERS: usize = 8;

/// `Distribution.expectedEdgesOrientationProbability()`: index `i` holds the
/// probability of `2 * i` misoriented edges (FB axis) in a random state.
pub fn expected_edges_orientation_probability() -> [f64; 7] {
    let mut array = [0i64; 7];
    let mut total = 0i64;
    for (i, slot) in array.iter_mut().enumerate() {
        let binom = n_cp(12, 2 * i as i32);
        *slot = binom;
        total += binom;
    }
    array.map(|a| 1.0 * a as f64 / total as f64)
}

/// `Distribution.expectedEdgesFinalPosition(N)`: 12 entries of `N / 12`
/// (integer division, as in Java).
pub fn expected_edges_final_position(n: i64) -> [i64; EDGES] {
    [n / EDGES as i64; EDGES]
}

/// `Distribution.expectedCornersOrientationProbability()`: index `i` holds
/// the probability that the corner orientation sum (0 oriented, 1 clockwise,
/// 2 counter-clockwise per corner) equals `3 * i`.
pub fn expected_corners_orientation_probability() -> [f64; 6] {
    let mut array = [0i64; 6];
    let mut total = 0i64;
    for (i, slot) in array.iter_mut().enumerate() {
        let mut partial = 0i64;
        let sum = 3 * i as i32;
        for j in 0..CORNERS as i32 {
            for k in 0..CORNERS as i32 {
                // if j + k > 8, then the second nCp will always be 0. Adds nothing to the sum.
                if j + k <= 8 && j * 2 + k == sum {
                    partial += n_cp(8, j) * n_cp(8 - j, k);
                }
            }
        }
        total += partial;
        *slot = partial;
    }
    array.map(|a| 1.0 * a as f64 / total as f64)
}

/// `Distribution.expectedCornersFinalPosition(N)`: 8 entries of `N / 8`.
pub fn expected_corners_final_position(n: i64) -> [i64; CORNERS] {
    [n / CORNERS as i64; CORNERS]
}

/// Java `Math.round(double)` for the positive, moderate values used here
/// (`floor(x + 0.5)`; Java's special cases are below 0.5 or above 2^52).
fn java_round(x: f64) -> i64 {
    (x + 0.5).floor() as i64
}

/// `Distribution.minimumSampleSize()`: the smallest sample with at least 3
/// expected results in every edge-orientation bin and 1 in every corner
/// bin. Always 6144.
pub fn minimum_sample_size() -> i64 {
    let mut min = 0;
    for item in expected_edges_orientation_probability() {
        min = min.max(java_round(3.0 / item));
    }
    for item in expected_corners_orientation_probability() {
        min = min.max(java_round(1.0 / item));
    }
    min
}
