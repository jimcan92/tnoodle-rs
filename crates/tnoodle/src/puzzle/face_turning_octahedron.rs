//! Port of puzzle/FaceTurningOctahedronPuzzle.java (state model, scrambling
//! and drawing).
use crate::{
    fto3phase::{FtoCubie, Search},
    rng::JavaRandom,
    scrambles::{
        java_string_map_order, ColorScheme, Error, Puzzle, PuzzleState, PuzzleStateAndGenerator,
        ScrambleOptions,
    },
    svglite::{Color, Dimension, Element, Svg},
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
    fn default_color_scheme(&self) -> Result<ColorScheme, Error> {
        Ok(super::default_scheme(&[
            ("B", Color::BLUE),
            ("D", Color::YELLOW),
            ("F", Color::GREEN),
            ("L", Color::PURPLE),
            ("R", Color::RED),
            ("U", Color::WHITE),
            ("BL", Color::ORANGE),
            ("BR", Color::GRAY),
        ]))
    }
    fn preferred_size(&self) -> Result<Dimension, Error> {
        Ok(fto_preferred_size())
    }
    fn draw_state(
        &self,
        state: &FaceTurningOctahedronState,
        scheme: &ColorScheme,
    ) -> Result<Svg, Error> {
        let mut svg = Element::svg(fto_preferred_size());
        svg.set_stroke_style(1, 10, "round");
        let colors: Vec<Option<Color>> = MOVE_NAMES[..8]
            .iter()
            .map(|f| scheme.get(f).copied())
            .collect();
        for (face, stickers) in state.image.iter().enumerate() {
            draw_face(&mut svg, &colors, stickers, face > 3, face % 4);
        }
        Ok(svg)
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

/* Drawing (FaceTurningOctahedronPuzzle). */
const STICKER_SIZE: i32 = 30;
const CENTER_GAP_SIZE: i32 = 12;
const FACE_GAP_SIZE: i32 = 3;
const MARGIN: i32 = 5;

fn fto_preferred_size() -> Dimension {
    Dimension::new(
        (3 * 2 * STICKER_SIZE) + CENTER_GAP_SIZE + (2 * MARGIN),
        (3 * STICKER_SIZE) + (2 * MARGIN),
    )
}

type Pt = [f64; 2];

fn rotate_point(p: Pt, center: Pt) -> Pt {
    let (x, y, h, k) = (p[0], p[1], center[0], center[1]);
    [h - (y - k), k + (x - h)]
}

fn translate_point_right(p: Pt) -> Pt {
    [
        p[0] + (STICKER_SIZE * 3) as f64 + CENTER_GAP_SIZE as f64,
        p[1],
    ]
}

/// Barycentric interpolation with weights i/3 and j/3.
fn face_point(a: Pt, b: Pt, c: Pt, i: i32, j: i32) -> Pt {
    let b_weight = i as f64 / 3.0;
    let c_weight = j as f64 / 3.0;
    let a_weight = 1.0 - b_weight - c_weight;
    [
        a_weight * a[0] + b_weight * b[0] + c_weight * c[0],
        a_weight * a[1] + b_weight * b[1] + c_weight * c[1],
    ]
}

fn triangle(a: Pt, b: Pt, c: Pt) -> Element {
    let mut p = Element::path();
    p.move_to(a[0], a[1]);
    p.line_to(b[0], b[1]);
    p.line_to(c[0], c[1]);
    p.close_path();
    p
}

fn sticker(a: Pt, b: Pt, c: Pt, color: Option<Color>) -> Element {
    let mut p = Element::path();
    p.set_stroke(Some(Color::BLACK));
    p.set_fill(color);
    p.move_to(a[0], a[1]);
    p.line_to(b[0], b[1]);
    p.line_to(c[0], c[1]);
    p.close_path();
    p
}

fn draw_face(
    svg: &mut Svg,
    scheme: &[Option<Color>],
    sticker_colors: &[i32; 9],
    right_side: bool,
    direction: usize,
) {
    let m = MARGIN as f64;
    let half = STICKER_SIZE as f64 * 1.5;
    let gap = FACE_GAP_SIZE as f64;
    let mut a = [m + half, m + half - gap];
    let mut b = [m, (MARGIN - FACE_GAP_SIZE) as f64];
    let mut c = [
        (3 * STICKER_SIZE + MARGIN) as f64,
        (MARGIN - FACE_GAP_SIZE) as f64,
    ];
    let center = [m + half, m + half];
    for _ in 0..direction {
        a = rotate_point(a, center);
        b = rotate_point(b, center);
        c = rotate_point(c, center);
    }
    if right_side {
        a = translate_point_right(a);
        b = translate_point_right(b);
        c = translate_point_right(c);
    }
    let mut outline = triangle(a, b, c);
    outline.set_fill(Some(Color::WHITE));
    outline.set_stroke(Some(Color::BLACK));
    svg.append_child(outline);
    let mut sticker_index = 0;
    let mut next_color = || {
        let color = scheme[sticker_colors[sticker_index] as usize];
        sticker_index += 1;
        color
    };
    for i in 0..3 {
        for j in 0..3 - i {
            if i + j < 2 {
                let p0 = face_point(a, b, c, i + 1, j);
                let p1 = face_point(a, b, c, i, j + 1);
                let p2 = face_point(a, b, c, i + 1, j + 1);
                svg.append_child(sticker(p0, p1, p2, next_color()));
            }
            let p0 = face_point(a, b, c, i, j);
            let p1 = face_point(a, b, c, i + 1, j);
            let p2 = face_point(a, b, c, i, j + 1);
            svg.append_child(sticker(p0, p1, p2, next_color()));
        }
    }
}
