//! Host hooks for entropy and wall-clock time.
//!
//! Native builds get both from `std` and need no setup. Targets without std
//! time/entropy (wasm32-unknown-unknown) must install hooks before any
//! non-deterministic call, otherwise those calls fail with
//! [`Error::EntropyUnavailable`] / [`Error::ClockUnavailable`] instead of
//! silently falling back to the deterministic seed or virtual clock.
//! Seeded + deterministic generation needs neither hook.
//!
//! An installed hook takes precedence over `std` on every target; with no
//! hooks installed, native behaviour is unchanged.
use crate::scrambles::{Clock, Error};
use std::sync::RwLock;

/// Fills the buffer with random bytes; returns `false` if entropy is
/// unavailable (the caller then reports `EntropyUnavailable`).
pub type EntropySource = fn(&mut [u8]) -> bool;
/// Milliseconds from an arbitrary fixed origin (e.g. `Date.now()`).
pub type MillisClock = fn() -> f64;

static ENTROPY: RwLock<Option<EntropySource>> = RwLock::new(None);
static CLOCK: RwLock<Option<MillisClock>> = RwLock::new(None);

/// Install (or with `None`, remove) the entropy hook.
pub fn set_entropy_source(source: Option<EntropySource>) {
    *ENTROPY.write().unwrap_or_else(|e| e.into_inner()) = source;
}

/// Install (or with `None`, remove) the millisecond clock hook.
pub fn set_millis_clock(clock: Option<MillisClock>) {
    *CLOCK.write().unwrap_or_else(|e| e.into_inner()) = clock;
}

pub fn entropy_source() -> Option<EntropySource> {
    *ENTROPY.read().unwrap_or_else(|e| e.into_inner())
}

pub fn millis_clock() -> Option<MillisClock> {
    *CLOCK.read().unwrap_or_else(|e| e.into_inner())
}

/// Seed material for an unseeded RNG: from the hook if installed, otherwise
/// /dev/urandom on Unix; RandomState plus system time on other native targets.
pub(crate) fn entropy_seed() -> Result<Vec<u8>, Error> {
    if let Some(fill) = entropy_source() {
        let mut seed = vec![0u8; 32];
        return if fill(&mut seed) && seed.iter().any(|&b| b != 0) {
            Ok(seed)
        } else {
            Err(Error::EntropyUnavailable)
        };
    }
    native_entropy_seed()
}

#[cfg(all(unix, not(target_arch = "wasm32")))]
fn native_entropy_seed() -> Result<Vec<u8>, Error> {
    use std::io::Read;
    let mut seed = vec![0; 32];
    std::fs::File::open("/dev/urandom")
        .and_then(|mut file| file.read_exact(&mut seed))
        .map_err(|_| Error::EntropyUnavailable)?;
    Ok(seed)
}

#[cfg(all(not(unix), not(target_arch = "wasm32")))]
fn native_entropy_seed() -> Result<Vec<u8>, Error> {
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
    Ok(seed)
}

#[cfg(target_arch = "wasm32")]
fn native_entropy_seed() -> Result<Vec<u8>, Error> {
    Err(Error::EntropyUnavailable)
}

/// [`Clock`] backed by the [`MillisClock`] hook; reads zero when created.
#[derive(Debug)]
pub struct HostClock {
    now: MillisClock,
    start: f64,
    maximum: std::cell::Cell<u64>,
}
impl HostClock {
    pub fn new(now: MillisClock) -> Self {
        Self {
            now,
            start: now(),
            maximum: std::cell::Cell::new(0),
        }
    }
}
impl Clock for HostClock {
    fn tick(&mut self) {}
    fn elapsed_millis(&self) -> u64 {
        let elapsed = (self.now)() - self.start;
        if elapsed.is_finite() && elapsed > 0.0 {
            self.maximum.set(self.maximum.get().max(elapsed as u64));
        }
        self.maximum.get()
    }
}

/// Real milliseconds since construction via `std::time::Instant`.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug)]
pub struct NativeClock(std::time::Instant);
#[cfg(not(target_arch = "wasm32"))]
impl NativeClock {
    pub fn new() -> Self {
        Self(std::time::Instant::now())
    }
}
#[cfg(not(target_arch = "wasm32"))]
impl Default for NativeClock {
    fn default() -> Self {
        Self::new()
    }
}
#[cfg(not(target_arch = "wasm32"))]
impl Clock for NativeClock {
    fn tick(&mut self) {}
    fn elapsed_millis(&self) -> u64 {
        self.0.elapsed().as_millis() as u64
    }
}

/// A wall clock reading zero now: the hook if installed, else `Instant`
/// (native only).
pub fn real_clock() -> Result<Box<dyn Clock>, Error> {
    if let Some(now) = millis_clock() {
        return Ok(Box::new(HostClock::new(now)));
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Ok(Box::new(NativeClock::new()))
    }
    #[cfg(target_arch = "wasm32")]
    {
        Err(Error::ClockUnavailable)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clock_never_moves_backwards() {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NOW: AtomicU64 = AtomicU64::new(100);
        let clock = HostClock::new(|| NOW.load(Ordering::Relaxed) as f64);
        NOW.store(150, Ordering::Relaxed);
        assert_eq!(clock.elapsed_millis(), 50);
        NOW.store(0, Ordering::Relaxed);
        assert_eq!(clock.elapsed_millis(), 50);
    }
}
