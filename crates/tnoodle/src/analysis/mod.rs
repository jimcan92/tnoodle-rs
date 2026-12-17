//! Port of tnoodle-lib's `scrambleanalysis` module (v0.20.1): statistical
//! checks that a batch of 3x3x3 scrambles looks like random-state scrambles
//! (edge/corner orientation and permutation distributions, and parity).
//!
//! Behind the `analysis` cargo feature (off by default), so the default
//! library and the wasm build do not grow. Layout and names follow the Java
//! package (`org.worldcubeassociation.tnoodle.scrambleanalysis`):
//!
//! | Java                         | Rust                                   |
//! |------------------------------|----------------------------------------|
//! | `CubeHelper`                 | [`cube_helper`]                        |
//! | `CubeTest`                   | [`cube_test`]                          |
//! | `ScrambleProvider`           | [`scramble_provider`]                  |
//! | `RepresentationException`    | [`AnalysisError::Representation`]      |
//! | `statistics/Distribution`    | [`statistics::distribution`]           |
//! | `utils/MathUtils`            | [`utils::math_utils`]                  |
//! | `utils/StringUtils`          | [`utils::string_utils`]                |
//! | commons-math3 `ChiSquareTest`, `BinomialTest`, `Gamma` | [`statistics::inference`] |
//!
//! `App.java` (a `main` that generates 6500 scrambles and prints the verdict)
//! is not ported as a CLI; [`cube_test::test_scrambles_report`] together with
//! [`scramble_provider`] does the same in a few lines.
//!
//! Deviations: the library never prints (Java prints progress and each verdict
//! to stdout; use [`cube_test::CubeTestReport`]); Java exceptions become
//! [`AnalysisError`] values.
pub mod cube_helper;
pub mod cube_test;
pub mod scramble_provider;
pub mod statistics;
pub mod utils;

use std::fmt;

/// Errors of the analysis module. Each variant names the Java exception it
/// replaces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnalysisError {
    /// `RepresentationException`: a facelet string does not describe a cube
    /// piece the helper expects (e.g. an edge with two U/D-coloured stickers).
    Representation,
    /// `IllegalArgumentException` (bad index, sample too small, wrong size).
    IllegalArgument(String),
    /// `CubeHelper.hasParity`'s `RuntimeException`: min2phase `verify`
    /// rejected the facelets with this error code (-1..-6).
    Min2phase(i32),
    /// commons-math3 argument exceptions (`NotPositiveException`,
    /// `ZeroException`, `DimensionMismatchException`, `OutOfRangeException`).
    Statistics(String),
    /// `InvalidScrambleException` while applying a scramble.
    Scramble(crate::scrambles::Error),
}

impl fmt::Display for AnalysisError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Representation => write!(f, "invalid cube representation"),
            Self::IllegalArgument(m) => write!(f, "illegal argument: {m}"),
            Self::Min2phase(e) => write!(f, "min2phase cannot handle the cube: Error {e}"),
            Self::Statistics(m) => write!(f, "statistics: {m}"),
            Self::Scramble(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for AnalysisError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Scramble(e) => Some(e),
            _ => None,
        }
    }
}

impl From<crate::scrambles::Error> for AnalysisError {
    fn from(e: crate::scrambles::Error) -> Self {
        Self::Scramble(e)
    }
}
