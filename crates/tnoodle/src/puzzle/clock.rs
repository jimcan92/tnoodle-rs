//! Port of puzzle/ClockPuzzle.java (dial positions, the fixed-order WCA
//! scramble and drawing).
use std::hash::{Hash, Hasher};

use crate::{
    java::java_to_radians as to_radians,
    java::math::{acos, cos, sin},
    rng::JavaRandom,
    scrambles::{
        ColorScheme, Error, Puzzle, PuzzleState, PuzzleStateAndGenerator, ScrambleOptions,
    },
    svglite::{Color, Dimension, Element, Svg, Transform},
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
    fn default_color_scheme(&self) -> Result<ColorScheme, Error> {
        Ok(super::default_scheme(&[
            ("Front", Color::BLUE_DEEP),
            ("FrontClock", Color::BLUE_BRIGHT),
            ("FrontTopClock", Color::YELLOW_SUNFLOWER),
            ("FrontHand", Color::BLUE_DEEP),
            ("FrontHandBorder", Color::BLUE_DEEP),
            ("FrontPin", Color::BLUE_ICE),
            ("Back", Color::BLUE_BRIGHT),
            ("BackClock", Color::BLUE_DEEP),
            ("BackTopClock", Color::ORANGE_BRONZE),
            ("BackHand", Color::BLUE_BRIGHT),
            ("BackHandBorder", Color::BLUE_BRIGHT),
            ("BackPin", Color::BLUE_ASPHALT),
        ]))
    }
    fn preferred_size(&self) -> Result<Dimension, Error> {
        Ok(clock_preferred_size())
    }
    fn draw_state(&self, state: &ClockState, scheme: &ColorScheme) -> Result<Svg, Error> {
        let mut svg = Element::svg(clock_preferred_size());
        svg.set_stroke_style(STROKE_WIDTH, 10, "round");
        draw_background(&mut svg, state.right_side_up, scheme);
        for (i, &p) in state.posit.iter().enumerate() {
            draw_clock(&mut svg, i, p, state.right_side_up, scheme);
        }
        draw_pins(&mut svg, state.right_side_up, scheme);
        Ok(svg)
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

/* Drawing (ClockPuzzle). */
const STROKE_WIDTH: i32 = 2;
const FACE_STROKE_WIDTH: i32 = 1;
const RADIUS: i32 = 70;
const CLOCK_RADIUS: i32 = 14;
const CLOCK_OUTER_RADIUS: i32 = 21;
const POINT_RADIUS: i32 = (CLOCK_RADIUS + CLOCK_OUTER_RADIUS) / 2;
const TICK_MARK_RADIUS: i32 = 1;
const TOP_TICK_MARK_RADIUS: i32 = 2;
const ARROW_HEIGHT: i32 = 10;
const ARROW_RADIUS: i32 = 2;
const PIN_RADIUS: i32 = 4;
const GAP: i32 = 5;

fn arrow_angle() -> f64 {
    std::f64::consts::PI / 2.0 - acos(ARROW_RADIUS as f64 / ARROW_HEIGHT as f64)
}

fn clock_preferred_size() -> Dimension {
    Dimension::new(4 * (RADIUS + GAP), 2 * (RADIUS + GAP))
}

fn color(scheme: &ColorScheme, key: &str) -> Option<Color> {
    scheme.get(key).copied()
}

fn draw_background(g: &mut Svg, right_side_up: bool, scheme: &ColorScheme) {
    let color_string = if right_side_up {
        ["Front", "Back"]
    } else {
        ["Back", "Front"]
    };
    let corners = [-2 * CLOCK_OUTER_RADIUS, 2 * CLOCK_OUTER_RADIUS];
    for (s, side) in color_string.iter().enumerate() {
        let t = Transform::translate_instance(
            ((s as i32 * 2 + 1) * (RADIUS + GAP)) as f64,
            (RADIUS + GAP) as f64,
        );
        for cx in corners {
            for cy in corners {
                let mut c = Element::circle(cx as f64, cy as f64, CLOCK_OUTER_RADIUS as f64);
                c.set_transform(Some(&t));
                c.set_stroke(Some(Color::BLACK));
                g.append_child(c);
            }
        }
        let mut outer = Element::circle(0.0, 0.0, RADIUS as f64);
        outer.set_transform(Some(&t));
        outer.set_stroke(Some(Color::BLACK));
        outer.set_fill(color(scheme, side));
        g.append_child(outer);
        for cx in corners {
            for cy in corners {
                // float innerClockOuterRadius = clockOuterRadius - STROKE_WIDTH/2f;
                let inner = CLOCK_OUTER_RADIUS as f32 - STROKE_WIDTH as f32 / 2f32;
                let mut c = Element::circle(cx as f64, cy as f64, inner as f64);
                c.set_transform(Some(&t));
                c.set_fill(color(scheme, side));
                g.append_child(c);
            }
        }
        for i in -1..=1 {
            for j in -1..=1 {
                let mut t_copy = t;
                t_copy.translate(
                    (2 * i * CLOCK_OUTER_RADIUS) as f64,
                    (2 * j * CLOCK_OUTER_RADIUS) as f64,
                );
                let mut face = Element::circle(0.0, 0.0, CLOCK_RADIUS as f64);
                face.set_stroke_style(FACE_STROKE_WIDTH, 10, "round");
                face.set_stroke(Some(Color::BLACK));
                face.set_fill(color(scheme, &format!("{side}Clock")));
                face.set_transform(Some(&t_copy));
                g.append_child(face);
                for k in 0..12 {
                    let r = if k == 0 {
                        TOP_TICK_MARK_RADIUS
                    } else {
                        TICK_MARK_RADIUS
                    };
                    let mut tick = Element::circle(0.0, -POINT_RADIUS as f64, r as f64);
                    let top = if k == 0 { "Top" } else { "" };
                    tick.set_fill(color(scheme, &format!("{side}{top}Clock")));
                    tick.rotate(to_radians((30 * k) as f64));
                    tick.transform(&t_copy);
                    g.append_child(tick);
                }
            }
        }
    }
}

fn draw_clock(g: &mut Svg, clock: usize, position: i32, right_side_up: bool, scheme: &ColorScheme) {
    let mut t = Transform::identity();
    t.rotate(to_radians((position * 30) as f64));
    let side_prefix = if (clock < 9) ^ right_side_up {
        "Back"
    } else {
        "Front"
    };
    let mut clock = clock as i32;
    if clock < 9 {
        t.translate((RADIUS + GAP) as f64, (RADIUS + GAP) as f64);
    } else {
        t.translate((3 * (RADIUS + GAP)) as f64, (RADIUS + GAP) as f64);
        clock -= 9;
    }
    t.translate(
        (2 * ((clock % 3) - 1) * CLOCK_OUTER_RADIUS) as f64,
        (2 * ((clock / 3) - 1) * CLOCK_OUTER_RADIUS) as f64,
    );
    let (ar, angle) = (ARROW_RADIUS as f64, arrow_angle());
    let mut arrow = Element::path();
    arrow.move_to(0.0, 0.0);
    arrow.line_to(ar * cos(angle), -ar * sin(angle));
    arrow.line_to(0.0, -ARROW_HEIGHT as f64);
    arrow.line_to(-ar * cos(angle), -ar * sin(angle));
    arrow.close_path();
    arrow.set_stroke(color(scheme, &format!("{side_prefix}HandBorder")));
    arrow.set_transform(Some(&t));
    let mut hand_base = Element::circle(0.0, 0.0, ar);
    hand_base.set_stroke(color(scheme, &format!("{side_prefix}HandBorder")));
    hand_base.set_transform(Some(&t));
    // `new Path(arrow)` / `new Circle(handBase)`: Java copy constructors.
    let mut arrow2 = arrow.java_copy();
    let mut hand_base2 = hand_base.java_copy();
    g.append_child(arrow);
    g.append_child(hand_base);
    let hand = color(scheme, &format!("{side_prefix}Hand"));
    arrow2.set_fill(hand);
    arrow2.set_stroke(None);
    arrow2.set_transform(Some(&t));
    g.append_child(arrow2);
    hand_base2.set_fill(hand);
    hand_base2.set_stroke(None);
    hand_base2.set_transform(Some(&t));
    g.append_child(hand_base2);
}

fn draw_pins(g: &mut Svg, right_side_up: bool, scheme: &ColorScheme) {
    let mut t = Transform::identity();
    t.translate((RADIUS + GAP) as f64, (RADIUS + GAP) as f64);
    let (first, second) = if right_side_up {
        ("BackPin", "FrontPin")
    } else {
        ("FrontPin", "BackPin")
    };
    for key in [first, second] {
        if key == second {
            t.translate((2 * (RADIUS + GAP)) as f64, 0.0);
        }
        for i in [-1, 1] {
            for j in [-1, 1] {
                let mut tt = t;
                tt.translate(
                    (j * CLOCK_OUTER_RADIUS) as f64,
                    (i * CLOCK_OUTER_RADIUS) as f64,
                );
                let mut pin = Element::circle(0.0, 0.0, PIN_RADIUS as f64);
                pin.set_transform(Some(&tt));
                pin.set_fill(color(scheme, key));
                g.append_child(pin);
            }
        }
    }
}
