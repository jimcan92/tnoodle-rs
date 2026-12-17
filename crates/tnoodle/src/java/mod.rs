//! Bit-exact emulation of the JDK behaviour that leaks into TNoodle output.
pub mod double_to_string;
pub mod hash_map;
pub mod math;
pub use double_to_string::java_double_to_string;
pub use hash_map::JavaHashMap;

/// `Math.toRadians` as JDK 17 implements it (`angdeg * DEGREES_TO_RADIANS`).
pub fn java_to_radians(angdeg: f64) -> f64 {
    const DEGREES_TO_RADIANS: f64 = 0.017453292519943295;
    angdeg * DEGREES_TO_RADIANS
}
