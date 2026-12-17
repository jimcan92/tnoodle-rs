//! Port of `scrambleanalysis/CubeTest.java`: chi-squared and binomial tests
//! (alpha = 0.01) that a sample of 3x3x3 states looks random-state.
use super::{
    cube_helper::{
        corner_orientation_sum, count_misoriented_edges, get_final_position_of_corner,
        get_final_position_of_edge, has_parity,
    },
    statistics::{
        distribution::{
            expected_corners_final_position, expected_corners_orientation_probability,
            expected_edges_final_position, expected_edges_orientation_probability,
            minimum_sample_size,
        },
        inference::{
            binomial_test, chi_square_test, chi_square_test_data_sets_comparison,
            AlternativeHypothesis,
        },
    },
    AnalysisError,
};
use crate::puzzle::CubeState;
use std::fmt;

const EDGES: usize = 12;
const CORNERS: usize = 8;
/// Significance level of every test in `CubeTest.testScrambles`.
pub const ALPHA: f64 = 0.01;

/// The five verdicts `CubeTest.testScrambles` prints. Each is true when the
/// test does not reject randomness.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CubeTestReport {
    /// "Random EO?": misoriented-edge counts fit the random-state distribution.
    pub random_eo: bool,
    /// "Edges in random position?": every edge's final positions look uniform.
    pub edges_random_position: bool,
    /// "Random CO?": corner orientation sums fit the random-state distribution.
    pub random_co: bool,
    /// "Corners in random position?": every corner's final positions look uniform.
    pub corners_random_position: bool,
    /// "Random parity?": odd permutations occur with probability 1/2.
    pub random_parity: bool,
}

impl CubeTestReport {
    /// `testScrambles`' return value: all five tests passed.
    pub fn passed(&self) -> bool {
        self.random_eo
            && self.edges_random_position
            && self.random_co
            && self.corners_random_position
            && self.random_parity
    }
}

impl fmt::Display for CubeTestReport {
    /// The same lines `CubeTest.testScrambles` prints.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Random EO? {}", self.random_eo)?;
        writeln!(
            f,
            "Edges in random position? {}",
            self.edges_random_position
        )?;
        writeln!(f, "Random CO? {}", self.random_co)?;
        writeln!(
            f,
            "Corners in random position? {}",
            self.corners_random_position
        )?;
        write!(f, "Random parity? {}", self.random_parity)
    }
}

/// `CubeTest.testScrambles`: true if the sample passes every test.
pub fn test_scrambles(scrambles: &[CubeState]) -> Result<bool, AnalysisError> {
    Ok(test_scrambles_report(scrambles)?.passed())
}

/// `CubeTest.testScrambles`, returning each verdict instead of printing it.
/// Needs at least [`minimum_sample_size`] (6144) 3x3x3 states.
pub fn test_scrambles_report(scrambles: &[CubeState]) -> Result<CubeTestReport, AnalysisError> {
    let n = scrambles.len() as i64;
    let minimum = minimum_sample_size();
    if n < minimum {
        return Err(AnalysisError::IllegalArgument(format!(
            "Minimum sample size is {minimum}"
        )));
    }
    if let Some(s) = scrambles.iter().find(|s| s.size() != 3) {
        return Err(AnalysisError::IllegalArgument(format!(
            "expected 3x3x3 states, got size {}",
            s.size()
        )));
    }

    let mut misoriented_edges_list = [0i64; 7];
    let mut final_edges_position = [[0i64; EDGES]; EDGES];
    let mut misoriented_corners_list = [0i64; 6]; // Sum is 0, 3, 6, ..., 15.
    let mut final_corners_position = [[0i64; CORNERS]; CORNERS];
    let mut parity = 0i64;

    for cube_state in scrambles {
        let representation = cube_state.to_face_cube();
        let misoriented_edges = count_misoriented_edges(&representation)?;
        let corner_sum = corner_orientation_sum(&representation)?;
        // A valid cube has an even count and a sum that is a multiple of 3;
        // Java would index out of bounds otherwise.
        let edge_bin = usize::try_from(misoriented_edges / 2).unwrap_or(usize::MAX);
        let corner_bin = usize::try_from(corner_sum / 3).unwrap_or(usize::MAX);
        if edge_bin >= misoriented_edges_list.len() || corner_bin >= misoriented_corners_list.len()
        {
            return Err(AnalysisError::Representation);
        }
        misoriented_edges_list[edge_bin] += 1;
        misoriented_corners_list[corner_bin] += 1;

        for (j, row) in final_edges_position.iter_mut().enumerate() {
            row[get_final_position_of_edge(&representation, j)?] += 1;
        }
        for (j, row) in final_corners_position.iter_mut().enumerate() {
            row[get_final_position_of_corner(&representation, j)?] += 1;
        }
        if has_parity(&representation)? {
            parity += 1;
        }
    }

    let random_eo = !chi_square_test(
        &expected_edges_orientation_probability(),
        &misoriented_edges_list,
        ALPHA,
    )?;

    let mut edges_random_position = true;
    let expected_edges = expected_edges_final_position(n);
    for item in &final_edges_position {
        if chi_square_test_data_sets_comparison(&expected_edges, item, ALPHA)? {
            edges_random_position = false;
            break;
        }
    }

    let random_co = !chi_square_test(
        &expected_corners_orientation_probability(),
        &misoriented_corners_list,
        ALPHA,
    )?;

    let mut corners_random_position = true;
    let expected_corners = expected_corners_final_position(n);
    for item in &final_corners_position {
        if chi_square_test_data_sets_comparison(&expected_corners, item, ALPHA)? {
            corners_random_position = false;
            break;
        }
    }

    let random_parity = !binomial_test(n, parity, 0.5, AlternativeHypothesis::TwoSided, ALPHA)?;

    Ok(CubeTestReport {
        random_eo,
        edges_random_position,
        random_co,
        corners_random_position,
        random_parity,
    })
}
