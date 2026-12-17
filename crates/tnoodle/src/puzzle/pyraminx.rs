//! Port of puzzle/PyraminxPuzzle.java (state model, scrambling and drawing).
use super::pyraminx_solver::{
    pack_corner_orient, pack_edge_orient, pack_edge_perm, PyraminxSolver, PyraminxSolverState,
};
use crate::{
    java::math::{cos, sin},
    rng::JavaRandom,
    scrambles::{
        ColorScheme, Error, Puzzle, PuzzleState, PuzzleStateAndGenerator, ScrambleOptions,
    },
    svglite::{Color, Dimension, Element, Point2D, Svg},
};

pub const PYRAMINX_MIN_SCRAMBLE_LENGTH: i32 = 11;
const SCRAMBLE_LENGTH_INCLUDES_TIPS: bool = true;

/// Sticker image: `image[face][sticker]` holds the face colour 0..4.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PyraminxState {
    image: [[u8; 9]; 4],
}
impl Default for PyraminxState {
    fn default() -> Self {
        Self::solved()
    }
}
impl PyraminxState {
    pub fn solved() -> Self {
        Self {
            image: std::array::from_fn(|face| [face as u8; 9]),
        }
    }
    pub fn image(&self) -> &[[u8; 9]; 4] {
        &self.image
    }
    #[allow(clippy::too_many_arguments)]
    fn swap(
        image: &mut [[u8; 9]; 4],
        f1: usize,
        s1: usize,
        f2: usize,
        s2: usize,
        f3: usize,
        s3: usize,
    ) {
        let temp = image[f1][s1];
        image[f1][s1] = image[f2][s2];
        image[f2][s2] = image[f3][s3];
        image[f3][s3] = temp;
    }
    fn turn_once(side: usize, image: &mut [[u8; 9]; 4]) {
        let cycles: [[usize; 6]; 3] = match side {
            0 => [[0, 8, 3, 8, 2, 2], [0, 1, 3, 1, 2, 4], [0, 2, 3, 2, 2, 5]],
            1 => [[2, 8, 1, 2, 0, 8], [2, 7, 1, 1, 0, 7], [2, 5, 1, 8, 0, 5]],
            2 => [[3, 8, 0, 5, 1, 5], [3, 7, 0, 4, 1, 4], [3, 5, 0, 2, 1, 2]],
            3 => [[1, 8, 2, 2, 3, 5], [1, 7, 2, 1, 3, 4], [1, 5, 2, 8, 3, 2]],
            _ => unreachable!(),
        };
        for [f1, s1, f2, s2, f3, s3] in cycles {
            Self::swap(image, f1, s1, f2, s2, f3, s3);
        }
        Self::turn_tip_once(side, image);
    }
    fn turn_tip_once(side: usize, image: &mut [[u8; 9]; 4]) {
        let [f1, s1, f2, s2, f3, s3] = match side {
            0 => [0, 0, 3, 0, 2, 3],
            1 => [0, 6, 2, 6, 1, 0],
            2 => [0, 3, 1, 3, 3, 6],
            3 => [1, 6, 2, 0, 3, 3],
            _ => unreachable!(),
        };
        Self::swap(image, f1, s1, f2, s2, f3, s3);
    }

    /// toPyraminxSolverState.
    pub fn to_solver_state(&self) -> PyraminxSolverState {
        let image = &self.image;
        let stickers_to_edges = [
            [image[0][5], image[1][2]],
            [image[0][8], image[2][5]],
            [image[1][8], image[2][8]],
            [image[0][2], image[3][8]],
            [image[1][5], image[3][5]],
            [image[2][2], image[3][2]],
        ];
        const COLOR_TO_VALUE: [i32; 4] = [0, 1, 2, 4];
        let edges: [i32; 6] = std::array::from_fn(|i| {
            let [a, b] = stickers_to_edges[i];
            let mut e = COLOR_TO_VALUE[a as usize] + COLOR_TO_VALUE[b as usize] - 1;
            if a > b {
                e += 8;
            }
            e
        });
        let stickers_to_corners = [
            [image[0][1], image[2][4], image[3][1]],
            [image[0][7], image[1][1], image[2][7]],
            [image[0][4], image[3][7], image[1][4]],
            [image[1][7], image[3][4], image[2][1]],
        ];
        let corners: [i32; 4] = std::array::from_fn(|i| {
            let [a, b, c] = stickers_to_corners[i];
            let mut corner = 0;
            if a < b && a < c {
                corner = 0;
            }
            if b < a && b < c {
                corner = 1;
            }
            if c < b && c < a {
                corner = 2;
            }
            corner
        });
        let stickers_to_tips = [
            [image[0][0], image[2][3], image[3][0]],
            [image[0][6], image[1][0], image[2][6]],
            [image[0][3], image[3][6], image[1][3]],
            [image[1][6], image[3][3], image[2][0]],
        ];
        let tips: [i32; 4] = std::array::from_fn(|i| {
            let primary = stickers_to_corners[i][0];
            // Java's while loop would run off the array for an impossible
            // state; states are only reachable through legal turns.
            stickers_to_tips[i]
                .iter()
                .position(|&s| s == primary)
                .expect("tip does not match its corner") as i32
        });
        PyraminxSolverState {
            edge_perm: pack_edge_perm(&edges),
            edge_orient: pack_edge_orient(&edges),
            corner_orient: pack_corner_orient(&corners),
            tips: pack_corner_orient(&tips),
        }
    }
}
impl PuzzleState for PyraminxState {
    /// Arrays.deepHashCode(int[4][9]).
    fn java_hash_code(&self) -> i32 {
        self.image.iter().fold(1i32, |h, face| {
            let fh = face
                .iter()
                .fold(1i32, |h, &v| h.wrapping_mul(31).wrapping_add(v as i32));
            h.wrapping_mul(31).wrapping_add(fh)
        })
    }
    fn successors_by_name(&self) -> Vec<(String, Self)> {
        let mut successors = Vec::with_capacity(16);
        for (axis, face) in "ulrb".chars().enumerate() {
            for tip in [true, false] {
                let face = if tip { face } else { face.to_ascii_uppercase() };
                for dir in 1..=2 {
                    let name = if dir == 2 {
                        format!("{face}'")
                    } else {
                        face.to_string()
                    };
                    let mut image = self.image;
                    for _ in 0..dir {
                        if tip {
                            Self::turn_tip_once(axis, &mut image);
                        } else {
                            Self::turn_once(axis, &mut image);
                        }
                    }
                    successors.push((name, Self { image }));
                }
            }
        }
        successors
    }
    fn solved_state(&self) -> Self {
        Self::solved()
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PyraminxPuzzle;
impl PyraminxPuzzle {
    pub fn new() -> Self {
        Self
    }
    /// PyraminxState.solveIn with an explicit move-order RNG mode (A8).
    pub fn solve_in_with(
        &self,
        state: &PyraminxState,
        n: i32,
        deterministic: bool,
    ) -> Result<Option<String>, Error> {
        PyraminxSolver.solve_in(
            state.to_solver_state(),
            n,
            SCRAMBLE_LENGTH_INCLUDES_TIPS,
            deterministic,
        )
    }
}
impl Puzzle for PyraminxPuzzle {
    type State = PyraminxState;
    fn short_name(&self) -> &str {
        "pyram"
    }
    fn long_name(&self) -> &str {
        "Pyraminx"
    }
    fn wca_min_scramble_distance(&self) -> i32 {
        6
    }
    fn random_move_count(&self) -> i32 {
        15
    }
    fn solved_state(&self) -> PyraminxState {
        PyraminxState::solved()
    }
    fn default_color_scheme(&self) -> Result<ColorScheme, Error> {
        Ok(super::default_scheme(&[
            ("F", Color::GREEN),
            ("D", Color::YELLOW),
            ("L", Color::RED),
            ("R", Color::BLUE),
        ]))
    }
    fn preferred_size(&self) -> Result<Dimension, Error> {
        Ok(pyraminx_image_size())
    }
    fn draw_state(&self, state: &PyraminxState, scheme: &ColorScheme) -> Result<Svg, Error> {
        let mut svg = Element::svg(pyraminx_image_size());
        svg.set_stroke_style(2, 10, "round");
        let scheme = super::scheme_colors(scheme, "FDLR");
        draw_minx(&mut svg, &scheme, &state.image);
        Ok(svg)
    }
    fn solve_in(&self, state: &PyraminxState, n: i32) -> Result<Option<String>, Error> {
        self.solve_in_with(state, n, false)
    }
    fn generate_random_moves(
        &self,
        r: &mut dyn JavaRandom,
        opts: &ScrambleOptions,
    ) -> Result<PuzzleStateAndGenerator<PyraminxState>, Error> {
        let solver = PyraminxSolver;
        let state = solver.random_state(r);
        let scramble = solver
            .generate_exactly(
                state,
                PYRAMINX_MIN_SCRAMBLE_LENGTH,
                false,
                opts.deterministic,
            )?
            .ok_or_else(|| Error::Invariant("pyraminx state has no length-11 generator".into()))?;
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

/* Drawing (PyraminxPuzzle "Functions to display the puzzle"). */
const PIECE_SIZE: i32 = 30;
const GAP: i32 = 5;

fn pyraminx_image_size() -> Dimension {
    Dimension::new(
        2 * 3 * PIECE_SIZE + 4 * GAP,
        (2.0 * 1.5 * 3f64.sqrt() * PIECE_SIZE as f64 + (3 * GAP) as f64) as i32,
    )
}

fn draw_minx(g: &mut Svg, scheme: &[Option<Color>], image: &[[u8; 9]; 4]) {
    let (gap, piece) = (GAP as f64, PIECE_SIZE as f64);
    let sqrt3 = 3f64.sqrt();
    let x0 = (2 * GAP + 3 * PIECE_SIZE) as f64;
    draw_triangle(g, x0, gap + sqrt3 * piece, true, &image[0], scheme);
    draw_triangle(
        g,
        x0,
        (2 * GAP) as f64 + 2.0 * sqrt3 * piece,
        false,
        &image[1],
        scheme,
    );
    draw_triangle(
        g,
        gap + 1.5 * piece,
        gap + sqrt3 / 2.0 * piece,
        false,
        &image[2],
        scheme,
    );
    draw_triangle(
        g,
        (3 * GAP) as f64 + 4.5 * piece,
        gap + sqrt3 / 2.0 * piece,
        false,
        &image[3],
        scheme,
    );
}

fn draw_triangle(g: &mut Svg, x: f64, y: f64, up: bool, state: &[u8; 9], scheme: &[Option<Color>]) {
    let mut p = triangle(up);
    p.translate(x, y);
    let mut xpoints = [0.0; 3];
    let mut ypoints = [0.0; 3];
    for (ch, c) in p.path_commands().iter().take(3).enumerate() {
        xpoints[ch] = c.coords[0];
        ypoints[ch] = c.coords[1];
    }
    let (third, two_thirds) = (1.0 / 3.0, 2.0 / 3.0);
    let mut xs = [0.0; 6];
    let mut ys = [0.0; 6];
    for i in 0..3 {
        xs[i] = third * xpoints[(i + 1) % 3] + two_thirds * xpoints[i];
        ys[i] = third * ypoints[(i + 1) % 3] + two_thirds * ypoints[i];
        xs[i + 3] = two_thirds * xpoints[(i + 1) % 3] + third * xpoints[i];
        ys[i + 3] = two_thirds * ypoints[(i + 1) % 3] + third * ypoints[i];
    }
    let mut ps: Vec<Element> = (0..9).map(|_| Element::path()).collect();
    let center = line_intersection(xs[0], ys[0], xs[4], ys[4], xs[2], ys[2], xs[3], ys[3]);
    for i in 0..3 {
        let j = 3 + (2 + i) % 3;
        let p = &mut ps[3 * i];
        p.move_to(xpoints[i], ypoints[i]);
        p.line_to(xs[i], ys[i]);
        p.line_to(xs[j], ys[j]);
        p.close_path();
        let p = &mut ps[3 * i + 1];
        p.move_to(xs[i], ys[i]);
        p.line_to(xs[j], ys[j]);
        p.line_to(center.x, center.y);
        p.close_path();
        let p = &mut ps[3 * i + 2];
        p.move_to(xs[i], ys[i]);
        p.line_to(xs[i + 3], ys[i + 3]);
        p.line_to(center.x, center.y);
        p.close_path();
    }
    for (i, mut sticker) in ps.into_iter().enumerate() {
        sticker.set_fill(scheme[state[i] as usize]);
        sticker.set_stroke(Some(Color::BLACK));
        g.append_child(sticker);
    }
}

fn triangle(pointup: bool) -> Element {
    let rad = (3f64.sqrt() * PIECE_SIZE as f64) as i32 as f64;
    let mut angs = [7.0 / 6.0, 11.0 / 6.0, 0.5];
    for a in &mut angs {
        if pointup {
            *a += 1.0 / 3.0;
        }
        *a *= std::f64::consts::PI;
    }
    let mut p = Element::path();
    for (ch, a) in angs.iter().enumerate() {
        let (x, y) = (rad * cos(*a), rad * sin(*a));
        if ch == 0 {
            p.move_to(x, y);
        } else {
            p.line_to(x, y);
        }
    }
    p.close_path();
    p
}

#[allow(clippy::too_many_arguments)]
fn line_intersection(
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
    x3: f64,
    y3: f64,
    x4: f64,
    y4: f64,
) -> Point2D {
    let det = |a: f64, b: f64, c: f64, d: f64| a * d - b * c;
    Point2D::new(
        det(det(x1, y1, x2, y2), x1 - x2, det(x3, y3, x4, y4), x3 - x4)
            / det(x1 - x2, y1 - y2, x3 - x4, y3 - y4),
        det(det(x1, y1, x2, y2), y1 - y2, det(x3, y3, x4, y4), y3 - y4)
            / det(x1 - x2, y1 - y2, x3 - x4, y3 - y4),
    )
}
