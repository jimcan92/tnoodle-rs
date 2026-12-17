//! Bit-exact emulation of the JDK behaviour that leaks into TNoodle output.
pub mod double_to_string;
pub mod hash_map;
pub use double_to_string::java_double_to_string;
pub use hash_map::JavaHashMap;
