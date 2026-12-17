//! Port of puzzle/FaceTurningOctahedronPuzzle.java (state model and scrambling).
//! TODO(drawing phase): getDefaultColorScheme/getPreferredSize/drawScramble.
use crate::{
    fto3phase::{FtoCubie, Search},
    rng::JavaRandom,
    scrambles::{
        java_string_map_order, Error, Puzzle, PuzzleState, PuzzleStateAndGenerator, ScrambleOptions,
    },
};

const MOVE_NAMES: [&str; 16] = [
    "U", "R", "F", "L", "B", "BL", "D", "BR", "U'", "R'", "F'", "L'", "B'", "BL'", "D'", "BR'",
];

/// threeCycleStickers(f1, s1, f2, s2, f3, s3) arguments for each face's turn.
type Cycle = [usize; 6];
const TURNS: [[Cycle; 9]; 8] = [
    // U
    [
        [0, 0, 0, 5, 0, 2],
        [0, 6, 0, 7, 0, 3],
        [0, 1, 0, 8, 0, 4],
        [2, 1, 5, 8, 7, 4],
        [1, 1, 3, 4, 4, 8],
        [1, 8, 3, 1, 4, 4],
        [1, 6, 3, 3, 4, 7],
        [1, 0, 3, 2, 4, 5],
        [1, 5, 3, 0, 4, 2],
    ],
    // R
    [
        [1, 0, 1, 5, 1, 2],
        [1, 3, 1, 6, 1, 7],
        [1, 1, 1, 8, 1, 4],
        [2, 6, 0, 3, 7, 7],
        [2, 1, 0, 4, 7, 8],
        [0, 1, 7, 4, 2, 8],
        [0, 0, 7, 2, 2, 5],
        [2, 0, 0, 2, 7, 5],
        [3, 1, 4, 8, 6, 4],
    ],
    // F
    [
        [2, 2, 2, 0, 2, 5],
        [2, 3, 2, 6, 2, 7],
        [2, 1, 2, 8, 2, 4],
        [3, 6, 1, 3, 6, 7],
        [3, 0, 1, 2, 6, 5],
        [3, 1, 1, 4, 6, 8],
        [3, 5, 1, 0, 6, 2],
        [3, 8, 1, 1, 6, 4],
        [0, 1, 7, 8, 5, 4],
    ],
    // L
    [
        [3, 3, 3, 6, 3, 7],
        [3, 2, 3, 0, 3, 5],
        [3, 4, 3, 1, 3, 8],
        [0, 6, 2, 3, 5, 7],
        [0, 8, 2, 1, 5, 4],
        [0, 1, 2, 4, 5, 8],
        [1, 1, 6, 8, 4, 4],
        [0, 5, 2, 0, 5, 2],
        [0, 0, 2, 2, 5, 5],
    ],
    // B
    [
        [4, 0, 4, 5, 4, 2],
        [4, 6, 4, 7, 4, 3],
        [4, 1, 4, 8, 4, 4],
        [5, 6, 7, 3, 0, 7],
        [5, 5, 7, 0, 0, 2],
        [5, 8, 7, 1, 0, 4],
        [5, 0, 7, 2, 0, 5],
        [5, 1, 7, 4, 0, 8],
        [6, 1, 1, 8, 3, 4],
    ],
    // BL
    [
        [5, 0, 5, 5, 5, 2],
        [5, 6, 5, 7, 5, 3],
        [5, 1, 5, 8, 5, 4],
        [6, 6, 4, 3, 3, 7],
        [6, 5, 4, 0, 3, 2],
        [6, 8, 4, 1, 3, 4],
        [6, 0, 4, 2, 3, 5],
        [6, 1, 4, 4, 3, 8],
        [7, 1, 0, 8, 2, 4],
    ],
    // D
    [
        [6, 0, 6, 5, 6, 2],
        [6, 3, 6, 6, 6, 7],
        [6, 1, 6, 8, 6, 4],
        [7, 6, 5, 3, 2, 7],
        [7, 0, 5, 2, 2, 5],
        [7, 1, 5, 4, 2, 8],
        [7, 5, 5, 0, 2, 2],
        [7, 8, 5, 1, 2, 4],
        [1, 4, 4, 1, 3, 8],
    ],
    // BR
    [
        [7, 2, 7, 0, 7, 5],
        [7, 3, 7, 6, 7, 7],
        [7, 4, 7, 1, 7, 8],
        [4, 6, 6, 3, 1, 7],
        [4, 5, 6, 0, 1, 2],
        [4, 8, 6, 1, 1, 4],
        [1, 5, 4, 0, 6, 2],
        [1, 8, 4, 1, 6, 4],
        [2, 8, 0, 4, 5, 1],
    ],
];

/// FaceTurningOctahedronState: image[face][sticker] holds face colors.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FaceTurningOctahedronState {
    image: [[i32; 9]; 8],
}

impl Default for FaceTurningOctahedronState {
    fn default() -> Self {
        Self::solved()
    }
}

impl FaceTurningOctahedronState {
    pub fn solved() -> Self {
        Self {
            image: std::array::from_fn(|face| [face as i32; 9]),
        }
    }
    pub fn image(&self) -> &[[i32; 9]; 8] {
        &self.image
    }

    fn turn_once(&mut self, side: usize) {
        let img = &mut self.image;
        for [f1, s1, f2, s2, f3, s3] in TURNS[side] {
            let temp = img[f3][s3];
            img[f3][s3] = img[f2][s2];
            img[f2][s2] = img[f1][s1];
            img[f1][s1] = temp;
        }
    }

    /// turn(side, dir): dir 1 = clockwise, 2 = counter-clockwise.
    fn turned(&self, side: usize, dir: i32) -> Self {
        let mut s = self.clone();
        for _ in 0..dir % 3 {
            s.turn_once(side);
        }
        s
    }
}

impl PuzzleState for FaceTurningOctahedronState {
    /// Arrays.deepHashCode(image).
    fn java_hash_code(&self) -> i32 {
        self.image.iter().fold(1i32, |h, row| {
            let rh = row
                .iter()
                .fold(1i32, |h, &v| h.wrapping_mul(31).wrapping_add(v));
            h.wrapping_mul(31).wrapping_add(rh)
        })
    }
    /// java.util.HashMap iteration order of upstream's successor map.
    fn successors_by_name(&self) -> Vec<(String, Self)> {
        let mut successors = Vec::with_capacity(16);
        for face in 0..8 {
            for dir in 1..3 {
                let key = MOVE_NAMES[face + 8 * (dir as usize - 1)];
                successors.push((key.to_string(), self.turned(face, dir)));
            }
        }
        java_string_map_order(successors)
    }
    fn solved_state(&self) -> Self {
        Self::solved()
    }
    /// Fast path equal to a lookup in successors_by_name.
    fn apply(&self, move_name: &str) -> Result<Self, Error> {
        let i = MOVE_NAMES
            .iter()
            .position(|&m| m == move_name)
            .ok_or_else(|| Error::InvalidMove(move_name.into()))?;
        Ok(self.turned(i % 8, (i / 8) as i32 + 1))
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct FaceTurningOctahedronPuzzle;
impl FaceTurningOctahedronPuzzle {
    pub fn new() -> Self {
        Self
    }
}
impl Puzzle for FaceTurningOctahedronPuzzle {
    type State = FaceTurningOctahedronState;
    fn short_name(&self) -> &str {
        "fto"
    }
    fn long_name(&self) -> &str {
        "Face Turning Octahedron"
    }
    fn random_move_count(&self) -> i32 {
        // 34 moves is enough to produce a decently random scramble
        // not used in production for obvious reasons
        34
    }
    fn solved_state(&self) -> FaceTurningOctahedronState {
        FaceTurningOctahedronState::solved()
    }
    fn generate_random_moves(
        &self,
        r: &mut dyn JavaRandom,
        _opts: &ScrambleOptions,
    ) -> Result<PuzzleStateAndGenerator<FaceTurningOctahedronState>, Error> {
        let random_state = FtoCubie::random_cube(r);
        let scramble = Search::new().solution(&random_state).ok_or_else(|| {
            Error::Invariant("CRITICAL: Found solution does not match random state".into())
        })?;
        // Java String.trim(): the solver never emits leading/trailing blanks.
        let scramble = scramble.trim_matches(|c: char| c <= '\u{20}').to_string();
        let state = self.solved_state().apply_algorithm(&scramble)?;
        Ok(PuzzleStateAndGenerator {
            state,
            generator: scramble,
        })
    }
}
