//! Port of `scrambleanalysis/CubeHelper.java`: piece orientation, position
//! and parity of a 3x3x3 given as a 54-character `toFaceCube` facelet string
//! (URFDLB face order, 9 stickers per face, centre at index 4).
use super::{utils::string_utils::string_compare_ignoring_order, AnalysisError};
use crate::{
    min2phase::{cubie_cube::CubieCube, util::to_cubie_cube},
    puzzle::CubeState,
};

const EDGES: usize = 12;
/// Index 4 represents the central sticker.
const CENTRAL: usize = 4;
const STICKERS_PER_FACE: usize = 9;
const CORNERS: usize = 8;

/// `CubeHelper.edgesIndex`. For FB edge orientation only U/D stickers and
/// the F/B stickers of the equator matter. This also sets an order on the
/// edges, reused everywhere: UB, UL, UR, UF, DF, DL, DR, DB, FL, FR, BR, BL.
const EDGES_INDEX: [usize; EDGES] = [
    1, 3, 5, 7, // U edges index
    28, 30, 32, 34, // D edges index
    21, 23, // Equator front
    48, 50, // Equator back
];

/// `CubeHelper.attachedEdgesIndex`: the other sticker of each edge.
const ATTACHED_EDGES_INDEX: [usize; EDGES] = [
    46, 37, 10, 19, // Attached to the U face.
    25, 43, 16, 52, // Attached to the D face
    41, 12, // Attached to Equator front
    14, 39, // Attached to Equator back
];

/// `CubeHelper.cornersIndex`, an order on the corners:
/// UBL, UBR, UFL, UFR, DFL, DFR, DBL, DBR.
const CORNERS_INDEX: [usize; CORNERS] = [
    0, 2, 6, 8, // U corners
    27, 29, 33, 35, // D corners
];
const CORNERS_INDEX_CLOCK_WISE: [usize; CORNERS] = [
    36, 45, 18, 9, // U twist clockwise
    44, 26, 53, 17, // D stickers
];
const CORNERS_INDEX_COUNTER_CLOCK_WISE: [usize; CORNERS] = [
    47, 11, 38, 20, // U twists
    24, 15, 42, 51, // D twists
];

/// The facelet string as bytes. Java `assert`s the length 54 (assertions are
/// off in production, and a shorter string then fails in `charAt`); here a
/// wrong length is an [`AnalysisError::IllegalArgument`].
fn stickers(representation: &str) -> Result<&[u8], AnalysisError> {
    let bytes = representation.as_bytes();
    if bytes.len() != 54 {
        return Err(AnalysisError::IllegalArgument(
            "Expected size: 54 = 6x9 stickers. Use cubeState.toFaceCube().".into(),
        ));
    }
    Ok(bytes)
}

/// `CubeHelper.countMisorientedEdges(String)`: misoriented edges on the FB
/// axis.
pub fn count_misoriented_edges(representation: &str) -> Result<i32, AnalysisError> {
    stickers(representation)?;
    let mut result = 0;
    for i in 0..EDGES {
        if !is_oriented_edge(representation, i)? {
            result += 1;
        }
    }
    Ok(result)
}

/// `CubeHelper.countMisorientedEdges(CubeState)`.
///
/// # Panics
/// If `cube_state` is not a 3x3x3 (as `toFaceCube` requires).
pub fn count_misoriented_edges_of_state(cube_state: &CubeState) -> Result<i32, AnalysisError> {
    count_misoriented_edges(&cube_state.to_face_cube())
}

/// `CubeHelper.isOrientedEdge`: whether edge `index` (0..12, see the order
/// above) is oriented on the FB axis.
pub fn is_oriented_edge(representation: &str, index: usize) -> Result<bool, AnalysisError> {
    let r = stickers(representation)?;
    if index >= EDGES {
        return Err(AnalysisError::IllegalArgument(format!(
            "edge index {index} out of 0..12"
        )));
    }
    let u_color = r[CENTRAL];
    let r_color = r[CENTRAL + STICKERS_PER_FACE];
    let d_color = r[CENTRAL + 3 * STICKERS_PER_FACE];
    let l_color = r[CENTRAL + 4 * STICKERS_PER_FACE];

    let color = r[EDGES_INDEX[index]];
    let attached_color = r[ATTACHED_EDGES_INDEX[index]];

    if color == u_color || color == d_color {
        return Ok(true);
    }
    if color == r_color || color == l_color {
        return Ok(false);
    }
    // Now, we're left with f and b colors.
    if attached_color == u_color || attached_color == d_color {
        Ok(false)
    } else if attached_color == r_color || attached_color == l_color {
        Ok(true)
    } else {
        Err(AnalysisError::Representation)
    }
}

/// `CubeHelper.getCornerOrientationNumber`: 0 if corner `corner_index`
/// (0..8) is oriented, 1 if twisted clockwise, 2 if counter-clockwise.
pub fn get_corner_orientation_number(
    representation: &str,
    corner_index: usize,
) -> Result<i32, AnalysisError> {
    let r = stickers(representation)?;
    if corner_index >= CORNERS {
        return Err(AnalysisError::IllegalArgument(format!(
            "corner index {corner_index} out of 0..8"
        )));
    }
    let u_color = r[CENTRAL];
    let d_color = r[CENTRAL + 3 * STICKERS_PER_FACE];

    let sticker = r[CORNERS_INDEX[corner_index]];
    let sticker_clock_wise = r[CORNERS_INDEX_CLOCK_WISE[corner_index]];
    let sticker_counter_clock_wise = r[CORNERS_INDEX_COUNTER_CLOCK_WISE[corner_index]];

    if sticker == u_color || sticker == d_color {
        Ok(0)
    } else if sticker_clock_wise == u_color || sticker_clock_wise == d_color {
        Ok(1)
    } else if sticker_counter_clock_wise == u_color || sticker_counter_clock_wise == d_color {
        Ok(2)
    } else {
        Err(AnalysisError::Representation)
    }
}

/// `CubeHelper.cornerOrientationSum`: the sum of the 8 corner orientation
/// numbers (a multiple of 3 for a valid cube).
pub fn corner_orientation_sum(representation: &str) -> Result<i32, AnalysisError> {
    stickers(representation)?;
    let mut result = 0;
    for i in 0..CORNERS {
        result += get_corner_orientation_number(representation, i)?;
    }
    Ok(result)
}

/// `Search.verify(facelets)` keeping the cubie cube (`search.cc`):
/// min2phase's error code (0 = solvable) and the parsed cube.
fn verify_facelets(facelets: &str) -> (i32, CubieCube) {
    let mut cc = CubieCube::default();
    let chars: Vec<char> = facelets.chars().collect();
    if chars.len() < 54 {
        return (-1, cc);
    }
    let center = [
        chars[4], chars[13], chars[22], chars[31], chars[40], chars[49],
    ];
    let mut f = [0u8; 54];
    let mut count: i32 = 0;
    for (fi, &ch) in f.iter_mut().zip(&chars) {
        let Some(idx) = center.iter().position(|&c| c == ch) else {
            return (-1, cc);
        };
        *fi = idx as u8;
        count += 1 << (*fi << 2);
    }
    if count != 0x999999 {
        return (-1, cc);
    }
    to_cubie_cube(&f, &mut cc);
    (cc.verify(), cc)
}

/// `CubeHelper.hasParity`: whether the permutation is odd (the oddness of
/// the number of two-swaps). Corner and edge parity are equal on a valid
/// cube; like upstream, either one counts.
///
/// Java throws a `RuntimeException` when min2phase's `verify` rejects the
/// facelets; here that is [`AnalysisError::Min2phase`] with the error code.
pub fn has_parity(facelet_representation: &str) -> Result<bool, AnalysisError> {
    let (errors, cc) = verify_facelets(facelet_representation);
    if errors != 0 {
        return Err(AnalysisError::Min2phase(errors));
    }
    let edge_parity = cc.get_edge_parity_bit();
    let corner_parity = cc.get_corner_parity_bit();
    Ok(edge_parity == 1 || corner_parity == 1)
}

/// `CubeHelper.getEdgesIndex()` (an instance method in Java).
pub fn get_edges_index() -> [usize; EDGES] {
    EDGES_INDEX
}

/// `CubeHelper.getAttachedEdgesIndex()` (an instance method in Java).
pub fn get_attached_edges_index() -> [usize; EDGES] {
    ATTACHED_EDGES_INDEX
}

/// `CubeHelper.getFinalPositionOfEdge`: where the edge that starts (when
/// solved) at position `i` is in `representation`, as a position index in
/// the same order (UB = 0, UL = 1, UR = 2, UF = 3, ...). For example after
/// `U` on a solved cube, UB is at UR, so position 0 maps to 2.
pub fn get_final_position_of_edge(representation: &str, i: usize) -> Result<usize, AnalysisError> {
    let r = representation.as_bytes();
    if r.len() != 54 {
        return Err(AnalysisError::IllegalArgument(
            "Representation size must be 54.".into(),
        ));
    }
    if i >= EDGES {
        return Err(AnalysisError::IllegalArgument(
            "Make sure 0 <= i <= 11.".into(),
        ));
    }
    let initial_edge_index = EDGES_INDEX[i];
    let initial_attached_index = ATTACHED_EDGES_INDEX[i];

    let initial_color = r[CENTRAL + initial_edge_index / STICKERS_PER_FACE * STICKERS_PER_FACE];
    let initial_attached_color =
        r[CENTRAL + initial_attached_index / STICKERS_PER_FACE * STICKERS_PER_FACE];

    for (j, (&index, &attached_index)) in EDGES_INDEX.iter().zip(&ATTACHED_EDGES_INDEX).enumerate()
    {
        let color = r[index];
        let attached_color = r[attached_index];
        if color == initial_color && attached_color == initial_attached_color {
            return Ok(j);
        }
        if color == initial_attached_color && attached_color == initial_color {
            return Ok(j);
        }
    }
    Err(AnalysisError::Representation)
}

/// `CubeHelper.getFinalPositionOfCorner`: like
/// [`get_final_position_of_edge`] for corners (UBL = 0, UBR = 1, UFL = 2,
/// UFR = 3, DFL = 4, DFR = 5, DBL = 6, DBR = 7).
pub fn get_final_position_of_corner(
    representation: &str,
    i: usize,
) -> Result<usize, AnalysisError> {
    let r = representation.as_bytes();
    if r.len() != 54 {
        return Err(AnalysisError::IllegalArgument(
            "Representation size must be 54.".into(),
        ));
    }
    if i >= CORNERS {
        return Err(AnalysisError::IllegalArgument(
            "Make sure 0 <= i <= 7.".into(),
        ));
    }
    let face_center = |index: usize| r[index - index % STICKERS_PER_FACE + CENTRAL];
    let initial: String = [
        face_center(CORNERS_INDEX[i]),
        face_center(CORNERS_INDEX_CLOCK_WISE[i]),
        face_center(CORNERS_INDEX_COUNTER_CLOCK_WISE[i]),
    ]
    .iter()
    .map(|&b| b as char)
    .collect();

    let pieces = CORNERS_INDEX
        .iter()
        .zip(&CORNERS_INDEX_CLOCK_WISE)
        .zip(&CORNERS_INDEX_COUNTER_CLOCK_WISE);
    for (j, ((&index, &clock_wise), &counter_clock_wise)) in pieces.enumerate() {
        let current: String = [r[index], r[clock_wise], r[counter_clock_wise]]
            .iter()
            .map(|&b| b as char)
            .collect();
        if string_compare_ignoring_order(&initial, &current) {
            return Ok(j);
        }
    }
    Err(AnalysisError::Representation)
}
