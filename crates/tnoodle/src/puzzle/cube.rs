//! Port of puzzle/CubePuzzle.java (state, moves and SVG drawing).
use super::two_by_two_solver::{pack_orient, pack_perm, TwoByTwoState};
use crate::{
    java::JavaHashMap,
    scrambles::{java_map_order, ColorScheme, Error, Puzzle, PuzzleState},
    svglite::{Color, Dimension, Element, Svg},
};
use std::{
    fmt,
    hash::{Hash, Hasher},
    sync::{Arc, OnceLock},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Face {
    R,
    U,
    F,
    L,
    D,
    B,
}
impl Face {
    pub const ALL: [Self; 6] = [Self::R, Self::U, Self::F, Self::L, Self::D, Self::B];
    pub fn opposite_face(self) -> Self {
        Self::ALL[(self as usize + 3) % 6]
    }
}
impl fmt::Display for Face {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(["R", "U", "F", "L", "D", "B"][*self as usize])
    }
}

/// Slice indices are zero-based from `face`; dir is 1, 2 or 3 quarter turns.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CubeMove {
    pub face: Face,
    pub dir: u8,
    pub inner_slice: usize,
    pub outer_slice: usize,
}
impl CubeMove {
    pub fn new(face: Face, dir: u8, inner_slice: usize) -> Self {
        assert!((1..=3).contains(&dir));
        Self {
            face,
            dir,
            inner_slice,
            outer_slice: 0,
        }
    }
    /// CubeMove.toString. None denotes the unnamed L/D/B whole-cube turns.
    /// Java tests innerSlice == 1 before the rotation case, even on 2x2.
    pub fn name(self, size: usize) -> Option<String> {
        assert_eq!(
            self.outer_slice, 0,
            "upstream has no notation for an inner-only slice"
        );
        assert!(self.inner_slice < size && (1..=3).contains(&self.dir));
        let base = match self.inner_slice {
            0 => self.face.to_string(),
            1 => format!("{}w", self.face),
            i if i == size - 1 => match self.face {
                Face::R => "x".into(),
                Face::U => "y".into(),
                Face::F => "z".into(),
                _ => return None,
            },
            i => format!("{}{}w", i + 1, self.face),
        };
        Some(format!("{base}{}", ["", "", "2", "'"][self.dir as usize]))
    }
}

const DEFAULT_LENGTHS: [i32; 12] = [0, 0, 25, 25, 40, 60, 80, 100, 120, 140, 160, 180];
#[derive(Clone, Debug)]
pub struct CubePuzzle {
    size: usize,
    short_name: String,
    long_name: String,
}
impl CubePuzzle {
    /// Upstream's useful cube sizes, 2 through 11; rejects degenerate 0/1 cubes.
    pub fn new(size: usize) -> Self {
        assert!(
            (2..DEFAULT_LENGTHS.len()).contains(&size),
            "invalid cube size"
        );
        Self {
            size,
            short_name: format!("{size}{size}{size}"),
            long_name: format!("{size}x{size}x{size}"),
        }
    }
    pub fn size(&self) -> usize {
        self.size
    }
    /// CubePuzzle.getRandomOrientationMoves: 6 choices for U then 4 for F.
    /// `thickness` is the innermost slice index, matching the Java argument.
    pub fn random_orientation_moves(&self, thickness: usize) -> Vec<Vec<CubeMove>> {
        assert!(thickness < self.size);
        let u = [
            None,
            Some((Face::R, 1)),
            Some((Face::R, 2)),
            Some((Face::R, 3)),
            Some((Face::F, 1)),
            Some((Face::F, 3)),
        ];
        let f = [
            None,
            Some((Face::U, 1)),
            Some((Face::U, 2)),
            Some((Face::U, 3)),
        ];
        u.into_iter()
            .flat_map(|a| {
                f.into_iter().map(move |b| {
                    [a, b]
                        .into_iter()
                        .flatten()
                        .map(|(face, dir)| CubeMove::new(face, dir, thickness))
                        .collect()
                })
            })
            .collect()
    }
}
impl Puzzle for CubePuzzle {
    type State = CubeState;
    fn short_name(&self) -> &str {
        &self.short_name
    }
    fn long_name(&self) -> &str {
        &self.long_name
    }
    fn random_move_count(&self) -> i32 {
        DEFAULT_LENGTHS[self.size]
    }
    fn solved_state(&self) -> CubeState {
        CubeState::solved(self.size)
    }
    crate::puzzle::cube::cube_drawing!();
}

const GAP: i32 = 2;
const CUBIE_SIZE: i32 = 10;

/// CubePuzzle.getDefaultColorScheme: `new HashMap<>(defaultColorScheme)`.
pub fn cube_default_color_scheme() -> ColorScheme {
    let mut scheme = JavaHashMap::new();
    for (face, color) in [
        ("B", Color::BLUE),
        ("D", Color::YELLOW),
        ("F", Color::GREEN),
        ("L", Color::ORANGE),
        ("R", Color::RED),
        ("U", Color::WHITE),
    ] {
        scheme.put(face, color);
    }
    JavaHashMap::copy_of(&scheme)
}

/// CubePuzzle.getPreferredSize (getImageSize(gap, cubieSize, size)).
pub fn cube_preferred_size(size: usize) -> Dimension {
    let size = size as i32;
    Dimension::new(
        (size * CUBIE_SIZE + GAP) * 4 + GAP,
        (size * CUBIE_SIZE + GAP) * 3 + GAP,
    )
}

/// CubeState.drawScramble: the net L, D, B, R, U, F (Java's paint order),
/// one rectangle per sticker, row by row.
pub fn draw_cube(state: &CubeState, scheme: &ColorScheme) -> Svg {
    let size = state.size();
    let n = size as i32 * CUBIE_SIZE;
    let mut svg = Element::svg(cube_preferred_size(size));
    for (face, x, y) in [
        (Face::L, GAP, 2 * GAP + n),
        (Face::D, 2 * GAP + n, 3 * GAP + 2 * n),
        (Face::B, 4 * GAP + 3 * n, 2 * GAP + n),
        (Face::R, 3 * GAP + 2 * n, 2 * GAP + n),
        (Face::U, 2 * GAP + n, GAP),
        (Face::F, 2 * GAP + n, 2 * GAP + n),
    ] {
        for row in 0..size {
            for col in 0..size {
                let tempx = x + col as i32 * CUBIE_SIZE;
                let tempy = y + row as i32 * CUBIE_SIZE;
                let mut rect = Element::rectangle(
                    tempx as f64,
                    tempy as f64,
                    CUBIE_SIZE as f64,
                    CUBIE_SIZE as f64,
                );
                let sticker = Face::ALL[state.sticker(face, row, col) as usize];
                rect.set_fill(scheme.get(&sticker.to_string()).copied());
                rect.set_stroke(Some(Color::BLACK));
                svg.append_child(rect);
            }
        }
    }
    svg
}

/// The CubePuzzle drawing hooks, for every `Puzzle` impl whose state is a
/// [`CubeState`] (the 333/444/... subclasses inherit them in Java).
macro_rules! cube_drawing {
    () => {
        fn default_color_scheme(
            &self,
        ) -> Result<$crate::scrambles::ColorScheme, $crate::scrambles::Error> {
            Ok($crate::puzzle::cube::cube_default_color_scheme())
        }
        fn preferred_size(&self) -> Result<$crate::svglite::Dimension, $crate::scrambles::Error> {
            Ok($crate::puzzle::cube::cube_preferred_size(
                $crate::scrambles::Puzzle::solved_state(self).size(),
            ))
        }
        fn draw_state(
            &self,
            state: &$crate::puzzle::CubeState,
            scheme: &$crate::scrambles::ColorScheme,
        ) -> Result<$crate::svglite::Svg, $crate::scrambles::Error> {
            Ok($crate::puzzle::cube::draw_cube(state, scheme))
        }
    };
}
pub(crate) use cube_drawing;

/// Flat face/row/column sticker image in R,U,F,L,D,B order. Cached normalization
/// is excluded from equality/hash; Arc makes immutable state clones inexpensive.
#[derive(Clone, Debug)]
pub struct CubeState {
    size: usize,
    image: Arc<[u8]>,
    normalized_image: OnceLock<Arc<[u8]>>,
}
impl PartialEq for CubeState {
    fn eq(&self, other: &Self) -> bool {
        self.size == other.size && self.image == other.image
    }
}
impl Eq for CubeState {}
impl Hash for CubeState {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.size.hash(h);
        self.image.hash(h);
    }
}
impl CubeState {
    fn from_flat(size: usize, image: Vec<u8>) -> Self {
        Self {
            size,
            image: image.into(),
            normalized_image: OnceLock::new(),
        }
    }
    pub fn solved(size: usize) -> Self {
        assert!(size >= 2, "invalid cube size");
        let image: Arc<[u8]> = (0..6)
            .flat_map(|f| std::iter::repeat_n(f, size * size))
            .collect();
        Self {
            size,
            normalized_image: OnceLock::from(image.clone()),
            image,
        }
    }
    /// Takes ownership of a structurally valid Java-style sticker image.
    /// As in Java, cubie solvability is the caller's responsibility.
    pub fn from_image(image: Vec<Vec<Vec<u8>>>) -> Result<Self, Error> {
        let size = image.first().map_or(0, Vec::len);
        if image.len() != 6
            || size < 2
            || image.iter().any(|f| {
                f.len() != size
                    || f.iter()
                        .any(|r| r.len() != size || r.iter().any(|&c| c >= 6))
            })
        {
            return Err(Error::Invariant("invalid cube sticker image".into()));
        }
        Ok(Self::from_flat(
            size,
            image.into_iter().flatten().flatten().collect(),
        ))
    }
    pub fn size(&self) -> usize {
        self.size
    }
    pub fn image(&self) -> &[u8] {
        &self.image
    }
    pub fn sticker(&self, face: Face, row: usize, col: usize) -> u8 {
        assert!(row < self.size && col < self.size);
        self.image[(face as usize * self.size + row) * self.size + col]
    }
    /// Applies a slice range without requiring that it has a notation name.
    pub fn apply_move(&self, m: CubeMove) -> Self {
        assert!(
            m.outer_slice <= m.inner_slice && m.inner_slice < self.size && (1..=3).contains(&m.dir)
        );
        let mut image = self.image.to_vec();
        for s in m.outer_slice..=m.inner_slice {
            slice(m.face, s, m.dir, self.size, &mut image);
        }
        Self::from_flat(self.size, image)
    }
    fn moves_within_slice(
        &self,
        max_slice: usize,
        include_redundant: bool,
    ) -> Vec<(String, CubeMove)> {
        let mut moves = vec![];
        for inner in 0..=max_slice {
            for face in Face::ALL {
                if !include_redundant
                    && self.size.is_multiple_of(2)
                    && inner == self.size / 2 - 1
                    && face as usize >= 3
                {
                    continue;
                }
                for dir in 1..=3 {
                    let m = CubeMove::new(face, dir, inner);
                    if let Some(name) = m.name(self.size) {
                        moves.push((name, m));
                    }
                }
            }
        }
        moves
    }
    pub fn successors_within_slice(
        &self,
        max_slice: usize,
        include_redundant: bool,
    ) -> Vec<(String, Self)> {
        assert!(max_slice < self.size);
        self.moves_within_slice(max_slice, include_redundant)
            .into_iter()
            .map(|(name, m)| (name, self.apply_move(m)))
            .collect()
    }
    /// CubePuzzle.getStickersByPiece: clockwise triples, primary U/D first.
    pub fn stickers_by_piece(&self) -> [[u8; 3]; 8] {
        use Face::*;
        let s = self.size - 1;
        let at = |f, r, c| self.sticker(f, r, c);
        [
            [at(U, s, s), at(R, 0, 0), at(F, 0, s)],
            [at(U, s, 0), at(F, 0, 0), at(L, 0, s)],
            [at(U, 0, s), at(B, 0, 0), at(R, 0, s)],
            [at(U, 0, 0), at(L, 0, 0), at(B, 0, s)],
            [at(D, 0, s), at(F, s, s), at(R, s, 0)],
            [at(D, 0, 0), at(L, s, s), at(F, s, 0)],
            [at(D, s, s), at(R, s, s), at(B, s, 0)],
            [at(D, s, 0), at(B, s, s), at(L, s, 0)],
        ]
    }
    /// CubeState.toTwoByTwoState: colors relative to the current BLD corner.
    pub fn to_two_by_two_state(&self) -> TwoByTwoState {
        let stickers = self.stickers_by_piece();
        let [d, b, l] = stickers[7];
        let u = (d + 3) % 6;
        let mut values = [0; 6];
        values[l as usize] = 1;
        values[b as usize] = 2;
        values[d as usize] = 4;
        let mut pieces = [0; 7];
        for (i, colors) in stickers.iter().take(7).enumerate() {
            let val = colors.iter().map(|&c| values[c as usize]).sum::<u8>();
            let orientation = colors
                .iter()
                .position(|&c| c == u || c == d)
                .expect("invalid corner colors");
            pieces[i] = ((orientation as u8) << 3) + val;
        }
        TwoByTwoState {
            permutation: pack_perm(&pieces),
            orientation: pack_orient(&pieces),
        }
    }
    /// CubeState.toFaceCube, 54 facelets in URFDLB order for min2phase.
    pub fn to_face_cube(&self) -> String {
        assert_eq!(self.size, 3);
        [Face::U, Face::R, Face::F, Face::D, Face::L, Face::B]
            .into_iter()
            .flat_map(|f| {
                let start = f as usize * 9;
                self.image[start..start + 9]
                    .iter()
                    .map(|&c| b"RUFLDB"[c as usize] as char)
            })
            .collect()
    }
    fn normalize_image(&self) -> Arc<[u8]> {
        let mut state = self.clone();
        let mut spins = 0;
        while !state.is_normalized() {
            assert!(spins < 2, "invalid BLD corner normalization");
            let stickers = state.stickers_by_piece();
            let goal = (1 << Face::B as u8) | (1 << Face::L as u8) | (1 << Face::D as u8);
            let idx = stickers
                .iter()
                .position(|cs| cs.iter().fold(0u8, |mask, &c| mask | (1 << c)) == goal)
                .expect("missing BLD corner");
            use Face::*;
            let (face, dir) = if stickers[idx][0] == D as u8 {
                if idx < 4 {
                    (F, 2)
                } else {
                    (
                        U,
                        match idx {
                            4 => 2,
                            5 => 1,
                            6 => 3,
                            _ => unreachable!(),
                        },
                    )
                }
            } else if stickers[idx][1] == D as u8 {
                (
                    match idx {
                        0 | 6 => F,
                        1 | 4 => L,
                        2 | 7 => R,
                        3 | 5 => B,
                        _ => unreachable!(),
                    },
                    1,
                )
            } else {
                (
                    match idx {
                        2 | 4 => F,
                        0 | 5 => L,
                        3 | 6 => R,
                        1 | 7 => B,
                        _ => unreachable!(),
                    },
                    1,
                )
            };
            state = state.apply_move(CubeMove::new(face, dir, self.size - 1));
            spins += 1;
        }
        state.image
    }
}
impl PuzzleState for CubeState {
    /// Arrays.deepHashCode(int[][][]): row hashes nested inside face hashes.
    fn java_hash_code(&self) -> i32 {
        self.image
            .chunks(self.size * self.size)
            .fold(1i32, |h, face| {
                let fh = face.chunks(self.size).fold(1i32, |h, row| {
                    let rh = row
                        .iter()
                        .fold(1i32, |h, &v| h.wrapping_mul(31).wrapping_add(v as i32));
                    h.wrapping_mul(31).wrapping_add(rh)
                });
                h.wrapping_mul(31).wrapping_add(fh)
            })
    }
    fn solved_state(&self) -> Self {
        Self::solved(self.size)
    }
    fn is_normalized(&self) -> bool {
        let s = self.size - 1;
        self.sticker(Face::B, s, s) == Face::B as u8
            && self.sticker(Face::L, s, 0) == Face::L as u8
            && self.sticker(Face::D, s, 0) == Face::D as u8
    }
    fn normalized(&self) -> Self {
        let image = self
            .normalized_image
            .get_or_init(|| self.normalize_image())
            .clone();
        Self {
            size: self.size,
            normalized_image: OnceLock::from(image.clone()),
            image,
        }
    }
    fn successors_by_name(&self) -> Vec<(String, Self)> {
        self.successors_within_slice(self.size - 1, true)
    }
    fn scramble_successors(&self) -> Vec<(String, Self)> {
        self.successors_within_slice(self.size / 2 - 1, false)
    }
    fn canonical_moves_by_state(&self) -> Vec<(Self, String)> {
        let entries = self
            .scramble_successors()
            .into_iter()
            .map(|(m, s)| (s, m))
            .collect();
        java_map_order(entries, |(s, _)| s.java_hash_code())
    }
    /// Same accepted names as getSuccessorsByName, without materializing every
    /// successor image just to apply one move.
    fn apply(&self, m: &str) -> Result<Self, Error> {
        self.moves_within_slice(self.size - 1, true)
            .into_iter()
            .find(|(name, _)| name == m)
            .map(|(_, m)| self.apply_move(m))
            .ok_or_else(|| Error::InvalidMove(m.into()))
    }
}

/// CubePuzzle.slice; image is indexed by face, row, column, in that order.
fn slice(face: Face, layer: usize, dir: u8, size: usize, image: &mut [u8]) {
    use Face::*;
    let (sface, s, mut d) = if matches!(face, L | D | B) {
        (face, layer, dir)
    } else {
        (face.opposite_face(), size - 1 - layer, 4 - dir)
    };
    for j in 0..size {
        let positions = match sface {
            L => [
                (U, j, s),
                (B, size - 1 - j, size - 1 - s),
                (D, j, s),
                (F, j, s),
            ],
            D => [
                (L, size - 1 - s, j),
                (B, size - 1 - s, j),
                (R, size - 1 - s, j),
                (F, size - 1 - s, j),
            ],
            B => [
                (U, s, j),
                (R, j, size - 1 - s),
                (D, size - 1 - s, size - 1 - j),
                (L, size - 1 - j, s),
            ],
            _ => unreachable!(),
        };
        swap(image, size, positions, d);
    }
    if layer == 0 || layer == size - 1 {
        let f = if layer == 0 {
            d = 4 - dir;
            face
        } else {
            d = dir;
            face.opposite_face()
        };
        for j in 0..size.div_ceil(2) {
            for k in 0..size / 2 {
                swap(
                    image,
                    size,
                    [
                        (f, j, k),
                        (f, k, size - 1 - j),
                        (f, size - 1 - j, size - 1 - k),
                        (f, size - 1 - k, j),
                    ],
                    d,
                );
            }
        }
    }
}
fn swap(image: &mut [u8], size: usize, positions: [(Face, usize, usize); 4], dir: u8) {
    let indices = positions.map(|(f, r, c)| (f as usize * size + r) * size + c);
    let old = indices.map(|i| image[i]);
    for i in 0..4 {
        image[indices[i]] = old[(i + dir as usize) % 4];
    }
}
