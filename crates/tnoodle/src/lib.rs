//! tnoodle — a Rust port of TNoodle (thewca/tnoodle-lib v0.20.1), the official
//! WCA scramble program. See NOTICE for authors and licensing.
#![forbid(unsafe_code)]
#[cfg(feature = "analysis")]
pub mod analysis;
pub mod fto3phase;
pub mod host;
pub mod java;
pub mod min2phase;
pub mod multi_bld;
pub mod puzzle;
pub mod registry;
pub mod rng;
pub mod scrambles;
pub mod sq12phase;
pub mod svglite;
pub mod threephase;
