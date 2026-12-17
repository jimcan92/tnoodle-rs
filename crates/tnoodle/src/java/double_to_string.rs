//! `Double.toString(double)` exactly as JDK 17 implements it
//! (`jdk.internal.math.FloatingDecimal.toJavaFormatString`). This is NOT the
//! shortest round-trip representation (that arrived in JDK 19): JDK 17 sometimes
//! prints extra digits, e.g. `2.0E-3` vs `0.002` rules and `1.0E23` quirks.
//! FDBigInteger is replaced by an exact arbitrary-precision integer; every
//! operation used by `dtoa` is mathematically exact in the JDK as well.
//! Integer arithmetic of the int/long fast paths wraps exactly like Java.

const EXP_SHIFT: i32 = 52;
const FRACT_HOB: u64 = 1 << EXP_SHIFT;
const EXP_ONE: u64 = 1023 << EXP_SHIFT;
const SIGN_BIT_MASK: u64 = 0x8000_0000_0000_0000;
const EXP_BIT_MASK: u64 = 0x7FF0_0000_0000_0000;
const SIGNIF_BIT_MASK: u64 = 0x000F_FFFF_FFFF_FFFF;
const EXP_BIAS: i32 = 1023;
const MAX_SMALL_BIN_EXP: i32 = 62;
const MIN_SMALL_BIN_EXP: i32 = -(63 / 3);

const SMALL_5_POW: [i32; 14] = {
    let mut t = [1i32; 14];
    let mut i = 1;
    while i < 14 {
        t[i] = t[i - 1] * 5;
        i += 1;
    }
    t
};
const LONG_5_POW: [i64; 27] = {
    let mut t = [1i64; 27];
    let mut i = 1;
    while i < 27 {
        t[i] = t[i - 1] * 5;
        i += 1;
    }
    t
};
const N_5_BITS: [i32; 27] = [
    0, 3, 5, 7, 10, 12, 14, 17, 19, 21, 24, 26, 28, 31, 33, 35, 38, 40, 42, 45, 47, 49, 52, 54, 56,
    59, 61,
];
const INSIGNIFICANT_DIGITS_NUMBER: [i32; 64] = [
    0, 0, 0, 0, 1, 1, 1, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 5, 5, 5, 6, 6, 6, 6, 7, 7, 7, 8, 8, 8, 9, 9,
    9, 9, 10, 10, 10, 11, 11, 11, 12, 12, 12, 12, 13, 13, 13, 14, 14, 14, 15, 15, 15, 15, 16, 16,
    16, 17, 17, 17, 18, 18, 18, 19,
];

/// Java `Double.toString(d)` / `String.valueOf(d)` / `"" + d` (JDK 17).
pub fn java_double_to_string(d: f64) -> String {
    let d_bits = d.to_bits();
    let is_negative = d_bits & SIGN_BIT_MASK != 0;
    let mut fract_bits = d_bits & SIGNIF_BIT_MASK;
    let mut bin_exp = ((d_bits & EXP_BIT_MASK) >> EXP_SHIFT) as i32;
    if bin_exp == (EXP_BIT_MASK >> EXP_SHIFT) as i32 {
        return if fract_bits == 0 {
            if is_negative { "-Infinity" } else { "Infinity" }.into()
        } else {
            "NaN".into()
        };
    }
    let n_significant_bits;
    if bin_exp == 0 {
        if fract_bits == 0 {
            return if is_negative { "-0.0" } else { "0.0" }.into();
        }
        let leading_zeros = fract_bits.leading_zeros() as i32;
        let shift = leading_zeros - (63 - EXP_SHIFT);
        fract_bits <<= shift;
        bin_exp = 1 - shift;
        n_significant_bits = 64 - leading_zeros;
    } else {
        fract_bits |= FRACT_HOB;
        n_significant_bits = EXP_SHIFT + 1;
    }
    bin_exp -= EXP_BIAS;
    let mut buf = Buffer::new(is_negative);
    buf.dtoa(bin_exp, fract_bits, n_significant_bits);
    buf.get_chars()
}

struct Buffer {
    is_negative: bool,
    dec_exponent: i32,
    first_digit_index: usize,
    n_digits: usize,
    digits: [u8; 20],
}

impl Buffer {
    fn new(is_negative: bool) -> Self {
        Self {
            is_negative,
            dec_exponent: 0,
            first_digit_index: 0,
            n_digits: 0,
            digits: [b'0'; 20],
        }
    }

    fn develop_long_digits(&mut self, mut dec_exponent: i32, mut lvalue: i64, insignificant: i32) {
        if insignificant != 0 {
            let pow10 = LONG_5_POW[insignificant as usize] << insignificant;
            let residue = lvalue % pow10;
            lvalue /= pow10;
            dec_exponent += insignificant;
            if residue >= (pow10 >> 1) {
                lvalue += 1;
            }
        }
        let mut digitno = self.digits.len() - 1;
        // The int and long branches of the JDK are the same algorithm.
        let mut c = (lvalue % 10) as u8;
        lvalue /= 10;
        while c == 0 {
            dec_exponent += 1;
            c = (lvalue % 10) as u8;
            lvalue /= 10;
        }
        while lvalue != 0 {
            self.digits[digitno] = b'0' + c;
            digitno -= 1;
            dec_exponent += 1;
            c = (lvalue % 10) as u8;
            lvalue /= 10;
        }
        self.digits[digitno] = b'0' + c;
        self.dec_exponent = dec_exponent + 1;
        self.first_digit_index = digitno;
        self.n_digits = self.digits.len() - digitno;
    }

    fn dtoa(&mut self, bin_exp: i32, mut fract_bits: u64, n_significant_bits: i32) {
        let tail_zeros = fract_bits.trailing_zeros() as i32;
        let n_fract_bits = EXP_SHIFT + 1 - tail_zeros;
        let n_tiny_bits = 0.max(n_fract_bits - bin_exp - 1);
        if (MIN_SMALL_BIN_EXP..=MAX_SMALL_BIN_EXP).contains(&bin_exp)
            && (n_tiny_bits as usize) < LONG_5_POW.len()
            && n_fract_bits + N_5_BITS[n_tiny_bits as usize] < 64
            && n_tiny_bits == 0
        {
            let insignificant = if bin_exp > n_significant_bits {
                insignificant_digits_for_pow2(bin_exp - n_significant_bits - 1)
            } else {
                0
            };
            if bin_exp >= EXP_SHIFT {
                fract_bits <<= bin_exp - EXP_SHIFT;
            } else {
                fract_bits >>= EXP_SHIFT - bin_exp;
            }
            self.develop_long_digits(0, fract_bits as i64, insignificant);
            return;
        }

        let mut dec_exp = estimate_dec_exp(fract_bits, bin_exp);
        let b5 = 0.max(-dec_exp);
        let mut b2 = b5 + n_tiny_bits + bin_exp;
        let s5 = 0.max(dec_exp);
        let mut s2 = s5 + n_tiny_bits;
        let m5 = b5;
        let mut m2 = b2 - n_significant_bits;

        fract_bits >>= tail_zeros;
        b2 -= n_fract_bits - 1;
        let common2factor = b2.min(s2);
        b2 -= common2factor;
        s2 -= common2factor;
        m2 -= common2factor;
        if n_fract_bits == 1 {
            m2 -= 1;
        }
        if m2 < 0 {
            b2 -= m2;
            s2 -= m2;
            m2 = 0;
        }

        let mut ndigit = 0usize;
        let mut low;
        let mut high;
        let low_digit_difference: i64;
        let n5 = |p: i32| -> i32 {
            if (p as usize) < N_5_BITS.len() {
                N_5_BITS[p as usize]
            } else {
                p * 3
            }
        };
        let b_bits = n_fract_bits + b2 + n5(b5);
        let ten_s_bits = s2 + 1 + n5(s5 + 1);
        // "Java spec sez that we always have at least one digit after the ."
        let e_form = |dec_exp: i32| !(-3..8).contains(&dec_exp);
        if b_bits < 64 && ten_s_bits < 64 {
            if b_bits < 32 && ten_s_bits < 32 {
                let mut b = (fract_bits as i32)
                    .wrapping_mul(SMALL_5_POW[b5 as usize])
                    .wrapping_shl(b2 as u32);
                let s = SMALL_5_POW[s5 as usize].wrapping_shl(s2 as u32);
                let mut m = SMALL_5_POW[m5 as usize].wrapping_shl(m2 as u32);
                let tens = s.wrapping_mul(10);
                let mut q = b / s;
                b = 10i32.wrapping_mul(b % s);
                m = m.wrapping_mul(10);
                low = b < m;
                high = b.wrapping_add(m) > tens;
                if q == 0 && !high {
                    dec_exp -= 1;
                } else {
                    self.digits[ndigit] = b'0' + q as u8;
                    ndigit += 1;
                }
                if e_form(dec_exp) {
                    high = false;
                    low = false;
                }
                while !low && !high {
                    q = b / s;
                    b = 10i32.wrapping_mul(b % s);
                    m = m.wrapping_mul(10);
                    if m > 0 {
                        low = b < m;
                        high = b.wrapping_add(m) > tens;
                    } else {
                        low = true;
                        high = true;
                    }
                    self.digits[ndigit] = b'0' + q as u8;
                    ndigit += 1;
                }
                low_digit_difference = (b.wrapping_shl(1)).wrapping_sub(tens) as i64;
            } else {
                let mut b = (fract_bits as i64)
                    .wrapping_mul(LONG_5_POW[b5 as usize])
                    .wrapping_shl(b2 as u32);
                let s = LONG_5_POW[s5 as usize].wrapping_shl(s2 as u32);
                let mut m = LONG_5_POW[m5 as usize].wrapping_shl(m2 as u32);
                let tens = s.wrapping_mul(10);
                let mut q = (b / s) as i32;
                b = 10i64.wrapping_mul(b % s);
                m = m.wrapping_mul(10);
                low = b < m;
                high = b.wrapping_add(m) > tens;
                if q == 0 && !high {
                    dec_exp -= 1;
                } else {
                    self.digits[ndigit] = b'0' + q as u8;
                    ndigit += 1;
                }
                if e_form(dec_exp) {
                    high = false;
                    low = false;
                }
                while !low && !high {
                    q = (b / s) as i32;
                    b = 10i64.wrapping_mul(b % s);
                    m = m.wrapping_mul(10);
                    if m > 0 {
                        low = b < m;
                        high = b.wrapping_add(m) > tens;
                    } else {
                        low = true;
                        high = true;
                    }
                    self.digits[ndigit] = b'0' + q as u8;
                    ndigit += 1;
                }
                low_digit_difference = (b.wrapping_shl(1)).wrapping_sub(tens);
            }
        } else {
            // FDBigInteger path. The common normalisation shift of the JDK
            // scales S, B, M and 10S alike and cannot change any comparison.
            let s_val = BigUint::pow52(s5, s2);
            let mut b_val = BigUint::from_u64(fract_bits).mul_pow52(b5, b2);
            let mut m_val = BigUint::pow52(m5 + 1, m2 + 1);
            let ten_s_val = BigUint::pow52(s5 + 1, s2 + 1);
            let mut q = b_val.quo_rem_iteration(&s_val);
            low = b_val < m_val;
            high = b_val.add(&m_val) >= ten_s_val;
            if q == 0 && !high {
                dec_exp -= 1;
            } else {
                self.digits[ndigit] = b'0' + q as u8;
                ndigit += 1;
            }
            if e_form(dec_exp) {
                high = false;
                low = false;
            }
            while !low && !high {
                q = b_val.quo_rem_iteration(&s_val);
                m_val = m_val.mul_small(10);
                low = b_val < m_val;
                high = b_val.add(&m_val) >= ten_s_val;
                self.digits[ndigit] = b'0' + q as u8;
                ndigit += 1;
            }
            low_digit_difference = if high && low {
                b_val = b_val.mul_small(2);
                match b_val.cmp(&ten_s_val) {
                    std::cmp::Ordering::Less => -1,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                }
            } else {
                0
            };
        }
        self.dec_exponent = dec_exp + 1;
        self.first_digit_index = 0;
        self.n_digits = ndigit;
        if high {
            if low {
                if low_digit_difference == 0 {
                    if self.digits[self.first_digit_index + self.n_digits - 1] & 1 != 0 {
                        self.roundup();
                    }
                } else if low_digit_difference > 0 {
                    self.roundup();
                }
            } else {
                self.roundup();
            }
        }
    }

    fn roundup(&mut self) {
        let mut i = self.first_digit_index + self.n_digits - 1;
        let mut q = self.digits[i];
        if q == b'9' {
            while q == b'9' && i > self.first_digit_index {
                self.digits[i] = b'0';
                i -= 1;
                q = self.digits[i];
            }
            if q == b'9' {
                self.dec_exponent += 1;
                self.digits[self.first_digit_index] = b'1';
                return;
            }
        }
        self.digits[i] = q + 1;
    }

    fn get_chars(&self) -> String {
        let digits = &self.digits[self.first_digit_index..self.first_digit_index + self.n_digits];
        let n_digits = self.n_digits;
        let dec_exponent = self.dec_exponent;
        let mut out = String::with_capacity(26);
        if self.is_negative {
            out.push('-');
        }
        let push = |out: &mut String, d: &[u8]| out.extend(d.iter().map(|&c| c as char));
        if dec_exponent > 0 && dec_exponent < 8 {
            let char_length = n_digits.min(dec_exponent as usize);
            push(&mut out, &digits[..char_length]);
            if char_length < dec_exponent as usize {
                for _ in 0..dec_exponent as usize - char_length {
                    out.push('0');
                }
                out.push_str(".0");
            } else {
                out.push('.');
                if char_length < n_digits {
                    push(&mut out, &digits[char_length..]);
                } else {
                    out.push('0');
                }
            }
        } else if dec_exponent <= 0 && dec_exponent > -3 {
            out.push_str("0.");
            for _ in 0..-dec_exponent {
                out.push('0');
            }
            push(&mut out, digits);
        } else {
            out.push(digits[0] as char);
            out.push('.');
            if n_digits > 1 {
                push(&mut out, &digits[1..]);
            } else {
                out.push('0');
            }
            out.push('E');
            let e = if dec_exponent <= 0 {
                out.push('-');
                -dec_exponent + 1
            } else {
                dec_exponent - 1
            };
            out.push_str(&e.to_string());
        }
        out
    }
}

fn insignificant_digits_for_pow2(p2: i32) -> i32 {
    if p2 > 1 && (p2 as usize) < INSIGNIFICANT_DIGITS_NUMBER.len() {
        INSIGNIFICANT_DIGITS_NUMBER[p2 as usize]
    } else {
        0
    }
}

// The JDK's truncated log10(2) literal must be kept as is: `LOG10_2` differs
// and would change the estimate.
#[allow(clippy::approx_constant)]
fn estimate_dec_exp(fract_bits: u64, bin_exp: i32) -> i32 {
    let d2 = f64::from_bits(EXP_ONE | (fract_bits & SIGNIF_BIT_MASK));
    let d = (d2 - 1.5) * 0.289529654 + 0.176091259 + bin_exp as f64 * 0.301029995663981;
    let d_bits = d.to_bits();
    let exponent = ((d_bits & EXP_BIT_MASK) >> EXP_SHIFT) as i32 - EXP_BIAS;
    let is_negative = d_bits & SIGN_BIT_MASK != 0;
    if (0..52).contains(&exponent) {
        let mask = SIGNIF_BIT_MASK >> exponent;
        let r = (((d_bits & SIGNIF_BIT_MASK) | FRACT_HOB) >> (EXP_SHIFT - exponent)) as i32;
        if is_negative {
            if mask & d_bits == 0 {
                -r
            } else {
                -r - 1
            }
        } else {
            r
        }
    } else if exponent < 0 {
        if d_bits & !SIGN_BIT_MASK == 0 {
            0
        } else if is_negative {
            -1
        } else {
            0
        }
    } else {
        d as i32
    }
}

/// Minimal exact unsigned big integer (little-endian u32 words, no trailing zero words).
#[derive(Clone, Debug, PartialEq, Eq)]
struct BigUint(Vec<u32>);

impl BigUint {
    fn from_u64(v: u64) -> Self {
        let mut r = Self(vec![v as u32, (v >> 32) as u32]);
        r.trim();
        r
    }
    fn trim(&mut self) {
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
    }
    fn mul_small(&self, m: u32) -> Self {
        let mut carry = 0u64;
        let mut out = Vec::with_capacity(self.0.len() + 1);
        for &w in &self.0 {
            let v = w as u64 * m as u64 + carry;
            out.push(v as u32);
            carry = v >> 32;
        }
        if carry != 0 {
            out.push(carry as u32);
        }
        let mut r = Self(out);
        r.trim();
        r
    }
    fn shl(&self, n: i32) -> Self {
        assert!(n >= 0);
        if self.0.is_empty() {
            return self.clone();
        }
        let (words, bits) = ((n / 32) as usize, (n % 32) as u32);
        let mut out = vec![0u32; words];
        let mut carry = 0u32;
        for &w in &self.0 {
            if bits == 0 {
                out.push(w);
            } else {
                out.push((w << bits) | carry);
                carry = w >> (32 - bits);
            }
        }
        if carry != 0 {
            out.push(carry);
        }
        Self(out)
    }
    fn mul_pow52(&self, p5: i32, p2: i32) -> Self {
        let mut r = self.clone();
        for _ in 0..p5 {
            r = r.mul_small(5);
        }
        r.shl(p2)
    }
    fn pow52(p5: i32, p2: i32) -> Self {
        Self::from_u64(1).mul_pow52(p5, p2)
    }
    fn add(&self, o: &Self) -> Self {
        let n = self.0.len().max(o.0.len());
        let mut out = Vec::with_capacity(n + 1);
        let mut carry = 0u64;
        for i in 0..n {
            let v = *self.0.get(i).unwrap_or(&0) as u64 + *o.0.get(i).unwrap_or(&0) as u64 + carry;
            out.push(v as u32);
            carry = v >> 32;
        }
        if carry != 0 {
            out.push(carry as u32);
        }
        Self(out)
    }
    /// self -= o; requires self >= o.
    fn sub_assign(&mut self, o: &Self) {
        let mut borrow = 0i64;
        for i in 0..self.0.len() {
            let v = self.0[i] as i64 - *o.0.get(i).unwrap_or(&0) as i64 - borrow;
            if v < 0 {
                self.0[i] = (v + (1i64 << 32)) as u32;
                borrow = 1;
            } else {
                self.0[i] = v as u32;
                borrow = 0;
            }
        }
        debug_assert_eq!(borrow, 0);
        self.trim();
    }
    /// FDBigInteger.quoRemIteration: q = self / s, self = (self % s) * 10.
    fn quo_rem_iteration(&mut self, s: &Self) -> u32 {
        let mut q = 0;
        while *self >= *s {
            self.sub_assign(s);
            q += 1;
        }
        *self = self.mul_small(10);
        q
    }
}

impl PartialOrd for BigUint {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for BigUint {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0
            .len()
            .cmp(&other.0.len())
            .then_with(|| self.0.iter().rev().cmp(other.0.iter().rev()))
    }
}

#[cfg(test)]
mod tests {
    use super::java_double_to_string as s;

    #[test]
    fn basic_values() {
        let cases: &[(f64, &str)] = &[
            (1.0, "1.0"),
            (0.0, "0.0"),
            (-0.0, "-0.0"),
            (0.001, "0.001"),
            (1.0e-4, "1.0E-4"),
            (1.0e7, "1.0E7"),
            (1234567.0, "1234567.0"),
            (99.99999999999999, "99.99999999999999"),
            (0.5, "0.5"),
            (-2.5, "-2.5"),
            (f64::NAN, "NaN"),
            (f64::INFINITY, "Infinity"),
            (f64::NEG_INFINITY, "-Infinity"),
            // JDK 17 is not shortest-repr (fixed in JDK 19).
            (1.0e23, "9.999999999999999E22"),
            (2.0e23, "1.9999999999999998E23"),
        ];
        for &(v, e) in cases {
            assert_eq!(s(v), e, "{v:e}");
        }
    }

    /// Generated by harness/oracles/DoubleToStringOracle.java on JDK 17.0.21.
    #[test]
    fn jdk17_oracle() {
        let data = include_str!("double_to_string_cases.txt");
        let mut n = 0;
        for line in data.lines() {
            let (bits, expected) = line.split_once(' ').unwrap();
            let v = f64::from_bits(u64::from_str_radix(bits, 16).unwrap());
            assert_eq!(s(v), expected, "bits {bits}");
            n += 1;
        }
        assert!(n > 8000);
    }
}
