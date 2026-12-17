//! Port of puzzle/MegaminxPuzzle.java (sticker image model, Pochmann-style
//! scrambles and drawing).
use crate::{
    rng::JavaRandom,
    scrambles::{
        java_string_map_order, ColorScheme, Error, Puzzle, PuzzleState, PuzzleStateAndGenerator,
        ScrambleOptions,
    },
    svglite::{d2s, Color, Dimension, Element, Point2D, Svg},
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
    fn default_color_scheme(&self) -> Result<ColorScheme, Error> {
        Ok(super::default_scheme(&[
            ("U", Color::WHITE),
            ("BL", Color::YELLOW_GOLD),
            ("BR", Color::BLUE_NAVY),
            ("R", Color::RED_VERMILION),
            ("F", Color::GREEN_DARK),
            ("L", Color::PURPLE_ORCHID),
            ("D", Color::GRAY_MEDIUM),
            ("DR", Color::YELLOW_CREAM),
            ("DBR", Color::PINK),
            ("B", Color::GREEN_LIME),
            ("DBL", Color::ORANGE_TANGERINE),
            ("DL", Color::BLUE_SKY),
        ]))
    }
    fn preferred_size(&self) -> Result<Dimension, Error> {
        Ok(megaminx_image_size())
    }
    fn draw_state(&self, state: &MegaminxState, scheme: &ColorScheme) -> Result<Svg, Error> {
        let mut svg = Element::svg(megaminx_image_size());
        let geometry = Geometry::new();
        for face in FACE_DRAW_ORDER {
            let f = face as usize;
            let rotate_counter_clockwise = match f {
                0 => 0,
                1..=5 => 1,
                _ => 2,
            };
            let label = matches!(face, MegaminxFace::U | MegaminxFace::F).then(|| face.name());
            draw_pentagon(
                &mut svg,
                &geometry.face_boundary(face),
                &state.image[f],
                rotate_counter_clockwise,
                label,
                scheme,
            );
        }
        Ok(svg)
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

/* Drawing (MegaminxPuzzle "Functions to display the puzzle"). */
const GAP: i32 = 2;
const MINX_RAD: i32 = 30;

/// Iteration order of Java's `HashMap<Face, Path>` in drawMinx. Enum keys
/// hash by JVM identity hash, so the order is not derivable from the source;
/// this is the order in every fixture SVG (both sets, generated in separate
/// JVMs, all identical).
const FACE_DRAW_ORDER: [MegaminxFace; 12] = [
    MegaminxFace::DR,
    MegaminxFace::B,
    MegaminxFace::DBL,
    MegaminxFace::U,
    MegaminxFace::BL,
    MegaminxFace::R,
    MegaminxFace::L,
    MegaminxFace::DL,
    MegaminxFace::F,
    MegaminxFace::BR,
    MegaminxFace::DBR,
    MegaminxFace::D,
];

fn megaminx_image_size() -> Dimension {
    use std::f64::consts::PI;
    let unfold_height = 2.0 + 3.0 * (0.3 * PI).sin() + (0.1 * PI).sin();
    let unfold_width = 4.0 * (0.1 * PI).cos() + 2.0 * (0.3 * PI).cos();
    Dimension::new(
        (unfold_width * 2.0 * MINX_RAD as f64 + (3 * GAP) as f64) as i32,
        (unfold_height * MINX_RAD as f64 + (2 * GAP) as f64) as i32,
    )
}

/// The instance fields used by getFaceBoundaries.
struct Geometry {
    x: f64,
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    e: f64,
    left_center_x: f64,
    left_center_y: f64,
    shift: f64,
}

impl Geometry {
    fn new() -> Self {
        use std::f64::consts::PI;
        let rad = MINX_RAD as f64;
        let gap = GAP as f64;
        let x = rad * (2.0 * (1.0 - (0.6 * PI).cos())).sqrt();
        let a = rad * (0.1 * PI).cos();
        let b = x * (0.1 * PI).cos();
        let c = x * (0.3 * PI).cos();
        let d = x * (0.1 * PI).sin();
        let e = x * (0.3 * PI).sin();
        let left_center_x = gap + a + b + d / 2.0;
        let left_center_y = gap + x + rad - d;
        let f = (0.1 * PI).cos();
        let gg = (0.2 * PI).cos();
        let magic_shift_number = d * 0.6 + rad * (f + gg);
        let shift = left_center_x + magic_shift_number;
        Self {
            x,
            a,
            b,
            c,
            d,
            e,
            left_center_x,
            left_center_y,
            shift,
        }
    }

    /// getFaceBoundaries().get(face).
    fn face_boundary(&self, face: MegaminxFace) -> Element {
        use MegaminxFace::*;
        let Self {
            x,
            a,
            b,
            c,
            d,
            e,
            left_center_x: lx,
            left_center_y: ly,
            shift,
        } = *self;
        let (gap, rad) = (GAP as f64, MINX_RAD as f64);
        let (px, py, up) = match face {
            U => (lx, ly, true),
            BL => (lx - c, ly - e, false),
            BR => (lx + c, ly - e, false),
            R => (lx + b, ly + d, false),
            F => (lx, ly + x, false),
            L => (lx - b, ly + d, false),
            D => (shift + gap + a + b, gap + x + rad, false),
            DR => (shift + gap + a + b - c, gap + x + e + rad, true),
            DBR => (shift + gap + a, gap + x - d + rad, true),
            B => (shift + gap + a + b, gap + rad, true),
            DBL => (shift + gap + a + 2.0 * b, gap + x - d + rad, true),
            DL => (shift + gap + a + b + c, gap + x + e + rad, true),
        };
        let mut p = pentagon(up);
        p.translate(px, py);
        p
    }
}

fn pentagon(pointup: bool) -> Element {
    let mut angs = [1.3, 1.7, 0.1, 0.5, 0.9];
    for a in &mut angs {
        if pointup {
            *a -= 0.2;
        }
        *a *= std::f64::consts::PI;
    }
    let rad = MINX_RAD as f64;
    let pts: Vec<(f64, f64)> = angs
        .iter()
        .map(|a| (rad * a.cos(), rad * a.sin()))
        .collect();
    let mut p = Element::path();
    p.move_to(pts[0].0, pts[0].1);
    for &(x, y) in &pts[1..] {
        p.line_to(x, y);
    }
    p.line_to(pts[0].0, pts[0].1);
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

fn draw_pentagon(
    g: &mut Svg,
    p: &Element,
    state: &[u8; 11],
    rotate_counter_clockwise: usize,
    label: Option<&str>,
    scheme: &ColorScheme,
) {
    let mut xpoints = [0.0; 5];
    let mut ypoints = [0.0; 5];
    for (ch, c) in p.path_commands().iter().take(5).enumerate() {
        xpoints[ch] = c.coords[0];
        ypoints[ch] = c.coords[1];
    }
    let mut xs = [0.0; 10];
    let mut ys = [0.0; 10];
    for i in 0..5 {
        xs[i] = 0.4 * xpoints[(i + 1) % 5] + 0.6 * xpoints[i];
        ys[i] = 0.4 * ypoints[(i + 1) % 5] + 0.6 * ypoints[i];
        xs[i + 5] = 0.6 * xpoints[(i + 1) % 5] + 0.4 * xpoints[i];
        ys[i + 5] = 0.6 * ypoints[(i + 1) % 5] + 0.4 * ypoints[i];
    }
    let mut ps: Vec<Element> = (0..11).map(|_| Element::path()).collect();
    let mut intpent = [Point2D::new(0.0, 0.0); 5];
    for i in 0..5 {
        let (j, k) = (5 + (3 + i) % 5, 5 + (4 + i) % 5);
        intpent[i] = line_intersection(
            xs[i],
            ys[i],
            xs[j],
            ys[j],
            xs[(i + 1) % 5],
            ys[(i + 1) % 5],
            xs[k],
            ys[k],
        );
        if i == 0 {
            ps[10].move_to(intpent[i].x, intpent[i].y);
        } else {
            ps[10].line_to(intpent[i].x, intpent[i].y);
        }
    }
    ps[10].close_path();
    for i in 0..5 {
        let k = 5 + (4 + i) % 5;
        let p = &mut ps[2 * i];
        p.move_to(xpoints[i], ypoints[i]);
        p.line_to(xs[i], ys[i]);
        p.line_to(intpent[i].x, intpent[i].y);
        p.line_to(xs[k], ys[k]);
        p.close_path();
        let p = &mut ps[2 * i + 1];
        p.move_to(xs[i], ys[i]);
        p.line_to(xs[i + 5], ys[i + 5]);
        p.line_to(intpent[(i + 1) % 5].x, intpent[(i + 1) % 5].y);
        p.line_to(intpent[i].x, intpent[i].y);
        p.close_path();
    }
    for (i, mut p) in ps.into_iter().enumerate() {
        let j = if i < 10 {
            (i + 2 * rotate_counter_clockwise) % 10
        } else {
            i
        };
        p.set_stroke(Some(Color::BLACK));
        let face = MegaminxFace::ALL[state[j] as usize].name();
        p.set_fill(scheme.get(face).copied());
        g.append_child(p);
    }
    if let Some(label) = label {
        let mut center_x = 0.0;
        let mut center_y = 0.0;
        let mut min_height = f64::MAX;
        // Java's Double.MIN_VALUE: the smallest positive double.
        let mut max_height = f64::from_bits(1);
        for pt in &intpent {
            center_x += pt.x;
            center_y += pt.y;
            if pt.y < min_height {
                min_height = pt.y;
            }
            if pt.y > max_height {
                max_height = pt.y;
            }
        }
        center_x /= intpent.len() as f64;
        center_y /= intpent.len() as f64;
        let mut text = Element::text(label, center_x, center_y);
        text.set_style("font-family", "sans-serif");
        text.set_attribute("text-anchor", "middle");
        let pentagon_height = (max_height - min_height).abs();
        // Math.round(double) returns a long, printed back as a double. The
        // value is >= 0, where Java's round-half-up equals f64::round.
        let vertical_shift_px = (pentagon_height * 0.2).round();
        text.set_attribute("dy", format!("{}px", d2s(vertical_shift_px)));
        g.append_child(text);
    }
}
