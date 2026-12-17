//! JDK 17 java.util.Random and SUN SHA1PRNG compatibility.
mod sha1;
use sha1::sha1;

/// Object-safe JDK 17 `java.util.Random` operations. Invalid bounds panic,
/// corresponding to Java's IllegalArgumentException.
pub trait JavaRandom {
    /// Produce 1..=32 random bits, with Java's signed int representation.
    fn next(&mut self, bits: u32) -> i32;
    fn next_int(&mut self) -> i32 {
        self.next(32)
    }
    fn next_int_bound(&mut self, bound: i32) -> i32 {
        assert!(bound > 0, "bound must be positive");
        let m = bound - 1;
        let mut u = self.next(31);
        if bound & m == 0 {
            return ((bound as i64 * u as i64) >> 31) as i32;
        }
        loop {
            let r = u % bound;
            if u.wrapping_sub(r).wrapping_add(m) >= 0 {
                return r;
            }
            u = self.next(31);
        }
    }
    fn next_long(&mut self) -> i64 {
        ((self.next(32) as i64) << 32).wrapping_add(self.next(32) as i64)
    }
    fn next_boolean(&mut self) -> bool {
        self.next(1) != 0
    }
    fn next_double(&mut self) -> f64 {
        (((self.next(26) as i64) << 27) + self.next(27) as i64) as f64 / (1u64 << 53) as f64
    }
    fn next_float(&mut self) -> f32 {
        self.next(24) as f32 / (1u32 << 24) as f32
    }
    fn next_bytes(&mut self, bytes: &mut [u8]) {
        for chunk in bytes.chunks_mut(4) {
            let mut value = self.next_int();
            for byte in chunk {
                *byte = value as u8;
                value >>= 8;
            }
        }
    }
}

/// `java.util.Random(long)`'s scrambled 48-bit LCG.
#[derive(Clone, Debug)]
pub struct JdkRandom {
    seed: u64,
}
impl JdkRandom {
    pub fn new(seed: i64) -> Self {
        Self {
            seed: (seed as u64 ^ 0x5deece66d) & ((1 << 48) - 1),
        }
    }
}
impl JavaRandom for JdkRandom {
    fn next(&mut self, bits: u32) -> i32 {
        assert!((1..=32).contains(&bits));
        self.seed = self.seed.wrapping_mul(0x5deece66d).wrapping_add(11) & ((1 << 48) - 1);
        (self.seed >> (48 - bits)) as i32
    }
}

/// `sun.security.provider.SecureRandom`, seeded before first use.
#[derive(Clone)]
pub struct Sha1Prng {
    state: [u8; 20],
    remainder: [u8; 20],
    rem_count: usize,
}
impl Sha1Prng {
    pub fn seeded(seed: &[u8]) -> Self {
        Self {
            state: sha1(seed),
            remainder: [0; 20],
            rem_count: 0,
        }
    }
    /// Java engineSetSeed supplements the current state and discards leftovers.
    pub fn set_seed(&mut self, seed: &[u8]) {
        let mut input = self.state.to_vec();
        input.extend_from_slice(seed);
        self.state = sha1(&input);
        self.rem_count = 0;
    }
    fn update_state(&mut self, output: &[u8; 20]) {
        let mut carry = 1i32;
        let mut changed = false;
        for (state, out) in self.state.iter_mut().zip(output) {
            let value = *state as i8 as i32 + *out as i8 as i32 + carry;
            changed |= *state != value as u8;
            *state = value as u8;
            carry = value >> 8;
        }
        if !changed {
            self.state[0] = self.state[0].wrapping_add(1);
        }
    }
    /// Non-deterministic native-only seed using std's OS-seeded RandomState
    /// and time. This is for scrambles, not a cryptographic API.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_entropy() -> Self {
        use std::hash::{BuildHasher, Hasher};
        let mut seed = Vec::new();
        for _ in 0..4 {
            seed.extend_from_slice(
                &std::collections::hash_map::RandomState::new()
                    .build_hasher()
                    .finish()
                    .to_le_bytes(),
            );
        }
        seed.extend_from_slice(
            &std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
                .to_le_bytes(),
        );
        Self::seeded(&seed)
    }
}
impl JavaRandom for Sha1Prng {
    /// java.security.SecureRandom.next(int): big endian, then unsigned shift.
    fn next(&mut self, bits: u32) -> i32 {
        assert!((1..=32).contains(&bits));
        let count = bits.div_ceil(8) as usize;
        let mut bytes = [0; 4];
        self.next_bytes(&mut bytes[..count]);
        let mut value = 0u32;
        for b in &bytes[..count] {
            value = (value << 8) | *b as u32;
        }
        (value >> (count as u32 * 8 - bits)) as i32
    }
    /// SUN engineNextBytes; unlike Random.nextBytes, this consumes raw bytes.
    fn next_bytes(&mut self, bytes: &mut [u8]) {
        for byte in bytes {
            if self.rem_count == 0 {
                self.remainder = sha1(&self.state);
                self.update_state(&self.remainder.clone());
            }
            *byte = self.remainder[self.rem_count];
            self.remainder[self.rem_count] = 0;
            self.rem_count = (self.rem_count + 1) % 20;
        }
    }
}
