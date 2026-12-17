//! Port of puzzle/ClockPuzzle.java (dial positions and the fixed-order WCA scramble).
//! TODO(drawing phase): getDefaultColorScheme/getPreferredSize/drawScramble.
use std::hash::{Hash, Hasher};

use crate::{
    rng::JavaRandom,
    scrambles::{Error, Puzzle, PuzzleState, PuzzleStateAndGenerator, ScrambleOptions},
};

/// ClockPuzzle.turns, in upstream order.
pub const CLOCK_TURNS: [&str; 9] = ["UR", "DR", "DL", "UL", "U", "R", "D", "L", "ALL"];

/// ClockPuzzle.moves: per turn, how each of the 18 dials (9 front, 9 back) moves.
const MOVES: [[i32; 18]; 9] = [
    [0, 1, 1, 0, 1, 1, 0, 0, 0, -1, 0, 0, 0, 0, 0, 0, 0, 0], // UR
    [0, 0, 0, 0, 1, 1, 0, 1, 1, 0, 0, 0, 0, 0, 0, -1, 0, 0], // DR
    [0, 0, 0, 1, 1, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, -1], // DL
    [1, 1, 0, 1, 1, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0, 0], // UL
    [1, 1, 1, 1, 1, 1, 0, 0, 0, -1, 0, -1, 0, 0, 0, 0, 0, 0], // U
    [0, 1, 1, 0, 1, 1, 0, 1, 1, -1, 0, 0, 0, 0, 0, -1, 0, 0], // R
    [0, 0, 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, -1, 0, -1], // D
    [1, 1, 0, 1, 1, 0, 1, 1, 0, 0, 0, -1, 0, 0, 0, 0, 0, -1], // L
    [1, 1, 1, 1, 1, 1, 1, 1, 1, -1, 0, -1, 0, 0, 0, -1, 0, -1], // ALL
];

/// ClockState: 18 dial positions (0..12) and which side faces the solver.
/// Like upstream, equality and hashing look only at the dials, not `right_side_up`.
#[derive(Clone, Debug)]
pub struct ClockState {
    posit: [i32; 18],
    right_side_up: bool,
}
impl PartialEq for ClockState {
    fn eq(&self, other: &Self) -> bool {
        self.posit == other.posit
    }
}
impl Eq for ClockState {}
impl Hash for ClockState {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.posit.hash(state);
    }
}
impl Default for ClockState {
    fn default() -> Self {
        Self::solved()
    }
}
impl ClockState {
    pub fn solved() -> Self {
        Self {
            posit: [0; 18],
            right_side_up: true,
        }
    }
    pub fn new(posit: [i32; 18], right_side_up: bool) -> Self {
        Self {
            posit,
            right_side_up,
        }
    }
    pub fn posit(&self) -> &[i32; 18] {
        &self.posit
    }
    pub fn right_side_up(&self) -> bool {
        self.right_side_up
    }
}
impl PuzzleState for ClockState {
    /// Arrays.hashCode(int[18]).
    fn java_hash_code(&self) -> i32 {
        self.posit
            .iter()
            .fold(1i32, |h, &v| h.wrapping_mul(31).wrapping_add(v))
    }
    /// For each turn, rot 0..12 named "<rot>+" (rot < 7) or "<12-rot>-", then "y2".
    fn successors_by_name(&self) -> Vec<(String, Self)> {
        let mut successors = Vec::with_capacity(CLOCK_TURNS.len() * 12 + 1);
        for (turn, name) in CLOCK_TURNS.iter().enumerate() {
            for rot in 0..12 {
                let posit: [i32; 18] =
                    std::array::from_fn(|p| (self.posit[p] + rot * MOVES[turn][p] + 12) % 12);
                let m = if rot < 7 {
                    format!("{name}{rot}+")
                } else {
                    format!("{name}{}-", 12 - rot)
                };
                successors.push((
                    m,
                    Self {
                        posit,
                        right_side_up: self.right_side_up,
                    },
                ));
            }
        }
        let mut posit = [0; 18];
        posit[9..].copy_from_slice(&self.posit[..9]);
        posit[..9].copy_from_slice(&self.posit[9..]);
        successors.push((
            "y2".to_string(),
            Self {
                posit,
                right_side_up: !self.right_side_up,
            },
        ));
        successors
    }
    fn solved_state(&self) -> Self {
        Self::solved()
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ClockPuzzle;
impl ClockPuzzle {
    pub fn new() -> Self {
        Self
    }
}

fn append_dial(scramble: &mut String, turn: &str, r: &mut dyn JavaRandom) {
    let t = r.next_int_bound(12) - 5;
    scramble.push_str(turn);
    scramble.push_str(&t.abs().to_string());
    scramble.push_str(if t >= 0 { "+ " } else { "- " });
}

impl Puzzle for ClockPuzzle {
    type State = ClockState;
    fn short_name(&self) -> &str {
        "clock"
    }
    fn long_name(&self) -> &str {
        "Clock"
    }
    fn random_move_count(&self) -> i32 {
        19
    }
    fn solved_state(&self) -> ClockState {
        ClockState::solved()
    }
    /// 9 dials, "y2", then the 5 back-side dials U R D L ALL; one nextInt(12) per dial.
    fn generate_random_moves(
        &self,
        r: &mut dyn JavaRandom,
        _opts: &ScrambleOptions,
    ) -> Result<PuzzleStateAndGenerator<ClockState>, Error> {
        let mut scramble = String::new();
        for turn in CLOCK_TURNS {
            append_dial(&mut scramble, turn, r);
        }
        scramble.push_str("y2 ");
        for turn in &CLOCK_TURNS[4..] {
            append_dial(&mut scramble, turn, r);
        }
        let scramble = scramble.trim().to_string();
        let state = self.solved_state().apply_algorithm(&scramble)?;
        Ok(PuzzleStateAndGenerator {
            state,
            generator: scramble,
        })
    }
}
