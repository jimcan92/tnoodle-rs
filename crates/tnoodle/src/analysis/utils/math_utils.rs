//! Port of `scrambleanalysis/utils/MathUtils.java`.

/// `MathUtils.nCp(n, p)` = commons-math3 `CombinatoricsUtils.binomialCoefficient`:
/// the exact binomial coefficient C(n, p).
///
/// # Panics
/// Like the Java (which throws `NotPositiveException` /
/// `NumberIsTooLargeException` / `MathArithmeticException`), panics if
/// `n < 0`, `p < 0`, `p > n`, or the result overflows `i64`.
pub fn n_cp(n: i32, p: i32) -> i64 {
    assert!(n >= 0 && p >= 0, "nCp({n}, {p}): negative argument");
    assert!(p <= n, "nCp({n}, {p}): p must be <= n");
    let p = p.min(n - p) as i128;
    let n = n as i128;
    let mut result: i128 = 1;
    for i in 0..p {
        // Exact at every step: C(n, i + 1) = C(n, i) * (n - i) / (i + 1).
        result = result * (n - i) / (i + 1);
        assert!(result <= i64::MAX as i128, "nCp overflow");
    }
    result as i64
}
