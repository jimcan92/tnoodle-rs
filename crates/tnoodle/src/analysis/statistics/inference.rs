//! The parts of Apache commons-math3 (3.6.1) that `CubeTest.java` uses:
//! `ChiSquareTest.chiSquareTest(double[], long[], alpha)`,
//! `ChiSquareTest.chiSquareTestDataSetsComparison(long[], long[], alpha)`,
//! `BinomialTest.binomialTest(n, k, p, alternative, alpha)`, and what they
//! need (`Gamma.regularizedGammaP/Q`, `ContinuedFraction`, chi-squared and
//! binomial distributions).
//!
//! The test statistics and the series / continued fraction follow
//! commons-math3 step by step. Two pieces are simpler than commons-math3 and
//! therefore not bit-identical (relative error ~1e-14, far below what could
//! change a verdict at alpha = 0.01 except for a p-value within ~1e-14 of
//! alpha):
//! - [`log_gamma`] uses the Lanczos approximation (g = 607/128, the
//!   commons-math3 coefficients) for every `x >= 0.5`, as commons-math 2.x
//!   did; 3.x switches to `logGamma1p` below 8.
//! - the binomial probability uses `log_gamma` instead of commons-math3's
//!   saddle-point expansion.
use crate::analysis::AnalysisError;

/// `AlternativeHypothesis` of commons-math3 `BinomialTest`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlternativeHypothesis {
    TwoSided,
    GreaterThan,
    LessThan,
}

const LANCZOS_G: f64 = 607.0 / 128.0;
// Gamma.LANCZOS, digits as in commons-math3.
#[allow(clippy::excessive_precision)]
const LANCZOS: [f64; 15] = [
    0.99999999999999709182,
    57.156235665862923517,
    -59.597960355475491248,
    14.136097974741747174,
    -0.49191381609710409939,
    0.33994649984811888699e-4,
    0.46523628927048575665e-4,
    -0.98374475304879564677e-4,
    0.15808870322491248884e-3,
    -0.21026444172410488319e-3,
    0.21743961811521264320e-3,
    -0.16431810653676389022e-3,
    0.84418223983852743293e-4,
    -0.26190838401581408670e-4,
    0.36899182659531622704e-5,
];
/// 0.5 * ln(2 * pi)
const HALF_LOG_2_PI: f64 = 0.918_938_533_204_672_7;
const DEFAULT_EPSILON: f64 = 1e-14;

/// `Gamma.lanczos(x)`.
fn lanczos(x: f64) -> f64 {
    let mut sum = 0.0;
    for (i, c) in LANCZOS.iter().enumerate().skip(1).rev() {
        sum += c / (x + i as f64);
    }
    sum + LANCZOS[0]
}

/// ln Γ(x) for x > 0 (NaN otherwise). See the module note on accuracy.
pub fn log_gamma(x: f64) -> f64 {
    if x.is_nan() || x <= 0.0 {
        return f64::NAN;
    }
    if x < 0.5 {
        // Γ(x) = Γ(x + 1) / x
        return log_gamma(x + 1.0) - x.ln();
    }
    let sum = lanczos(x);
    let tmp = x + LANCZOS_G + 0.5;
    ((x + 0.5) * tmp.ln()) - tmp + HALF_LOG_2_PI + (sum / x).ln()
}

/// `Gamma.regularizedGammaP(a, x)`: the regularized lower incomplete gamma
/// function P(a, x) (series expansion, or 1 - Q for x >= a + 1).
pub fn regularized_gamma_p(a: f64, x: f64) -> f64 {
    if a.is_nan() || x.is_nan() || a <= 0.0 || x < 0.0 {
        return f64::NAN;
    }
    if x == 0.0 {
        return 0.0;
    }
    if x >= a + 1.0 {
        return 1.0 - regularized_gamma_q(a, x);
    }
    let mut n = 0.0;
    let mut an = 1.0 / a;
    let mut sum = an;
    while (an / sum).abs() > DEFAULT_EPSILON && sum < f64::INFINITY {
        n += 1.0;
        an *= x / (a + n);
        sum += an;
    }
    if sum.is_infinite() {
        1.0
    } else {
        (-x + (a * x.ln()) - log_gamma(a)).exp() * sum
    }
}

/// `Gamma.regularizedGammaQ(a, x)` = 1 - P(a, x) (continued fraction for
/// x >= a + 1).
pub fn regularized_gamma_q(a: f64, x: f64) -> f64 {
    if a.is_nan() || x.is_nan() || a <= 0.0 || x < 0.0 {
        return f64::NAN;
    }
    if x == 0.0 {
        return 1.0;
    }
    if x < a + 1.0 {
        return 1.0 - regularized_gamma_p(a, x);
    }
    let cf = continued_fraction(
        |n, x| ((2.0 * n) + 1.0) - a + x,
        |n, _| n * (a - n),
        x,
        DEFAULT_EPSILON,
    );
    (-x + (a * x.ln()) - log_gamma(a)).exp() / cf
}

/// `ContinuedFraction.evaluate` (modified Lentz algorithm).
fn continued_fraction(
    get_a: impl Fn(f64, f64) -> f64,
    get_b: impl Fn(f64, f64) -> f64,
    x: f64,
    epsilon: f64,
) -> f64 {
    const SMALL: f64 = 1e-50;
    let small = |v: f64| if v.abs() <= SMALL { SMALL } else { v };
    let mut h_prev = small(get_a(0.0, x));
    let mut n = 1.0;
    let mut d_prev = 0.0;
    let mut c_prev = h_prev;
    let mut h_n = h_prev;
    // commons-math3 iterates up to Integer.MAX_VALUE times; this always
    // converges in a few hundred steps for the arguments used here.
    while n < i32::MAX as f64 {
        let a = get_a(n, x);
        let b = get_b(n, x);
        let d_n = 1.0 / small(a + b * d_prev);
        let c_n = small(a + b / c_prev);
        let delta_n = c_n * d_n;
        h_n = h_prev * delta_n;
        if !h_n.is_finite() {
            return f64::NAN;
        }
        if (delta_n - 1.0).abs() < epsilon {
            break;
        }
        d_prev = d_n;
        c_prev = c_n;
        h_prev = h_n;
        n += 1.0;
    }
    h_n
}

/// `ChiSquaredDistribution(df).cumulativeProbability(x)`.
pub fn chi_squared_cdf(degrees_of_freedom: f64, x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    regularized_gamma_p(degrees_of_freedom / 2.0, x / 2.0)
}

fn check_alpha(alpha: f64) -> Result<(), AnalysisError> {
    if alpha <= 0.0 || alpha > 0.5 {
        return Err(AnalysisError::Statistics(format!(
            "significance level {alpha} out of (0, 0.5]"
        )));
    }
    Ok(())
}

/// `ChiSquareTest.chiSquare(expected, observed)`: the goodness-of-fit
/// statistic; `expected` is rescaled to the observed total if they differ.
pub fn chi_square(expected: &[f64], observed: &[i64]) -> Result<f64, AnalysisError> {
    if expected.len() < 2 || expected.len() != observed.len() {
        return Err(AnalysisError::Statistics("dimension mismatch".into()));
    }
    if expected.iter().any(|&e| e.is_nan() || e <= 0.0) {
        return Err(AnalysisError::Statistics(
            "expected counts must be positive".into(),
        ));
    }
    if observed.iter().any(|&o| o < 0) {
        return Err(AnalysisError::Statistics(
            "observed counts must be non-negative".into(),
        ));
    }
    let mut sum_expected = 0.0;
    let mut sum_observed = 0.0;
    for (&e, &o) in expected.iter().zip(observed) {
        sum_expected += e;
        sum_observed += o as f64;
    }
    let mut ratio = 1.0;
    let mut rescale = false;
    if (sum_expected - sum_observed).abs() > 10e-6 {
        ratio = sum_observed / sum_expected;
        rescale = true;
    }
    let mut sum_sq = 0.0;
    for (&e, &o) in expected.iter().zip(observed) {
        if rescale {
            let dev = o as f64 - ratio * e;
            sum_sq += dev * dev / (ratio * e);
        } else {
            let dev = o as f64 - e;
            sum_sq += dev * dev / e;
        }
    }
    Ok(sum_sq)
}

/// `ChiSquareTest.chiSquareTest(expected, observed)`: the p-value.
pub fn chi_square_test_p_value(expected: &[f64], observed: &[i64]) -> Result<f64, AnalysisError> {
    let statistic = chi_square(expected, observed)?;
    Ok(1.0 - chi_squared_cdf(expected.len() as f64 - 1.0, statistic))
}

/// `ChiSquareTest.chiSquareTest(expected, observed, alpha)`: true if the null
/// hypothesis (observed follows expected) is rejected at level `alpha`.
pub fn chi_square_test(
    expected: &[f64],
    observed: &[i64],
    alpha: f64,
) -> Result<bool, AnalysisError> {
    check_alpha(alpha)?;
    Ok(chi_square_test_p_value(expected, observed)? < alpha)
}

/// `ChiSquareTest.chiSquareDataSetsComparison(observed1, observed2)`: the
/// two-sample statistic (weighted when the totals differ).
pub fn chi_square_data_sets_comparison(
    observed1: &[i64],
    observed2: &[i64],
) -> Result<f64, AnalysisError> {
    if observed1.len() < 2 || observed1.len() != observed2.len() {
        return Err(AnalysisError::Statistics("dimension mismatch".into()));
    }
    if observed1.iter().chain(observed2).any(|&o| o < 0) {
        return Err(AnalysisError::Statistics(
            "observed counts must be non-negative".into(),
        ));
    }
    let count_sum1: i64 = observed1.iter().sum();
    let count_sum2: i64 = observed2.iter().sum();
    if count_sum1 == 0 || count_sum2 == 0 {
        return Err(AnalysisError::Statistics("observed counts all zero".into()));
    }
    let unequal_counts = count_sum1 != count_sum2;
    let weight = if unequal_counts {
        (count_sum1 as f64 / count_sum2 as f64).sqrt()
    } else {
        0.0
    };
    let mut sum_sq = 0.0;
    for (i, (&o1, &o2)) in observed1.iter().zip(observed2).enumerate() {
        if o1 == 0 && o2 == 0 {
            return Err(AnalysisError::Statistics(format!(
                "observed counts are both zero for entry {i}"
            )));
        }
        let obs1 = o1 as f64;
        let obs2 = o2 as f64;
        let dev = if unequal_counts {
            obs1 / weight - obs2 * weight
        } else {
            obs1 - obs2
        };
        sum_sq += (dev * dev) / (obs1 + obs2);
    }
    Ok(sum_sq)
}

/// `ChiSquareTest.chiSquareTestDataSetsComparison(observed1, observed2)`:
/// the p-value.
pub fn chi_square_test_data_sets_comparison_p_value(
    observed1: &[i64],
    observed2: &[i64],
) -> Result<f64, AnalysisError> {
    let statistic = chi_square_data_sets_comparison(observed1, observed2)?;
    Ok(1.0 - chi_squared_cdf(observed1.len() as f64 - 1.0, statistic))
}

/// `ChiSquareTest.chiSquareTestDataSetsComparison(observed1, observed2,
/// alpha)`: true if "both samples come from the same distribution" is
/// rejected at level `alpha`.
pub fn chi_square_test_data_sets_comparison(
    observed1: &[i64],
    observed2: &[i64],
    alpha: f64,
) -> Result<bool, AnalysisError> {
    check_alpha(alpha)?;
    Ok(chi_square_test_data_sets_comparison_p_value(observed1, observed2)? < alpha)
}

/// `BinomialDistribution(n, p).probability(k)` via ln Γ (see module note).
pub fn binomial_probability(number_of_trials: i64, p: f64, k: i64) -> f64 {
    if k < 0 || k > number_of_trials {
        return 0.0;
    }
    if p == 0.0 {
        return if k == 0 { 1.0 } else { 0.0 };
    }
    if p == 1.0 {
        return if k == number_of_trials { 1.0 } else { 0.0 };
    }
    let n = number_of_trials as f64;
    let k = k as f64;
    // Symmetric in (k, n - k) so that P(k) == P(n - k) exactly when p = 0.5,
    // as the two-sided loop below compares the tails for equality.
    let log_choose = log_gamma(n + 1.0) - (log_gamma(k + 1.0) + log_gamma(n - k + 1.0));
    (log_choose + (k * p.ln() + (n - k) * (1.0 - p).ln())).exp()
}

fn binomial_cdf(number_of_trials: i64, p: f64, k: i64) -> f64 {
    let mut sum = 0.0;
    for i in 0..=k.min(number_of_trials) {
        sum += binomial_probability(number_of_trials, p, i);
    }
    sum.min(1.0)
}

/// `BinomialTest.binomialTest(numberOfTrials, numberOfSuccesses,
/// probability, alternativeHypothesis)`: the p-value. The two-sided value
/// adds the smaller tail probabilities from both ends, as commons-math3 does.
pub fn binomial_test_p_value(
    number_of_trials: i64,
    number_of_successes: i64,
    probability: f64,
    alternative_hypothesis: AlternativeHypothesis,
) -> Result<f64, AnalysisError> {
    if number_of_trials < 0 || number_of_successes < 0 {
        return Err(AnalysisError::Statistics(
            "number of trials and successes must be non-negative".into(),
        ));
    }
    if !(0.0..=1.0).contains(&probability) {
        return Err(AnalysisError::Statistics(format!(
            "probability {probability} out of [0, 1]"
        )));
    }
    if number_of_trials < number_of_successes {
        return Err(AnalysisError::Statistics(
            "number of trials must be >= number of successes".into(),
        ));
    }
    let n = number_of_trials;
    let k = number_of_successes;
    Ok(match alternative_hypothesis {
        AlternativeHypothesis::GreaterThan => 1.0 - binomial_cdf(n, probability, k - 1),
        AlternativeHypothesis::LessThan => binomial_cdf(n, probability, k),
        AlternativeHypothesis::TwoSided => {
            let mut critical_value_low = 0;
            let mut critical_value_high = n;
            let mut p_total = 0.0;
            loop {
                let p_low = binomial_probability(n, probability, critical_value_low);
                let p_high = binomial_probability(n, probability, critical_value_high);
                if p_low == p_high {
                    p_total += 2.0 * p_low;
                    critical_value_low += 1;
                    critical_value_high -= 1;
                } else if p_low < p_high {
                    p_total += p_low;
                    critical_value_low += 1;
                } else {
                    p_total += p_high;
                    critical_value_high -= 1;
                }
                if critical_value_low > k || critical_value_high < k {
                    break;
                }
            }
            p_total
        }
    })
}

/// `BinomialTest.binomialTest(..., alpha)`: true if the null hypothesis is
/// rejected at level `alpha`.
pub fn binomial_test(
    number_of_trials: i64,
    number_of_successes: i64,
    probability: f64,
    alternative_hypothesis: AlternativeHypothesis,
    alpha: f64,
) -> Result<bool, AnalysisError> {
    check_alpha(alpha)?;
    Ok(binomial_test_p_value(
        number_of_trials,
        number_of_successes,
        probability,
        alternative_hypothesis,
    )? < alpha)
}
