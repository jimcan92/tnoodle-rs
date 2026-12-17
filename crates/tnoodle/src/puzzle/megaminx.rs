//! Port of puzzle/MegaminxPuzzle.java (sticker image model and Pochmann-style scrambles).
//! TODO(drawing phase): getDefaultColorScheme/getPreferredSize/getFaceBoundaries/drawScramble.
use crate::{
    rng::JavaRandom,
    scrambles::{
        java_string_map_order, Error, Puzzle, PuzzleState, PuzzleStateAndGenerator, ScrambleOptions,
    },
};

/// MegaminxPuzzle.Face, in Java ordinal order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MegaminxFace {
    U,
    BL,
    BR,
    R,
    F,
    L,
    D,
    DR,
    DBR,
    B,
    DBL,
    DL,
}
impl MegaminxFace {
    pub const ALL: [Self; 12] = [
        Self::U,
        Self::BL,
        Self::BR,
        Self::R,
        Self::F,
        Self::L,
        Self::D,
        Self::DR,
        Self::DBR,
        Self::B,
        Self::DBL,
        Self::DL,
    ];
    pub fn ordinal(self) -> usize {
        self as usize
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::U => "U",
            Self::BL => "BL",
            Self::BR => "BR",
            Self::R => "R",
            Self::F => "F",
            Self::L => "L",
            Self::D => "D",
            Self::DR => "DR",
            Self::DBR => "DBR",
            Self::B => "B",
            Self::DBL => "DBL",
            Self::DL => "DL",
        }
    }
    pub fn opposite_face(self) -> Self {
        match self {
            Self::U => Self::D,
            Self::BL => Self::DR,
            Self::BR => Self::DL,
            Self::R => Self::DBL,
            Self::F => Self::B,
            Self::L => Self::DBR,
            Self::D => Self::U,
            Self::DR => Self::BL,
            Self::DBR => Self::L,
            Self::B => Self::F,
            Self::DBL => Self::R,
            Self::DL => Self::BR,
        }
    }
}

const CENTER_INDEX: usize = 10;

/// `image[face][sticker]`: 10 outer stickers (corners even, edges odd) plus the
/// center at index 10, holding face ordinals.
pub type MegaminxImage = [[u8; 11]; 12];

fn turn_dir(image: &mut MegaminxImage, side: MegaminxFace, dir: i32) {
    for _ in 0..dir.rem_euclid(5) {
        turn(image, side);
    }
}

fn turn(image: &mut MegaminxImage, face: MegaminxFace) {
    let s = face.ordinal();
    let b = if s >= 6 { 6 } else { 0 };
    let a: [usize; 10] = match s % 6 {
        0 => [1, 6, 5, 4, 4, 2, 3, 0, 2, 8],
        1 => [0, 0, 2, 0, 9, 6, 10, 6, 5, 2],
        2 => [0, 2, 3, 2, 8, 4, 9, 4, 1, 4],
        3 => [0, 4, 4, 4, 7, 2, 8, 2, 2, 6],
        4 => [0, 6, 5, 6, 11, 0, 7, 0, 3, 8],
        5 => [0, 8, 1, 8, 10, 8, 11, 8, 4, 0],
        _ => unreachable!(),
    };
    swap_on_side(image, b, a);
    rotate_face(image, face);
}

/// swapOnSide(image, b, f1, s1, ..., f5, s5).
fn swap_on_side(image: &mut MegaminxImage, b: usize, a: [usize; 10]) {
    for i in 0..3 {
        let p: [(usize, usize); 5] =
            std::array::from_fn(|k| ((a[2 * k] + b) % 12, (a[2 * k + 1] + i) % 10));
        cycle5(image, p);
    }
}

/// temp = p0; p0 = p1; p1 = p2; p2 = p3; p3 = p4; p4 = temp.
fn cycle5(image: &mut MegaminxImage, p: [(usize, usize); 5]) {
    let temp = image[p[0].0][p[0].1];
    for k in 0..4 {
        image[p[k].0][p[k].1] = image[p[k + 1].0][p[k + 1].1];
    }
    image[p[4].0][p[4].1] = temp;
}

fn swap_on_face(image: &mut MegaminxImage, f: usize, s: [usize; 5]) {
    cycle5(image, s.map(|s| (f, s)));
}

fn rotate_face(image: &mut MegaminxImage, face: MegaminxFace) {
    let f = face.ordinal();
    swap_on_face(image, f, [0, 8, 6, 4, 2]);
    swap_on_face(image, f, [1, 9, 7, 5, 3]);
}

fn big_turn_dir(image: &mut MegaminxImage, side: MegaminxFace, dir: i32) {
    for _ in 0..dir.rem_euclid(5) {
        big_turn(image, side);
    }
}

fn big_turn(image: &mut MegaminxImage, f: MegaminxFace) {
    if f == MegaminxFace::DBR {
        for i in 0..7 {
            cycle5(
                image,
                [
                    (0, (1 + i) % 10),
                    (4, (3 + i) % 10),
                    (11, (1 + i) % 10),
                    (10, (1 + i) % 10),
                    (1, (1 + i) % 10),
                ],
            );
        }
        swap_centers(image, [0, 4, 11, 10, 1]);
        swap_whole_face(image, [2, 0, 3, 0, 7, 0, 6, 8, 9, 8]);
        rotate_face(image, MegaminxFace::DBR);
    } else {
        debug_assert_eq!(f, MegaminxFace::D);
        for i in 0..7 {
            cycle5(
                image,
                [
                    (1, (9 + i) % 10),
                    (2, (1 + i) % 10),
                    (3, (3 + i) % 10),
                    (4, (5 + i) % 10),
                    (5, (7 + i) % 10),
                ],
            );
        }
        swap_centers(image, [1, 2, 3, 4, 5]);
        swap_whole_face(image, [11, 0, 10, 8, 9, 6, 8, 4, 7, 2]);
        rotate_face(image, MegaminxFace::D);
    }
}

fn swap_centers(image: &mut MegaminxImage, f: [usize; 5]) {
    cycle5(image, f.map(|f| (f, CENTER_INDEX)));
}

/// swapWholeFace(image, f1, s1, ..., f5, s5).
fn swap_whole_face(image: &mut MegaminxImage, a: [usize; 10]) {
    for i in 0..10 {
        let p: [(usize, usize); 5] =
            std::array::from_fn(|k| (a[2 * k] % 12, (a[2 * k + 1] + i) % 10));
        cycle5(image, p);
    }
    swap_centers(image, [a[0], a[2], a[4], a[6], a[8]]);
}

fn image_is_normalized(image: &MegaminxImage) -> bool {
    image[MegaminxFace::U.ordinal()][CENTER_INDEX] == MegaminxFace::U as u8
        && image[MegaminxFace::F.ordinal()][CENTER_INDEX] == MegaminxFace::F as u8
}

fn spin_minx(image: &mut MegaminxImage, face: MegaminxFace, dir: i32) {
    turn_dir(image, face, dir);
    big_turn_dir(image, face.opposite_face(), 5 - dir);
}

fn spin_to_top(image: &mut MegaminxImage, face: MegaminxFace) {
    use MegaminxFace::*;
    match face {
        U => {}
        BL => spin_minx(image, L, 1),
        BR => {
            spin_minx(image, U, 1);
            spin_to_top(image, R);
        }
        R => {
            spin_minx(image, U, 1);
            spin_to_top(image, F);
        }
        F => spin_minx(image, L, -1),
        L => {
            spin_minx(image, U, 1);
            spin_to_top(image, BL);
        }
        D => {
            spin_minx(image, L, -2);
            spin_to_top(image, R);
        }
        DR => {
            spin_minx(image, L, -1);
            spin_to_top(image, R);
        }
        DBR => {
            spin_minx(image, U, 1);
            spin_minx(image, L, -1);
            spin_to_top(image, R);
        }
        B => {
            spin_minx(image, L, -3);
            spin_to_top(image, R);
        }
        DBL => spin_minx(image, L, 2),
        DL => spin_minx(image, L, -2),
    }
}

fn normalize(image: &MegaminxImage) -> MegaminxImage {
    if image_is_normalized(image) {
        return *image;
    }
    let mut image = *image;
    for face in MegaminxFace::ALL {
        if image[face.ordinal()][CENTER_INDEX] == MegaminxFace::U as u8 {
            spin_to_top(&mut image, face);
            debug_assert_eq!(image[0][CENTER_INDEX], 0);
            for _ in 0..5 {
                spin_minx(&mut image, MegaminxFace::U, 1);
                if image_is_normalized(&image) {
                    return image;
                }
            }
            unreachable!("megaminx normalisation failed");
        }
    }
    unreachable!("megaminx without a U center");
}

const PRETTY_DIR: [&str; 5] = ["", "", "2", "2'", "'"];
/// HashMap<String, Face> {"R": DBR, "D": D} iterates R then D.
const POCHMANN_FACES: [(&str, MegaminxFace); 2] =
    [("R", MegaminxFace::DBR), ("D", MegaminxFace::D)];
const PRETTY_POCHMANN_DIR: [&str; 5] = ["", "+", "++", "--", "-"];

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MegaminxState {
    image: MegaminxImage,
}
impl Default for MegaminxState {
    fn default() -> Self {
        Self::solved()
    }
}
impl MegaminxState {
    pub fn solved() -> Self {
        Self {
            image: std::array::from_fn(|face| [face as u8; 11]),
        }
    }
    pub fn from_image(image: MegaminxImage) -> Self {
        Self { image }
    }
    pub fn image(&self) -> &MegaminxImage {
        &self.image
    }
}
impl PuzzleState for MegaminxState {
    /// Arrays.deepHashCode(int[12][11]).
    fn java_hash_code(&self) -> i32 {
        self.image.iter().fold(1i32, |h, face| {
            let fh = face
                .iter()
                .fold(1i32, |h, &v| h.wrapping_mul(31).wrapping_add(v as i32));
            h.wrapping_mul(31).wrapping_add(fh)
        })
    }
    fn successors_by_name(&self) -> Vec<(String, Self)> {
        let mut successors = Vec::with_capacity(56);
        for face in MegaminxFace::ALL {
            for dir in 1..=4 {
                let mut image = self.image;
                turn_dir(&mut image, face, dir);
                successors.push((
                    format!("{}{}", face.name(), PRETTY_DIR[dir as usize]),
                    Self { image },
                ));
            }
        }
        for (name, face) in POCHMANN_FACES {
            for dir in 1..5 {
                let mut image = self.image;
                big_turn_dir(&mut image, face, dir);
                successors.push((
                    format!("{name}{}", PRETTY_POCHMANN_DIR[dir as usize]),
                    Self { image },
                ));
            }
        }
        successors
    }
    fn solved_state(&self) -> Self {
        Self::solved()
    }
    fn normalized(&self) -> Self {
        Self {
            image: normalize(&self.image),
        }
    }
    fn is_normalized(&self) -> bool {
        image_is_normalized(&self.image)
    }
    /// getScrambleSuccessors: a String HashMap of the 8 scramble turns.
    fn scramble_successors(&self) -> Vec<(String, Self)> {
        let successors = self.successors_by_name();
        let entries = ["R++", "R--", "D++", "D--", "U", "U2", "U2'", "U'"]
            .into_iter()
            .map(|t| {
                let s = successors
                    .iter()
                    .find(|(m, _)| m == t)
                    .map(|(_, s)| s.clone())
                    .expect("megaminx scramble turn");
                (t.to_string(), s)
            })
            .collect();
        java_string_map_order(entries)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct MegaminxPuzzle;
impl MegaminxPuzzle {
    pub fn new() -> Self {
        Self
    }
}
impl Puzzle for MegaminxPuzzle {
    type State = MegaminxState;
    fn short_name(&self) -> &str {
        "minx"
    }
    fn long_name(&self) -> &str {
        "Megaminx"
    }
    fn random_move_count(&self) -> i32 {
        11 * 7
    }
    fn solved_state(&self) -> MegaminxState {
        MegaminxState::solved()
    }
    /// Pochmann scramble: 7 lines of 10 R±±/D±± moves, each ending in U or U'.
    fn generate_random_moves(
        &self,
        r: &mut dyn JavaRandom,
        _opts: &ScrambleOptions,
    ) -> Result<PuzzleStateAndGenerator<MegaminxState>, Error> {
        let (width, height) = (10, 7);
        let mut scramble = String::new();
        for i in 0..height {
            if i > 0 {
                scramble.push('\n');
            }
            let mut dir = 0;
            for j in 0..width {
                if j > 0 {
                    scramble.push(' ');
                }
                scramble.push(if j % 2 == 0 { 'R' } else { 'D' });
                dir = r.next_int_bound(2);
                scramble.push_str(if dir == 0 { "++" } else { "--" });
            }
            scramble.push_str(" U");
            if dir != 0 {
                scramble.push('\'');
            }
        }
        let state = self.solved_state().apply_algorithm(&scramble)?;
        Ok(PuzzleStateAndGenerator {
            state,
            generator: scramble,
        })
    }
}
