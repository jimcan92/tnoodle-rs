//! Port of puzzle/SquareOnePuzzle.java (state model, scrambling and drawing).
use crate::{
    java::java_to_radians as to_radians,
    java::math::{cos, sin},
    rng::JavaRandom,
    scrambles::{
        AlgorithmBuilder, ColorScheme, Error, MergingMode, Puzzle, PuzzleState,
        PuzzleStateAndGenerator, ScrambleOptions,
    },
    sq12phase::{FullCube, Search, INVERSE_SOLUTION},
    svglite::{Color, Dimension, Element, Svg, Transform},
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
    fn default_color_scheme(&self) -> Result<ColorScheme, Error> {
        Ok(super::default_scheme(&[
            ("B", Color::ORANGE),
            ("D", Color::WHITE),
            ("F", Color::RED),
            ("L", Color::BLUE),
            ("R", Color::GREEN),
            ("U", Color::YELLOW),
        ]))
    }
    fn preferred_size(&self) -> Result<Dimension, Error> {
        Ok(sq1_image_size())
    }
    fn draw_state(&self, state: &SquareOneState, scheme: &ColorScheme) -> Result<Svg, Error> {
        Ok(draw_square_one(state, scheme))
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

/* Drawing (SquareOnePuzzle). */
const RADIUS: i32 = 32;
const MULTIPLIER: f64 = 1.4;

fn radius_multiplier() -> f64 {
    2f64.sqrt() * cos(to_radians(15.0))
}

fn sq1_image_size() -> Dimension {
    let rm = radius_multiplier();
    Dimension::new(
        (2.0 * rm * MULTIPLIER * RADIUS as f64) as i32,
        (4.0 * rm * MULTIPLIER * RADIUS as f64) as i32,
    )
}

fn draw_square_one(state: &SquareOneState, scheme: &ColorScheme) -> Svg {
    let mut g = Element::svg(sq1_image_size());
    g.set_stroke_style(2, 10, "round");
    let color_scheme = super::scheme_colors(scheme, "LBRFUD");
    let dim = sq1_image_size();
    let (width, height) = (dim.width as f64, dim.height as f64);
    let radius = RADIUS as f64;
    let half_square_width = (radius * radius_multiplier() * MULTIPLIER) / 2f64.sqrt();
    let edge_width = (2 * RADIUS) as f64 * MULTIPLIER * sin(to_radians(15.0));
    let corner_width = half_square_width - edge_width / 2.0;
    let mid_x = width / 2.0 - half_square_width;
    let mid_y = height / 2.0 - radius * (MULTIPLIER - 1.0) / 2.0;
    let mid_h = radius * (MULTIPLIER - 1.0);
    let mut left_mid = Element::rectangle(mid_x, mid_y, corner_width, mid_h);
    left_mid.set_fill(color_scheme[3]); // front
    let mut right_mid;
    if state.slice_solved {
        right_mid = Element::rectangle(mid_x, mid_y, 2.0 * corner_width + edge_width, mid_h);
        right_mid.set_fill(color_scheme[3]); // front
    } else {
        right_mid = Element::rectangle(mid_x, mid_y, corner_width + edge_width, mid_h);
        right_mid.set_fill(color_scheme[1]); // back
    }
    // `new Rectangle(r)` re-sizes the attribute map from the source size.
    let mut right_outline = right_mid.java_copy();
    let mut left_outline = left_mid.java_copy();
    g.append_child(right_mid);
    g.append_child(left_mid);
    right_outline.set_stroke(Some(Color::BLACK));
    right_outline.set_fill(None);
    left_outline.set_stroke(Some(Color::BLACK));
    left_outline.set_fill(None);
    g.append_child(right_outline);
    g.append_child(left_outline);

    let x = width / 2.0;
    let mut y = height / 4.0;
    let mut transform = Transform::rotate_instance_about(to_radians(90.0 + 15.0), x, y);
    draw_face(
        &mut g,
        &mut transform,
        &state.pieces[..12],
        x,
        y,
        &color_scheme,
    );
    y *= 3.0;
    let mut transform = Transform::rotate_instance_about(to_radians(-90.0 - 15.0), x, y);
    draw_face(
        &mut g,
        &mut transform,
        &state.pieces[12..],
        x,
        y,
        &color_scheme,
    );
    g
}

fn draw_face(
    g: &mut Svg,
    transform: &mut Transform,
    face: &[u8],
    x: f64,
    y: f64,
    scheme: &[Option<Color>],
) {
    let mut ch = 0;
    while ch < 12 {
        if ch < 11 && face[ch] == face[ch + 1] {
            ch += 1;
        }
        draw_piece(g, transform, face[ch], x, y, scheme);
        ch += 1;
    }
}

fn draw_piece(
    g: &mut Svg,
    transform: &mut Transform,
    piece: u8,
    x: f64,
    y: f64,
    scheme: &[Option<Color>],
) {
    let corner = is_corner_piece(piece);
    let degree = 30 * if corner { 2 } else { 1 };
    let mut p = if corner {
        corner_poly(x, y)
    } else {
        wedge_poly(x, y)
    };
    let cls = piece_colors(piece, scheme);
    for ch in (0..cls.len()).rev() {
        let mut path = std::mem::replace(&mut p[ch], Element::path());
        path.set_fill(cls[ch]);
        path.set_stroke(Some(Color::BLACK));
        path.set_transform(Some(transform));
        g.append_child(path);
    }
    transform.rotate_about(to_radians(degree as f64), x, y);
}

fn is_corner_piece(piece: u8) -> bool {
    (piece + if piece <= 7 { 0 } else { 1 }).is_multiple_of(2)
}

fn piece_colors(piece: u8, scheme: &[Option<Color>]) -> Vec<Option<Color>> {
    let up = piece <= 7;
    let top = if up { scheme[4] } else { scheme[5] };
    if is_corner_piece(piece) {
        let piece = if up { piece } else { 15 - piece } as usize;
        let mut a = scheme[(piece / 2 + 3) % 4];
        let mut b = scheme[piece / 2];
        if !up {
            std::mem::swap(&mut a, &mut b);
        }
        vec![top, a, b] // ordered counter-clockwise
    } else {
        let piece = if up { piece } else { 14 - piece } as usize;
        vec![top, scheme[piece / 2]]
    }
}

fn poly(points: &[(f64, f64)], x: f64, y: f64) -> Element {
    let mut p = Element::path();
    p.move_to(points[0].0, points[0].1);
    for &(px, py) in &points[1..] {
        p.line_to(px, py);
    }
    p.close_path();
    p.translate(x, y);
    p
}

fn wedge_poly(x: f64, y: f64) -> Vec<Element> {
    let radius = RADIUS as f64;
    let tempx = 3f64.sqrt() * radius / 2.0;
    let tempy = radius / 2.0;
    let m = MULTIPLIER;
    vec![
        poly(&[(0.0, 0.0), (radius, 0.0), (tempx, tempy)], x, y),
        poly(
            &[
                (radius, 0.0),
                (m * radius, 0.0),
                (m * tempx, m * tempy),
                (tempx, tempy),
            ],
            x,
            y,
        ),
    ]
}

fn corner_poly(x: f64, y: f64) -> Vec<Element> {
    let radius = RADIUS as f64;
    let tempx = radius * (1.0 + cos(to_radians(75.0)) / 2f64.sqrt());
    let tempy = radius * sin(to_radians(75.0)) / 2f64.sqrt();
    let temp_x = radius / 2.0;
    let temp_y = 3f64.sqrt() * radius / 2.0;
    let m = MULTIPLIER;
    vec![
        poly(
            &[(0.0, 0.0), (radius, 0.0), (tempx, tempy), (temp_x, temp_y)],
            x,
            y,
        ),
        poly(
            &[
                (radius, 0.0),
                (m * radius, 0.0),
                (m * tempx, m * tempy),
                (tempx, tempy),
            ],
            x,
            y,
        ),
        poly(
            &[
                (m * tempx, m * tempy),
                (tempx, tempy),
                (temp_x, temp_y),
                (m * temp_x, m * temp_y),
            ],
            x,
            y,
        ),
    ]
}
