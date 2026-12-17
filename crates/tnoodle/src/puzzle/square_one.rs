//! Port of puzzle/SquareOnePuzzle.java (state model and scrambling).
//! TODO(drawing phase): getDefaultColorScheme/getPreferredSize/drawScramble.
use crate::{
    rng::JavaRandom,
    scrambles::{
        AlgorithmBuilder, Error, MergingMode, Puzzle, PuzzleState, PuzzleStateAndGenerator,
        ScrambleOptions,
    },
    sq12phase::{FullCube, Search, INVERSE_SOLUTION},
};

const SOLVED_PIECES: [u8; 24] = [
    0, 0, 1, 2, 2, 3, 4, 4, 5, 6, 6, 7, 8, 9, 9, 10, 11, 11, 12, 13, 13, 14, 15, 15,
];

/// Java String.trim(): strip leading/trailing chars <= U+0020.
fn java_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c <= '\u{20}')
}

/// Parse a "(top,bottom)" turn exactly as named by getSuccessorsByName.
fn parse_turn(m: &str) -> Option<(i32, i32)> {
    let (top, bottom) = m.strip_prefix('(')?.strip_suffix(')')?.split_once(',')?;
    let (top, bottom) = (top.parse::<i32>().ok()?, bottom.parse::<i32>().ok()?);
    let valid = (-5..=6).contains(&top)
        && (-5..=6).contains(&bottom)
        && (top, bottom) != (0, 0)
        && format!("({top},{bottom})") == m;
    valid.then_some((top, bottom))
}

/// slashabilityCostsByMove: |top| + |bottom| for every "(top,bottom)" turn.
fn slashability_cost(m: &str) -> Option<i32> {
    parse_turn(m).map(|(top, bottom)| top.abs() + bottom.abs())
}

/// SquareOneState: 24 pieces (12 top, 12 bottom) and the middle layer.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SquareOneState {
    slice_solved: bool,
    pieces: [u8; 24],
}

impl Default for SquareOneState {
    fn default() -> Self {
        Self::solved()
    }
}

impl SquareOneState {
    pub fn solved() -> Self {
        Self {
            slice_solved: true,
            pieces: SOLVED_PIECES,
        }
    }
    pub fn new(slice_solved: bool, pieces: [u8; 24]) -> Self {
        Self {
            slice_solved,
            pieces,
        }
    }
    pub fn slice_solved(&self) -> bool {
        self.slice_solved
    }
    pub fn pieces(&self) -> &[u8; 24] {
        &self.pieces
    }

    /// toFullCube().
    pub fn to_full_cube(&self) -> FullCube {
        const MAP1: [i32; 16] = [3, 2, 1, 0, 7, 6, 5, 4, 0xa, 0xb, 8, 9, 0xe, 0xf, 0xc, 0xd];
        const MAP2: [i32; 24] = [
            5, 4, 3, 2, 1, 0, 11, 10, 9, 8, 7, 6, 17, 16, 15, 14, 13, 12, 23, 22, 21, 20, 19, 18,
        ];
        let mut f = FullCube::new();
        for i in 0..24 {
            f.set_piece(MAP2[i], MAP1[self.pieces[i] as usize]);
        }
        f.set_piece(24, if self.slice_solved { 0 } else { 1 });
        f
    }

    fn do_slash(&self) -> [u8; 24] {
        let mut new_pieces = self.pieces;
        for i in 0..6 {
            new_pieces.swap(i + 12, i + 6);
        }
        new_pieces
    }

    pub fn can_slash(&self) -> bool {
        let p = &self.pieces;
        !(p[0] == p[11] || p[6] == p[5] || p[12] == p[23] || p[12 + 6] == p[(12 + 6) - 1])
    }

    fn do_rotate_top_and_bottom(&self, top: i32, bottom: i32) -> [u8; 24] {
        let top = ((-top % 12) + 12) % 12;
        let bottom = ((-bottom % 12) + 12) % 12;
        let mut new_pieces = self.pieces;
        for i in 0..12 {
            new_pieces[i] = self.pieces[(top as usize + i) % 12];
            new_pieces[i + 12] = self.pieces[12 + (bottom as usize + i) % 12];
        }
        new_pieces
    }

    /// SquareOneState.solveIn: sq12phase optimal solve, with the
    /// slashability setup move for unslashable states.
    pub fn solve_in(&self, n: i32) -> Result<Option<String>, Error> {
        // apparently sq12phase can neither represent nor solve "unslashable" squares
        if !self.can_slash() {
            let mut best: Option<(String, SquareOneState)> = None;
            let mut current_min = i32::MAX;
            for (m, s) in self.scramble_successors() {
                if let Some(cost) = slashability_cost(&m) {
                    if cost < current_min {
                        current_min = cost;
                        best = Some((m, s));
                    }
                }
            }
            return match best {
                None => Ok(None),
                Some((m, s)) => s.solve_with_slashability_in(n, &m, self, n - 1),
            };
        }
        let f = self.to_full_cube();
        Ok(Search::new()
            .solution_opt(&f, n, 0)
            .map(|s| java_trim(&s).to_string()))
    }

    fn solve_with_slashability_in(
        &self,
        n: i32,
        slashability_move: &str,
        pre_slashability_state: &SquareOneState,
        lower_threshold: i32,
    ) -> Result<Option<String>, Error> {
        if !self.can_slash() || n < lower_threshold {
            return Ok(None);
        }
        let Some(next_best_solution) = self.solve_in(n)? else {
            return Ok(None);
        };
        let mut ab = AlgorithmBuilder::new(
            MergingMode::CanonicalizeMoves,
            pre_slashability_state.clone(),
        );
        ab.append_move(slashability_move)?;
        ab.append_algorithm(&next_best_solution)?;
        if ab.get_total_cost() > n {
            return self.solve_with_slashability_in(
                n - 1,
                slashability_move,
                pre_slashability_state,
                lower_threshold,
            );
        }
        Ok(Some(ab.get_state_and_generator().generator))
    }
}

impl PuzzleState for SquareOneState {
    /// Arrays.hashCode(pieces) ^ (sliceSolved ? 1 : 0).
    fn java_hash_code(&self) -> i32 {
        let h = self
            .pieces
            .iter()
            .fold(1i32, |h, &v| h.wrapping_mul(31).wrapping_add(v as i32));
        h ^ i32::from(self.slice_solved)
    }
    fn successors_by_name(&self) -> Vec<(String, Self)> {
        let mut successors = Vec::with_capacity(144);
        for top in -5..=6 {
            for bottom in -5..=6 {
                if top == 0 && bottom == 0 {
                    // No use doing nothing =)
                    continue;
                }
                let pieces = self.do_rotate_top_and_bottom(top, bottom);
                successors.push((
                    format!("({top},{bottom})"),
                    Self::new(self.slice_solved, pieces),
                ));
            }
        }
        if self.can_slash() {
            successors.push(("/".into(), Self::new(!self.slice_solved, self.do_slash())));
        }
        successors
    }
    fn solved_state(&self) -> Self {
        Self::solved()
    }
    /// Fast path equal to a lookup in successors_by_name.
    fn apply(&self, move_name: &str) -> Result<Self, Error> {
        if move_name == "/" {
            if self.can_slash() {
                return Ok(Self::new(!self.slice_solved, self.do_slash()));
            }
        } else if let Some((top, bottom)) = parse_turn(move_name) {
            return Ok(Self::new(
                self.slice_solved,
                self.do_rotate_top_and_bottom(top, bottom),
            ));
        }
        Err(Error::InvalidMove(move_name.into()))
    }
    /// getScrambleSuccessors: LinkedHashMap order, slashable results only.
    fn scramble_successors(&self) -> Vec<(String, Self)> {
        self.successors_by_name()
            .into_iter()
            .filter(|(_, s)| s.can_slash())
            .collect()
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SquareOnePuzzle;
impl SquareOnePuzzle {
    pub fn new() -> Self {
        Self
    }
}
impl Puzzle for SquareOnePuzzle {
    type State = SquareOneState;
    fn short_name(&self) -> &str {
        "sq1"
    }
    fn long_name(&self) -> &str {
        "Square-1"
    }
    fn wca_min_scramble_distance(&self) -> i32 {
        11
    }
    fn random_move_count(&self) -> i32 {
        40
    }
    fn solved_state(&self) -> SquareOneState {
        SquareOneState::solved()
    }
    /// SquareOneState.solveIn (no generic isSolved shortcut upstream).
    fn solve_in(&self, state: &SquareOneState, n: i32) -> Result<Option<String>, Error> {
        state.solve_in(n)
    }
    fn generate_random_moves(
        &self,
        r: &mut dyn JavaRandom,
        _opts: &ScrambleOptions,
    ) -> Result<PuzzleStateAndGenerator<SquareOneState>, Error> {
        let random_state = FullCube::random_cube(r);
        let scramble = Search::new()
            .solution(&random_state, INVERSE_SOLUTION)
            .ok_or_else(|| Error::Invariant("sq12phase found no solution".into()))?;
        let scramble = java_trim(&scramble).to_string();
        let state = self.solved_state().apply_algorithm(&scramble)?;
        Ok(PuzzleStateAndGenerator {
            state,
            generator: scramble,
        })
    }
}
