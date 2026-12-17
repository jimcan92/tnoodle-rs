//! Correctly rounded `sin`, `cos` and `acos` in pure Rust.
//!
//! The SVG drawings print trig results with Java's shortest round-trip `Double.toString`, so a 1-ulp
//! difference shows up in the output. `f64::sin` & co. call the platform libm: glibc on Linux is correctly
//! rounded for the arguments we use (and so was Java HotSpot when the fixtures were made), but Rust's libm on
//! wasm32 (a musl/fdlibm port) is not always (e.g. `sin(toRadians(240))`). These functions return the
//! correctly rounded (round-to-nearest-even) result for every finite input on every target, so native and
//! wasm builds draw byte-identical SVGs.
//!
//! Algorithm (written for this crate from textbook methods; no third-party code):
//! 1. Fast path, double-double arithmetic (Dekker/Knuth error-free transformations, no FMA):
//!    Cody–Waite reduction `r = x - k*pi/2` with pi/2 split into four doubles (the classic fdlibm
//!    `__ieee754_rem_pio2` split constants, about 150 bits) for `|x| < 2^20`, then Taylor series for
//!    sin/cos of `r` (`|r| <= pi/4`), giving about 100 correct bits plus a rigorous-enough error bound.
//!    Ziv's rounding test: if `result - err` and `result + err` round to the same double, that double is
//!    the correctly rounded result.
//! 2. Slow path (rare hard cases and `|x| >= 2^20`): fixed-point big-number arithmetic. pi is computed with
//!    Machin's formula to `exponent(x) + 350` bits, `x` is reduced exactly by binary long division (works for
//!    the whole double range), and the series is summed with 256 fractional bits. Known worst cases for
//!    sin/cos in binary64 need fewer than 130 bits, so rounding this value is correct.
//!
//! `acos` uses `acos(x) = pi/2 - asin(x)` for `|x| <= 1/2` and `acos(x) = 2 asin(sqrt((1-x)/2))`
//! (or `pi - ...` for negative `x`) otherwise, where `asin` is solved by Newton's method on `sin` in
//! double-double, with the same rounding test and a big-number Newton refinement as fallback.
//!
//! NaN/infinity follow Java: `sin`/`cos` of NaN or ±inf is NaN, `sin(±0) = ±0`, `acos` outside `[-1, 1]`
//! or of NaN is NaN.

use std::cmp::Ordering;
use std::sync::OnceLock;

/// Correctly rounded sine (round to nearest), identical on every target.
pub fn sin(x: f64) -> f64 {
    if !x.is_finite() {
        return f64::NAN;
    }
    if x.abs() < TINY_SIN {
        return x; // |sin x - x| < |x|^3/6 is below half an ulp of x
    }
    if x.abs() < FAST_LIMIT {
        if let Some(v) = fast_trig(x, false) {
            return v;
        }
    }
    slow_sin_cos(x).0
}

/// Correctly rounded cosine (round to nearest), identical on every target.
pub fn cos(x: f64) -> f64 {
    if !x.is_finite() {
        return f64::NAN;
    }
    if x.abs() < TINY_COS {
        return 1.0; // 1 - x^2/2 rounds to 1
    }
    if x.abs() < FAST_LIMIT {
        if let Some(v) = fast_trig(x, true) {
            return v;
        }
    }
    slow_sin_cos(x).1
}

/// Correctly rounded arc cosine (round to nearest), identical on every target. Result in `[0, pi]`.
pub fn acos(x: f64) -> f64 {
    if x.is_nan() || x.abs() > 1.0 {
        return f64::NAN;
    }
    if x == 1.0 {
        return 0.0;
    }
    let case = AcosCase::new(x);
    let y = asin_dd(case.z);
    let v = case.combine_dd(y);
    if let Some(r) = round_checked(v, ACOS_REL_ERR) {
        return r;
    }
    slow_acos(&case, y)
}

/* ---------- fast path: double-double ---------- */

const TINY_SIN: f64 = 1.0 / 67_108_864.0; // 2^-26
const TINY_COS: f64 = 1.0 / 134_217_728.0; // 2^-27
const FAST_LIMIT: f64 = 1_048_576.0; // 2^20, so k < 2^20 and k * PIO2_1..3 are exact
/// Relative error bound of the double-double Taylor sums (measured maximum is far below; see tests).
const SERIES_REL_ERR: f64 = f64::from_bits((1023 - 96) << 52); // 2^-96
const ACOS_REL_ERR: f64 = f64::from_bits((1023 - 90) << 52); // 2^-90
const TWO_POW_M50: f64 = f64::from_bits((1023 - 50) << 52); // 2^-50

// pi/2 = PIO2_1 + PIO2_2 + PIO2_3 + PIO2_3T (+ < 2^-150); the first three have at most 32 significant bits.
const PIO2_1: f64 = f64::from_bits(0x3FF9_21FB_5440_0000);
const PIO2_2: f64 = f64::from_bits(0x3DD0_B461_1A60_0000);
const PIO2_3: f64 = f64::from_bits(0x3BA3_198A_2E00_0000);
const PIO2_3T: f64 = f64::from_bits(0x397B_839A_2520_49C1);
/// Bound on |pi/2 - (PIO2_1 + PIO2_2 + PIO2_3 + PIO2_3T)| (checked in tests).
const PIO2_SPLIT_ERR: f64 = f64::from_bits((1023 - 150) << 52); // 2^-150

const PI_DD: Dd = Dd {
    hi: f64::from_bits(0x4009_21FB_5444_2D18),
    lo: f64::from_bits(0x3CA1_A626_3314_5C07),
};
const PIO2_DD: Dd = Dd {
    hi: f64::from_bits(0x3FF9_21FB_5444_2D18),
    lo: f64::from_bits(0x3C91_A626_3314_5C07),
};

#[derive(Clone, Copy, Debug)]
struct Dd {
    hi: f64,
    lo: f64,
}

fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    let bb = s - a;
    (s, (a - (s - bb)) + (b - bb))
}

fn fast_two_sum(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    (s, b - (s - a))
}

fn split(a: f64) -> (f64, f64) {
    let t = 134_217_729.0 * a; // 2^27 + 1
    let hi = t - (t - a);
    (hi, a - hi)
}

/// Dekker's exact product (no FMA, so it behaves the same everywhere).
fn two_prod(a: f64, b: f64) -> (f64, f64) {
    let p = a * b;
    let (ah, al) = split(a);
    let (bh, bl) = split(b);
    (p, ((ah * bh - p) + ah * bl + al * bh) + al * bl)
}

impl Dd {
    const ZERO: Dd = Dd { hi: 0.0, lo: 0.0 };
    const ONE: Dd = Dd { hi: 1.0, lo: 0.0 };

    fn new(hi: f64, lo: f64) -> Dd {
        let (hi, lo) = two_sum(hi, lo);
        Dd { hi, lo }
    }
    fn neg(self) -> Dd {
        Dd {
            hi: -self.hi,
            lo: -self.lo,
        }
    }
    fn add(self, o: Dd) -> Dd {
        let (s, e) = two_sum(self.hi, o.hi);
        let (t, f) = two_sum(self.lo, o.lo);
        let (s, e) = fast_two_sum(s, e + t);
        let (s, e) = fast_two_sum(s, e + f);
        Dd { hi: s, lo: e }
    }
    fn sub(self, o: Dd) -> Dd {
        self.add(o.neg())
    }
    fn mul(self, o: Dd) -> Dd {
        let (p, e) = two_prod(self.hi, o.hi);
        let (p, e) = fast_two_sum(p, e + (self.hi * o.lo + self.lo * o.hi));
        Dd { hi: p, lo: e }
    }
    fn mul_f64(self, b: f64) -> Dd {
        self.mul(Dd { hi: b, lo: 0.0 })
    }
    fn div_f64(self, b: f64) -> Dd {
        let q1 = self.hi / b;
        let (p, e) = two_prod(q1, b);
        let q2 = (((self.hi - p) - e) + self.lo) / b;
        let (hi, lo) = fast_two_sum(q1, q2);
        Dd { hi, lo }
    }
    fn sqrt_f64(t: f64) -> Dd {
        if t == 0.0 {
            return Dd::ZERO;
        }
        let s = t.sqrt();
        let (p, e) = two_prod(s, s);
        let (hi, lo) = fast_two_sum(s, ((t - p) - e) / (2.0 * s));
        Dd { hi, lo }
    }
}

/// Ziv's rounding test: `Some(x)` if every real within `rel * |v|` of `v` rounds to the same double `x`.
fn round_checked(v: Dd, rel: f64) -> Option<f64> {
    let e = 2.0 * rel * v.hi.abs();
    let a = v.hi + (v.lo - e);
    let b = v.hi + (v.lo + e);
    (a == b).then_some(a)
}

/// `x = k*pi/2 + r`: returns (k mod 4, r, absolute error bound of r). Requires `|x| < FAST_LIMIT`.
fn reduce_dd(x: f64) -> (u32, Dd, f64) {
    let k = (x * std::f64::consts::FRAC_2_PI).round();
    let (s, e1) = two_sum(x, -k * PIO2_1);
    let (s, e2) = two_sum(s, -k * PIO2_2);
    let (s, e3) = two_sum(s, -k * PIO2_3);
    let (h, l) = two_prod(-k, PIO2_3T);
    let (s, e4) = two_sum(s, h);
    let lo = (((e1 + e2) + e3) + e4) + l;
    let err = TWO_POW_M50 * ((e1.abs() + e2.abs()) + (e3.abs() + e4.abs()) + l.abs())
        + k.abs() * PIO2_SPLIT_ERR;
    ((k as i64).rem_euclid(4) as u32, Dd::new(s, lo), err)
}

/// Taylor series for sin and cos of `r` (`|r| <= ~0.8`) in double-double.
fn sin_cos_dd(r: Dd) -> (Dd, Dd) {
    let r2 = r.mul(r);
    let series = |first: Dd, mut n: f64| {
        let (mut term, mut sum) = (first, first);
        while term.hi != 0.0 {
            term = term.mul(r2).div_f64((n + 1.0) * (n + 2.0)).neg();
            n += 2.0;
            sum = sum.add(term);
            if term.hi.abs() <= sum.hi.abs() * 1e-36 {
                break;
            }
        }
        sum
    };
    (series(r, 1.0), series(Dd::ONE, 0.0))
}

fn fast_trig(x: f64, want_cos: bool) -> Option<f64> {
    let (q, r, err_r) = reduce_dd(x);
    let (s, c) = sin_cos_dd(r);
    // quadrant: which of ±sin r / ±cos r gives the answer
    let q = if want_cos { (q + 1) % 4 } else { q };
    let (v, use_sin) = match q {
        0 => (s, true),
        1 => (c, false),
        2 => (s.neg(), true),
        _ => (c.neg(), false),
    };
    // propagated reduction error: |d sin| <= |dr| <= 1.12 |dr| / |r| * |sin r| for |r| <= pi/4,
    // |d cos| <= |dr| * |sin r| <= ~|dr| * |cos r| (r may exceed pi/4 by a hair, hence 1.125).
    let prop = if use_sin {
        if r.hi == 0.0 {
            return None;
        }
        1.125 * err_r / r.hi.abs()
    } else {
        1.125 * err_r
    };
    round_checked(v, SERIES_REL_ERR + prop)
}

/// Solves `sin y = z` for `|z| <= 1/2` by Newton's method in double-double.
fn asin_dd(z: Dd) -> Dd {
    let mut y = Dd { hi: z.hi, lo: 0.0 };
    for _ in 0..8 {
        let (s, c) = sin_cos_dd(y);
        let d = z.sub(s);
        y = y.add(Dd::new(d.hi / c.hi, 0.0));
    }
    y
}

#[derive(Clone, Copy, Debug)]
enum AcosKind {
    /// acos x = pi/2 - asin x
    Mid,
    /// acos x = 2 asin(sqrt((1 - x)/2))
    Pos,
    /// acos x = pi - 2 asin(sqrt((1 + x)/2))
    Neg,
}

struct AcosCase {
    kind: AcosKind,
    /// exact argument of the square root for Pos/Neg
    t: f64,
    /// asin argument (double-double)
    z: Dd,
}

impl AcosCase {
    fn new(x: f64) -> AcosCase {
        if x.abs() <= 0.5 {
            return AcosCase {
                kind: AcosKind::Mid,
                t: 0.0,
                z: Dd { hi: x, lo: 0.0 },
            };
        }
        // 1 - |x| is exact for |x| in [1/2, 1] (Sterbenz), halving is exact.
        let t = (1.0 - x.abs()) * 0.5;
        let kind = if x > 0.0 {
            AcosKind::Pos
        } else {
            AcosKind::Neg
        };
        AcosCase {
            kind,
            t,
            z: Dd::sqrt_f64(t),
        }
    }
    fn combine_dd(&self, y: Dd) -> Dd {
        match self.kind {
            AcosKind::Mid => PIO2_DD.sub(y),
            AcosKind::Pos => y.mul_f64(2.0),
            AcosKind::Neg => PI_DD.sub(y.mul_f64(2.0)),
        }
    }
}

/* ---------- slow path: fixed-point big numbers ---------- */

/// Fractional 32-bit limbs used for the series (256 bits).
const SERIES_FRAC: usize = 8;
/// Extra fractional limbs for the reduction beyond the exponent of x.
const RED_FRAC: usize = 11;

/// Signed fixed-point number: `(-1)^neg * mag / 2^(32*frac)`, little-endian 32-bit limbs.
#[derive(Clone, Debug)]
struct Big {
    neg: bool,
    mag: Vec<u32>,
    frac: usize,
}

fn cmp_mag(a: &[u32], b: &[u32]) -> Ordering {
    debug_assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().rev().zip(b.iter().rev()) {
        match x.cmp(y) {
            Ordering::Equal => {}
            o => return o,
        }
    }
    Ordering::Equal
}

fn add_mag(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut out = Vec::with_capacity(a.len());
    let mut carry = 0u64;
    for (x, y) in a.iter().zip(b) {
        let s = *x as u64 + *y as u64 + carry;
        out.push(s as u32);
        carry = s >> 32;
    }
    assert_eq!(carry, 0, "Big overflow");
    out
}

/// a - b for a >= b
fn sub_mag(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut out = Vec::with_capacity(a.len());
    let mut borrow = 0i64;
    for (x, y) in a.iter().zip(b) {
        let mut d = *x as i64 - *y as i64 - borrow;
        borrow = 0;
        if d < 0 {
            d += 1 << 32;
            borrow = 1;
        }
        out.push(d as u32);
    }
    debug_assert_eq!(borrow, 0);
    out
}

impl Big {
    fn zero(len: usize, frac: usize) -> Big {
        Big {
            neg: false,
            mag: vec![0; len],
            frac,
        }
    }
    fn one(len: usize, frac: usize) -> Big {
        let mut b = Big::zero(len, frac);
        b.mag[frac] = 1;
        b
    }
    fn is_zero(&self) -> bool {
        self.mag.iter().all(|&l| l == 0)
    }
    fn set_bit(&mut self, i: usize) {
        self.mag[i / 32] |= 1 << (i % 32);
    }
    fn bit(&self, i: usize) -> bool {
        (self.mag[i / 32] >> (i % 32)) & 1 == 1
    }
    /// Exact for values representable with `frac` fractional limbs; lower bits are truncated.
    fn from_f64(x: f64, len: usize, frac: usize) -> Big {
        let mut b = Big::zero(len, frac);
        let bits = x.to_bits();
        b.neg = bits >> 63 == 1;
        let biased = ((bits >> 52) & 0x7ff) as i64;
        let field = bits & ((1 << 52) - 1);
        let (m, e) = if biased == 0 {
            (field, -1074)
        } else {
            (field | (1 << 52), biased - 1075)
        };
        let shift = e + 32 * frac as i64;
        for i in 0..53 {
            let pos = i as i64 + shift;
            if (m >> i) & 1 == 1 && pos >= 0 {
                assert!((pos as usize) < 32 * len, "Big overflow");
                b.set_bit(pos as usize);
            }
        }
        b
    }
    fn dd(v: Dd, len: usize, frac: usize) -> Big {
        Big::from_f64(v.hi, len, frac).add(&Big::from_f64(v.lo, len, frac))
    }
    /// Changes the format, truncating low limbs; high limbs dropped must be zero.
    fn reformat(&self, len: usize, frac: usize) -> Big {
        let mut b = Big::zero(len, frac);
        b.neg = self.neg;
        for (i, &l) in self.mag.iter().enumerate() {
            let j = i as i64 - self.frac as i64 + frac as i64;
            if j >= 0 && (j as usize) < len {
                b.mag[j as usize] = l;
            } else if j >= len as i64 {
                assert_eq!(l, 0, "Big overflow");
            }
        }
        b
    }
    fn neg(mut self) -> Big {
        self.neg = !self.neg;
        self
    }
    fn add(&self, o: &Big) -> Big {
        debug_assert_eq!((self.frac, self.mag.len()), (o.frac, o.mag.len()));
        if self.neg == o.neg {
            return Big {
                neg: self.neg,
                mag: add_mag(&self.mag, &o.mag),
                frac: self.frac,
            };
        }
        let (neg, mag) = match cmp_mag(&self.mag, &o.mag) {
            Ordering::Less => (o.neg, sub_mag(&o.mag, &self.mag)),
            _ => (self.neg, sub_mag(&self.mag, &o.mag)),
        };
        Big {
            neg,
            mag,
            frac: self.frac,
        }
    }
    fn sub(&self, o: &Big) -> Big {
        self.add(&o.clone().neg())
    }
    /// Truncating fixed-point product.
    fn mul(&self, o: &Big) -> Big {
        let n = self.mag.len();
        let mut prod = vec![0u32; 2 * n];
        for (i, &a) in self.mag.iter().enumerate() {
            if a == 0 {
                continue;
            }
            let mut carry = 0u64;
            for (j, &b) in o.mag.iter().enumerate() {
                let t = a as u64 * b as u64 + prod[i + j] as u64 + carry;
                prod[i + j] = t as u32;
                carry = t >> 32;
            }
            prod[i + n] = carry as u32;
        }
        assert!(
            prod[self.frac + n..].iter().all(|&l| l == 0),
            "Big overflow"
        );
        Big {
            neg: self.neg != o.neg,
            mag: prod[self.frac..self.frac + n].to_vec(),
            frac: self.frac,
        }
    }
    fn mul_u32(&self, d: u32) -> Big {
        let mut b = self.clone();
        let mut carry = 0u64;
        for l in &mut b.mag {
            let t = *l as u64 * d as u64 + carry;
            *l = t as u32;
            carry = t >> 32;
        }
        assert_eq!(carry, 0, "Big overflow");
        b
    }
    /// Truncating division by a small integer.
    fn div_u32(&self, d: u32) -> Big {
        let mut b = self.clone();
        let mut rem = 0u64;
        for l in b.mag.iter_mut().rev() {
            let cur = (rem << 32) | *l as u64;
            *l = (cur / d as u64) as u32;
            rem = cur % d as u64;
        }
        b
    }
    fn shl(&self, n: usize) -> Big {
        let mut b = Big::zero(self.mag.len(), self.frac);
        b.neg = self.neg;
        let (limbs, bits) = (n / 32, n % 32);
        for i in (0..self.mag.len()).rev() {
            let v = (self.mag[i] as u64) << bits;
            if v == 0 {
                continue;
            }
            let hi = (v >> 32) as u32;
            assert!(
                i + limbs + usize::from(hi != 0) < self.mag.len(),
                "Big overflow"
            );
            b.mag[i + limbs] |= v as u32;
            if hi != 0 {
                b.mag[i + limbs + 1] |= hi;
            }
        }
        b
    }
    /// Correctly rounded conversion (round half to even) of the stored value.
    fn to_f64(&self) -> f64 {
        let Some(top_limb) = self.mag.iter().rposition(|&l| l != 0) else {
            return 0.0;
        };
        let top = top_limb * 32 + 31 - self.mag[top_limb].leading_zeros() as usize;
        assert!(top >= 53, "Big::to_f64 needs at least 54 significant bits");
        let mut m = 0u64;
        for i in 0..53 {
            if self.bit(top - i) {
                m |= 1 << (52 - i);
            }
        }
        let round = self.bit(top - 53);
        let sticky = (0..top - 53).any(|i| self.bit(i));
        if round && (sticky || m & 1 == 1) {
            m += 1;
        }
        let e = top as i64 - 52 - 32 * self.frac as i64;
        let v = m as f64 * pow2(e);
        if self.neg {
            -v
        } else {
            v
        }
    }
}

fn pow2(e: i64) -> f64 {
    assert!((-1022..=1023).contains(&e));
    f64::from_bits(((e + 1023) as u64) << 52)
}

/// atan(1/n) with `frac` fractional limbs (truncation error a few hundred ulps).
fn atan_inv(n: u32, len: usize, frac: usize) -> Big {
    let mut p = Big::one(len, frac).div_u32(n);
    let mut sum = p.clone();
    let mut k = 1u32;
    loop {
        p = p.div_u32(n * n);
        if p.is_zero() {
            return sum;
        }
        let t = p.div_u32(2 * k + 1);
        sum = if k % 2 == 1 { sum.sub(&t) } else { sum.add(&t) };
        k += 1;
    }
}

/// pi with `frac` fractional limbs (Machin: pi = 16 atan(1/5) - 4 atan(1/239)), error < 2^-(32 frac - 1).
fn pi_big(frac: usize) -> Big {
    let f = frac + 2;
    let pi = atan_inv(5, f + 1, f)
        .mul_u32(16)
        .sub(&atan_inv(239, f + 1, f).mul_u32(4));
    pi.reformat(frac + 1, frac)
}

/// pi with RED_FRAC + 1 fractional limbs, cached (enough for every |x| < 2^32).
fn pi_small() -> &'static Big {
    static PI: OnceLock<Big> = OnceLock::new();
    PI.get_or_init(|| pi_big(RED_FRAC + 1))
}

/// Exact reduction of |x|: returns (k mod 4, r) with |x| = k*pi/2 + r, |r| <= pi/4, r in series format.
fn reduce_big(ax: f64) -> (u32, Big) {
    let ex = if ax < 1.0 {
        0
    } else {
        ((ax.to_bits() >> 52) as i64 - 1023) as usize
    };
    // x < 2^(ex+1); the shifted divisor reaches 2^(ex+1) * pi/2 < 2^(ex+3)
    let frac = RED_FRAC + ex.div_ceil(32);
    let len = frac + (ex + 3) / 32 + 1;
    let pi = if ex < 32 {
        pi_small().clone()
    } else {
        pi_big(frac + 1)
    };
    let pio2 = pi.div_u32(2).reformat(len, frac);
    let mut r = Big::from_f64(ax, len, frac);
    let mut q = 0u32;
    for i in (0..=ex + 1).rev() {
        let t = pio2.shl(i);
        if cmp_mag(&r.mag, &t.mag) != Ordering::Less {
            r = r.sub(&t);
            if i < 2 {
                q |= 1 << i;
            }
        }
    }
    if cmp_mag(&r.mag, &pio2.div_u32(2).mag) == Ordering::Greater {
        r = r.sub(&pio2);
        q += 1;
    }
    (q % 4, r.reformat(SERIES_FRAC + 1, SERIES_FRAC))
}

/// Taylor series for sin and cos of a reduced argument.
fn sin_cos_big(r: &Big) -> (Big, Big) {
    let r2 = r.mul(r);
    let series = |first: Big, mut n: u32| {
        let (mut term, mut sum) = (first.clone(), first);
        loop {
            term = term.mul(&r2).div_u32((n + 1) * (n + 2)).neg();
            n += 2;
            if term.is_zero() {
                return sum;
            }
            sum = sum.add(&term);
        }
    };
    let one = Big::one(r.mag.len(), r.frac);
    (series(r.clone(), 1), series(one, 0))
}

/// Slow, exact-reduction sin and cos (both correctly rounded); `x` finite, `|x| >= 2^-27`.
fn slow_sin_cos(x: f64) -> (f64, f64) {
    let (q, r) = reduce_big(x.abs());
    let (s, c) = sin_cos_big(&r);
    let (s, c) = match q {
        0 => (s, c),
        1 => (c, s.neg()),
        2 => (s.neg(), c.neg()),
        _ => (c.neg(), s),
    };
    let sv = if s.is_zero() { 0.0 } else { s.to_f64() };
    let sv = if x < 0.0 { -sv } else { sv };
    (sv, c.to_f64())
}

fn slow_acos(case: &AcosCase, y0: Dd) -> f64 {
    let (len, frac) = (SERIES_FRAC + 1, SERIES_FRAC);
    // asin argument: refine the double-double square root by two Newton steps
    let z = match case.kind {
        AcosKind::Mid => Big::from_f64(case.z.hi, len, frac),
        AcosKind::Pos | AcosKind::Neg => {
            let t = Big::from_f64(case.t, len, frac);
            let mut s = Big::dd(case.z, len, frac);
            if case.t != 0.0 {
                let inv = Big::from_f64(0.5 / case.z.hi, len, frac);
                for _ in 0..2 {
                    s = s.add(&t.sub(&s.mul(&s)).mul(&inv));
                }
            }
            s
        }
    };
    // asin(z) by Newton on sin
    let mut y = Big::dd(y0, len, frac);
    for _ in 0..2 {
        let (s, c) = sin_cos_big(&y);
        let inv = Big::from_f64(1.0 / c.to_f64(), len, frac);
        y = y.add(&z.sub(&s).mul(&inv));
    }
    let pi = pi_small().reformat(len, frac);
    let v = match case.kind {
        AcosKind::Mid => pi.div_u32(2).sub(&y),
        AcosKind::Pos => y.mul_u32(2),
        AcosKind::Neg => pi.sub(&y.mul_u32(2)),
    };
    v.to_f64()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Deterministic xorshift64* stream.
    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 >> 12;
            self.0 ^= self.0 << 25;
            self.0 ^= self.0 >> 27;
            self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
        }
        fn unit(&mut self) -> f64 {
            (self.next() >> 11) as f64 / (1u64 << 53) as f64
        }
    }

    #[test]
    fn constants_match_machin_pi() {
        let (len, frac) = (12, 11);
        let pi = pi_big(frac).reformat(len, frac);
        let pio2 = pi.div_u32(2);
        let split = [PIO2_1, PIO2_2, PIO2_3, PIO2_3T]
            .iter()
            .fold(Big::zero(len, frac), |acc, &p| {
                acc.add(&Big::from_f64(p, len, frac))
            });
        let diff = pio2.sub(&split);
        let bound = Big::from_f64(PIO2_SPLIT_ERR, len, frac);
        assert_eq!(cmp_mag(&diff.mag, &bound.mag), Ordering::Less);
        assert_eq!(pi.to_f64(), std::f64::consts::PI);
        for (dd, exact) in [(PI_DD, pi.clone()), (PIO2_DD, pio2)] {
            let d = Big::dd(dd, len, frac).sub(&exact);
            let b = Big::from_f64(1e-32, len, frac); // dd constants are good to ~2^-107
            assert_eq!(cmp_mag(&d.mag, &b.mag), Ordering::Less);
        }
        // Machin pi against a few known hex digits of pi: 3.243F6A8885A308D313198A2E03707344A...
        assert_eq!(pi.mag[frac], 3);
        assert_eq!(pi.mag[frac - 1], 0x243F_6A88);
        assert_eq!(pi.mag[frac - 2], 0x85A3_08D3);
        assert_eq!(pi.mag[frac - 3], 0x1319_8A2E);
        assert_eq!(pi.mag[frac - 4], 0x0370_7344);
    }

    #[test]
    fn special_values() {
        assert!(
            sin(f64::NAN).is_nan()
                && sin(f64::INFINITY).is_nan()
                && sin(f64::NEG_INFINITY).is_nan()
        );
        assert!(cos(f64::NAN).is_nan() && cos(f64::INFINITY).is_nan());
        assert!(
            acos(f64::NAN).is_nan() && acos(1.0 + f64::EPSILON).is_nan() && acos(-2.0).is_nan()
        );
        assert_eq!(sin(0.0).to_bits(), 0.0f64.to_bits());
        assert_eq!(sin(-0.0).to_bits(), (-0.0f64).to_bits());
        assert_eq!(cos(0.0), 1.0);
        assert_eq!(cos(-0.0), 1.0);
        assert_eq!(acos(1.0).to_bits(), 0.0f64.to_bits());
        assert_eq!(acos(-1.0), std::f64::consts::PI);
        assert_eq!(acos(0.0), std::f64::consts::FRAC_PI_2);
        assert_eq!(acos(-0.0), std::f64::consts::FRAC_PI_2);
        assert_eq!(sin(f64::MIN_POSITIVE / 4.0), f64::MIN_POSITIVE / 4.0);
        assert_eq!(sin(1e-10), 1e-10);
        assert_eq!(cos(1e-10), 1.0);
    }

    /// Fast path vs slow path, and both vs glibc, on random and edge arguments. Prints the counts.
    #[test]
    fn random_oracle_sin_cos() {
        let mut rng = Rng(0x7e57_15a0_7e57_15a0);
        let mut args: Vec<f64> = (0..100_000)
            .map(|_| (rng.unit() * 2.0 - 1.0) * 4.0 * std::f64::consts::PI)
            .collect();
        // near multiples of pi/2 (the hardest reductions) and a few tiny/huge/edge values
        for k in -8i32..=8 {
            let m = k as f64 * std::f64::consts::FRAC_PI_2;
            let mut v = m;
            for _ in 0..4 {
                args.push(v);
                v = f64::from_bits(v.to_bits() + 1);
            }
            let mut v = m;
            for _ in 0..4 {
                args.push(v);
                v = f64::from_bits(v.to_bits().wrapping_sub(1));
            }
        }
        args.extend([
            2f64.powi(-26),
            2f64.powi(-27),
            -2f64.powi(-26) * 1.5,
            1e-9,
            0.5,
            1.0,
            2.0,
            3.0,
            1e6,
            1e22,
            1e300,
            f64::MAX,
            -f64::MAX,
            std::f64::consts::TAU,
        ]);
        let (mut fallback, mut glibc_diff, mut max_rel) = (0usize, 0usize, 0f64);
        for &x in &args {
            if !x.is_finite() || x.abs() < TINY_COS {
                continue;
            }
            let (es, ec) = slow_sin_cos(x);
            for (want_cos, exact, got) in [(false, es, sin(x)), (true, ec, cos(x))] {
                assert_eq!(got.to_bits(), exact.to_bits(), "x={x:e} cos={want_cos}");
                if x.abs() < FAST_LIMIT {
                    if fast_trig(x, want_cos).is_none() {
                        fallback += 1;
                    }
                    // measured error of the double-double series vs the big series
                    let (q, r, _) = reduce_dd(x);
                    if q == 0 && !want_cos && x.abs() > 0.1 && x.abs() < 0.78 {
                        let (s, _) = sin_cos_dd(r);
                        let big = sin_cos_big(&Big::from_f64(x, 9, 8)).0;
                        let d = Big::dd(s, 9, 8).sub(&big).to_f64_or_zero();
                        max_rel = max_rel.max((d / s.hi).abs());
                    }
                }
                let lib = if want_cos { x.cos() } else { x.sin() };
                if lib.to_bits() != exact.to_bits() {
                    glibc_diff += 1;
                    if glibc_diff <= 20 {
                        println!("platform libm differs: x={x:e} cos={want_cos} libm={lib:e} exact={exact:e}");
                    }
                }
            }
        }
        println!(
            "sin/cos oracle: {} args x2 functions, fast-path fallbacks {fallback}, platform libm mismatches {glibc_diff}, max series rel err {max_rel:e}",
            args.len()
        );
        assert!(max_rel < SERIES_REL_ERR / 16.0, "series error {max_rel:e}");
    }

    #[test]
    fn random_oracle_acos() {
        let mut rng = Rng(0xac05_ac05_0015_0a00);
        let mut args: Vec<f64> = (0..20_000).map(|_| rng.unit() * 2.0 - 1.0).collect();
        for k in 0..8 {
            let d = f64::EPSILON * k as f64;
            args.extend([
                1.0 - d / 2.0,
                -1.0 + d / 2.0,
                0.5 + d,
                0.5 - d,
                -0.5 + d,
                -0.5 - d,
            ]);
        }
        args.extend([0.2, 1e-300, -1e-300, 0.1, 0.9]);
        let (mut fallback, mut lib_diff) = (0usize, 0usize);
        for &x in &args {
            let case = AcosCase::new(x);
            let y = asin_dd(case.z);
            let exact = slow_acos(&case, y);
            if x != 1.0 {
                assert_eq!(acos(x).to_bits(), exact.to_bits(), "x={x:e}");
                if round_checked(case.combine_dd(y), ACOS_REL_ERR).is_none() {
                    fallback += 1;
                }
            }
            if x.acos().to_bits() != exact.to_bits() {
                lib_diff += 1;
                println!(
                    "platform libm differs: acos({x:e}) libm={:e} exact={exact:e}",
                    x.acos()
                );
            }
        }
        println!(
            "acos oracle: {} args, fast-path fallbacks {fallback}, platform libm mismatches {lib_diff}",
            args.len()
        );
    }

    impl Big {
        /// to_f64, but values below 2^-(32 frac - 64) (too few bits to round) count as zero.
        fn to_f64_or_zero(&self) -> f64 {
            match self.mag.iter().rposition(|&l| l != 0) {
                Some(t) if t >= 2 => self.to_f64(),
                _ => 0.0,
            }
        }
    }
}
