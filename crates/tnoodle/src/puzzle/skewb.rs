//! Port of puzzle/SkewbPuzzle.java (state model and scrambling).
//! TODO(drawing phase): getDefaultColorScheme/getPreferredSize/drawScramble.
use super::skewb_solver::{
    pack_center_perm, pack_corner_orient, pack_corner_perm, SkewbSolver, SkewbSolverState,
    FREE_CORNER_PERM,
};
use crate::{
    rng::JavaRandom,
    scrambles::{Error, Puzzle, PuzzleState, PuzzleStateAndGenerator, ScrambleOptions},
};

pub const SKEWB_MIN_SCRAMBLE_LENGTH: i32 = 11;

const ORIENTATION_U: u8 = 0;
const ORIENTATION_D: u8 = 3;
/// Maps our faces (index) to the face colour used in the Jaap solver.
const COLOR_TO_SOLVER: [i32; 6] = [0, 3, 1, 5, 2, 4];
/// Restickering of `image` under a z2 rotation.
const Z2: [usize; 6] = [3, 5, 4, 0, 2, 1];
const FIXED_CORNER_COORDS: [[[usize; 2]; 3]; 4] = [
    [[0, 4], [1, 1], [2, 2]],
    [[0, 1], [4, 1], [5, 2]],
    [[3, 1], [4, 4], [2, 3]],
    [[3, 4], [1, 4], [5, 3]],
];
const FREE_CORNER_COORDS: [[[usize; 2]; 3]; 4] = [
    [[0, 3], [2, 1], [4, 2]],
    [[0, 2], [5, 1], [1, 2]],
    [[3, 2], [2, 4], [1, 3]],
    [[3, 3], [5, 4], [4, 3]],
];
const CENTER_COORDS: [[usize; 2]; 6] = [[0, 0], [2, 0], [4, 0], [1, 0], [5, 0], [3, 0]];
/// Sum of a free corner's solver stickers -> its permutation index.
const FREE_PERM_MAP: [i32; 12] = [-1, -1, -1, 0, -1, -1, -1, 1, -1, 2, -1, 3];

type Image = [[u8; 5]; 6];

/// Sticker image `image[face][sticker]` (faces U R F D L B, see the Java
/// ASCII art) holding face colours 0..6.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SkewbState {
    image: Image,
}
impl Default for SkewbState {
    fn default() -> Self {
        Self::solved()
    }
}
impl SkewbState {
    pub fn solved() -> Self {
        Self {
            image: std::array::from_fn(|face| [face as u8; 5]),
        }
    }
    pub fn image(&self) -> &Image {
        &self.image
    }
    #[allow(clippy::too_many_arguments)]
    fn swap(image: &mut Image, f1: usize, s1: usize, f2: usize, s2: usize, f3: usize, s3: usize) {
        let temp = image[f1][s1];
        image[f1][s1] = image[f2][s2];
        image[f2][s2] = image[f3][s3];
        image[f3][s3] = temp;
    }
    /// axis: 0-R 1-U 2-L 3-B.
    fn turn(axis: usize, pow: usize, image: &mut Image) {
        let cycles: [[usize; 6]; 5] = match axis {
            0 => [
                [2, 0, 3, 0, 1, 0],
                [2, 4, 3, 2, 1, 3],
                [2, 2, 3, 1, 1, 4],
                [2, 3, 3, 4, 1, 1],
                [4, 4, 5, 3, 0, 4],
            ],
            1 => [
                [0, 0, 1, 0, 5, 0],
                [0, 2, 1, 2, 5, 1],
                [0, 4, 1, 4, 5, 2],
                [0, 1, 1, 1, 5, 3],
                [4, 1, 2, 2, 3, 4],
            ],
            2 => [
                [4, 0, 5, 0, 3, 0],
                [4, 3, 5, 4, 3, 3],
                [4, 1, 5, 3, 3, 1],
                [4, 4, 5, 2, 3, 4],
                [2, 3, 0, 1, 1, 4],
            ],
            3 => [
                [1, 0, 3, 0, 5, 0],
                [1, 4, 3, 4, 5, 3],
                [1, 3, 3, 3, 5, 1],
                [1, 2, 3, 2, 5, 4],
                [0, 2, 2, 4, 4, 3],
            ],
            _ => unreachable!(),
        };
        for _ in 0..pow {
            for [f1, s1, f2, s2, f3, s3] in cycles {
                Self::swap(image, f1, s1, f2, s2, f3, s3);
            }
        }
    }
    /// Index of the first sticker of `coords` showing U or D.
    fn twist_of(image: &Image, coords: &[[usize; 2]; 3]) -> i32 {
        coords
            .iter()
            .position(|&[f, s]| image[f][s] == ORIENTATION_U || image[f][s] == ORIENTATION_D)
            .expect("skewb corner without U/D sticker") as i32
    }

    /// toSkewbSolverState.
    pub fn to_solver_state(&self) -> SkewbSolverState {
        let image = &self.image;
        // Orientation sum of the FCN B (Jaap) orbit.
        let fcn_b_orbit_orientation: i32 = FIXED_CORNER_COORDS
            .iter()
            .map(|coords| Self::twist_of(image, coords))
            .sum();
        let mut jaap_correction = Z2;
        let cycle = |schema: &mut [usize; 6], a: usize, b: usize, c: usize| {
            let temp = schema[a];
            schema[a] = schema[b];
            schema[b] = schema[c];
            schema[c] = temp;
        };
        for _ in 0..fcn_b_orbit_orientation % 3 {
            cycle(&mut jaap_correction, 0, 4, 2);
            cycle(&mut jaap_correction, 1, 5, 3);
        }
        let j = |f: usize, s: usize| jaap_correction[image[f][s] as usize] as u8;
        let jaap_image: Image = [
            [j(3, 0), j(3, 2), j(3, 4), j(3, 1), j(3, 3)],
            [j(5, 0), j(5, 4), j(5, 3), j(5, 2), j(5, 1)],
            [j(4, 0), j(4, 4), j(4, 3), j(4, 2), j(4, 1)],
            [j(0, 0), j(0, 3), j(0, 1), j(0, 4), j(0, 2)],
            [j(2, 0), j(2, 4), j(2, 3), j(2, 2), j(2, 1)],
            [j(1, 0), j(1, 4), j(1, 3), j(1, 2), j(1, 1)],
        ];
        let center_perm: [i32; 6] = std::array::from_fn(|i| {
            let [f, s] = CENTER_COORDS[i];
            COLOR_TO_SOLVER[jaap_image[f][s] as usize]
        });
        let fixed_twist: [i32; 4] =
            std::array::from_fn(|i| Self::twist_of(&jaap_image, &FIXED_CORNER_COORDS[i]));
        let mut current_free_perm = [0i32; 4];
        let mut free_twist = [0i32; 4];
        for (i, coords) in FREE_CORNER_COORDS.iter().enumerate() {
            let sum: i32 = coords
                .iter()
                .map(|&[f, s]| COLOR_TO_SOLVER[jaap_image[f][s] as usize])
                .sum();
            current_free_perm[i] = FREE_PERM_MAP[sum as usize];
            assert!(current_free_perm[i] != -1, "invalid skewb free corner");
            free_twist[i] = Self::twist_of(&jaap_image, coords);
        }
        SkewbSolverState {
            perm: pack_center_perm(&center_perm) * FREE_CORNER_PERM
                + pack_corner_perm(&current_free_perm),
            twst: pack_corner_orient(&free_twist, &fixed_twist),
        }
    }
}
impl PuzzleState for SkewbState {
    /// Arrays.deepHashCode(int[6][5]).
    fn java_hash_code(&self) -> i32 {
        self.image.iter().fold(1i32, |h, face| {
            let fh = face
                .iter()
                .fold(1i32, |h, &v| h.wrapping_mul(31).wrapping_add(v as i32));
            h.wrapping_mul(31).wrapping_add(fh)
        })
    }
    fn successors_by_name(&self) -> Vec<(String, Self)> {
        let mut successors = Vec::with_capacity(8);
        for (axis, face) in "RULB".chars().enumerate() {
            for pow in 1..=2 {
                let name = if pow == 2 {
                    format!("{face}'")
                } else {
                    face.to_string()
                };
                let mut image = self.image;
                Self::turn(axis, pow, &mut image);
                successors.push((name, Self { image }));
            }
        }
        successors
    }
    fn solved_state(&self) -> Self {
        Self::solved()
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SkewbPuzzle;
impl SkewbPuzzle {
    pub fn new() -> Self {
        Self
    }
    /// SkewbState.solveIn with an explicit move-order RNG mode (A8).
    pub fn solve_in_with(
        &self,
        state: &SkewbState,
        n: i32,
        deterministic: bool,
    ) -> Result<Option<String>, Error> {
        SkewbSolver.solve_in(state.to_solver_state(), n, deterministic)
    }
}
impl Puzzle for SkewbPuzzle {
    type State = SkewbState;
    fn short_name(&self) -> &str {
        "skewb"
    }
    fn long_name(&self) -> &str {
        "Skewb"
    }
    fn wca_min_scramble_distance(&self) -> i32 {
        7
    }
    fn random_move_count(&self) -> i32 {
        15
    }
    fn solved_state(&self) -> SkewbState {
        SkewbState::solved()
    }
    fn solve_in(&self, state: &SkewbState, n: i32) -> Result<Option<String>, Error> {
        self.solve_in_with(state, n, false)
    }
    fn generate_random_moves(
        &self,
        r: &mut dyn JavaRandom,
        opts: &ScrambleOptions,
    ) -> Result<PuzzleStateAndGenerator<SkewbState>, Error> {
        let solver = SkewbSolver;
        let state = solver.random_state(r);
        let scramble = solver
            .generate_exactly(state, SKEWB_MIN_SCRAMBLE_LENGTH, opts.deterministic)?
            .ok_or_else(|| Error::Invariant("skewb state has no length-11 generator".into()))?;
        let state = self.solved_state().apply_algorithm(&scramble)?;
        Ok(PuzzleStateAndGenerator {
            state,
            generator: scramble,
        })
    }
    /// Puzzle.generateWcaScramble; the distance check's solver RNG follows
    /// the same mode (only the existence of a solution matters).
    fn generate_wca_scramble(
        &self,
        r: &mut dyn JavaRandom,
        opts: &ScrambleOptions,
    ) -> Result<String, Error> {
        loop {
            let result = self.generate_random_moves(r, opts)?;
            if self
                .solve_in_with(
                    &result.state,
                    self.wca_min_scramble_distance() - 1,
                    opts.deterministic,
                )?
                .is_none()
            {
                return Ok(result.generator);
            }
        }
    }
}
