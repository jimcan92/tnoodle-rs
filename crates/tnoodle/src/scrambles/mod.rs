//! Port of tnoodle-lib's scrambles/Puzzle.java (generation and drawing API).
mod algorithm;
mod solver;
use crate::{
    java::JavaHashMap,
    rng::{JavaRandom, Sha1Prng},
    svglite::{Color, Dimension, Element, Svg},
};
pub use algorithm::{split_algorithm, AlgorithmBuilder, IndexAndMove, MergingMode};
pub use solver::solve_in;
use std::{collections::HashSet, fmt, hash::Hash};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidMove(String),
    InvalidScramble {
        algorithm: String,
        source: Box<Error>,
    },
    NoScrambleSuccessor,
    Invariant(String),
    UnknownPuzzle(String),
    NotYetPorted(String),
    EntropyUnavailable,
    ClockUnavailable,
    /// The puzzle has no SVG drawing yet (phase 14b).
    NotYetDrawable(String),
    /// `parseColorScheme` input rejected (Java returns `null`).
    InvalidColorScheme(String),
}
fn short_input(s: &str) -> std::borrow::Cow<'_, str> {
    match s.char_indices().nth(100) {
        Some((end, _)) => format!("{}…", &s[..end]).into(),
        None => s.into(),
    }
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMove(m) => write!(f, "Unrecognized turn {}", short_input(m)),
            Self::InvalidScramble { algorithm, source } => {
                write!(f, "Invalid scramble {:?}: {source}", short_input(algorithm))
            }
            Self::NoScrambleSuccessor => write!(f, "No non-redundant scramble successor"),
            Self::Invariant(m) => write!(f, "Puzzle invariant: {}", short_input(m)),
            Self::UnknownPuzzle(k) => write!(f, "Unknown puzzle: {}", short_input(k)),
            Self::NotYetPorted(k) => write!(f, "Puzzle {} is not yet ported", short_input(k)),
            Self::EntropyUnavailable => write!(
                f,
                "No entropy source: install one with tnoodle::host::set_entropy_source"
            ),
            Self::ClockUnavailable => write!(
                f,
                "No wall clock: install one with tnoodle::host::set_millis_clock \
                 or use deterministic mode"
            ),
            Self::NotYetDrawable(k) => write!(f, "Puzzle {} is not yet drawable", short_input(k)),
            Self::InvalidColorScheme(m) => write!(f, "Invalid color scheme: {}", short_input(m)),
        }
    }
}
impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidScramble { source, .. } => Some(source.as_ref()),
            _ => None,
        }
    }
}

/// A8 opt-in reproducibility policy, passed to every puzzle generation hook.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScrambleOptions {
    pub deterministic: bool,
}

/// Solver clock seam. A deterministic implementation advances once per
/// initPhase2Pre; a host implementation can supply elapsed milliseconds.
pub trait Clock {
    fn tick(&mut self);
    fn elapsed_millis(&self) -> u64;
}
#[derive(Default, Debug)]
pub struct VirtualClock {
    ticks: u64,
}
impl Clock for VirtualClock {
    fn tick(&mut self) {
        self.ticks = self.ticks.saturating_add(1);
    }
    fn elapsed_millis(&self) -> u64 {
        self.ticks
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PuzzleStateAndGenerator<S> {
    pub state: S,
    pub generator: String,
}

/// Immutable states; equality and hashing describe exact (not normalized) state.
pub trait PuzzleState: Clone + Eq + Hash {
    /// Upstream state's hashCode, used only for Java iteration compatibility.
    /// Rust Hash remains independent and is used for solver membership tests.
    fn java_hash_code(&self) -> i32;
    /// LinkedHashMap order, preferred notation first. Move names must be unique.
    fn successors_by_name(&self) -> Vec<(String, Self)>;
    fn solved_state(&self) -> Self;
    fn normalized(&self) -> Self {
        self.clone()
    }
    fn is_normalized(&self) -> bool {
        *self == self.normalized()
    }
    fn equals_normalized(&self, other: &Self) -> bool {
        self.normalized() == other.normalized()
    }
    fn is_solved(&self) -> bool {
        self.equals_normalized(&self.solved_state())
    }
    fn move_cost(&self, _move_name: &str) -> i32 {
        1
    }
    /// Puzzle.java:getCanonicalMovesByState. First notation wins for each
    /// normalized state. Java state-hash bucket order is preserved because it
    /// affects insertion order into the default scramble String map.
    fn canonical_moves_by_state(&self) -> Vec<(Self, String)> {
        let mut seen = HashSet::from([self.normalized()]);
        let entries = self
            .successors_by_name()
            .into_iter()
            .filter_map(|(m, s)| seen.insert(s.normalized()).then_some((s, m)))
            .collect();
        java_map_order(entries, |(s, _)| s.java_hash_code())
    }
    /// Java's default reverses canonical moves into a String HashMap.
    /// Overrides must return their upstream map's iteration order explicitly.
    fn scramble_successors(&self) -> Vec<(String, Self)> {
        let entries: Vec<_> = self
            .canonical_moves_by_state()
            .into_iter()
            .map(|(s, m)| (m, s))
            .collect();
        java_string_map_order(entries)
    }
    fn apply(&self, move_name: &str) -> Result<Self, Error> {
        self.successors_by_name()
            .into_iter()
            .find(|(m, _)| m == move_name)
            .map(|(_, s)| s)
            .ok_or_else(|| Error::InvalidMove(move_name.into()))
    }
    fn apply_algorithm(&self, algorithm: &str) -> Result<Self, Error> {
        let mut state = self.clone();
        for m in split_algorithm(algorithm) {
            state = state.apply(m).map_err(|source| Error::InvalidScramble {
                algorithm: algorithm.into(),
                source: Box::new(source),
            })?;
        }
        Ok(state)
    }
    fn moves_commute(&self, a: &str, b: &str) -> bool {
        match (
            self.apply(a).and_then(|s| s.apply(b)),
            self.apply(b).and_then(|s| s.apply(a)),
        ) {
            (Ok(a), Ok(b)) => a == b,
            _ => false,
        }
    }
}

/// String.hashCode uses UTF-16 code units, including surrogate pairs.
pub fn java_string_hash(s: &str) -> i32 {
    s.encode_utf16()
        .fold(0i32, |h, c| h.wrapping_mul(31).wrapping_add(c as i32))
}

/// HashMap bucket order for the small, non-treeified move maps used by puzzles.
/// Preserves bucket insertion order through resize splits. Keys must be unique.
/// Panics if a bucket treeifies (9 collisions at capacity >= 64); those unusual
/// puzzles must override canonical_moves_by_state / scramble_successors with
/// their upstream iteration order, including Java's tree tie-breaking policy.
pub fn java_string_map_order<S>(entries: Vec<(String, S)>) -> Vec<(String, S)> {
    java_map_order(entries, |(key, _)| java_string_hash(key))
}
pub(crate) fn java_map_order<T>(entries: Vec<T>, hash: impl Fn(&T) -> i32) -> Vec<T> {
    let mut buckets: Vec<Vec<(u32, T)>> = (0..16).map(|_| Vec::new()).collect();
    let mut size = 0;
    for entry in entries {
        let h = hash(&entry) as u32;
        let h = h ^ (h >> 16);
        let index = h as usize & (buckets.len() - 1);
        buckets[index].push((h, entry));
        size += 1;
        // HashMap treeifyBin resizes small tables before attempting a tree.
        let collision_resize = buckets[index].len() >= 9 && buckets.len() < 64;
        assert!(
            buckets[index].len() < 9 || buckets.len() < 64,
            "Java treeified collision bucket requires a puzzle-specific ordered successor override"
        );
        if collision_resize || size > buckets.len() * 3 / 4 {
            let capacity = buckets.len() * 2;
            let mut resized: Vec<Vec<(u32, T)>> = (0..capacity).map(|_| Vec::new()).collect();
            for (h, entry) in buckets.into_iter().flatten() {
                resized[h as usize & (capacity - 1)].push((h, entry));
            }
            buckets = resized;
        }
    }
    buckets
        .into_iter()
        .flatten()
        .map(|(_, entry)| entry)
        .collect()
}

/// Puzzle.java:choose, including a nextInt(1) call for the first element.
pub fn choose<T>(r: &mut dyn JavaRandom, items: impl IntoIterator<Item = T>) -> Option<T> {
    let mut chosen = None;
    for (i, item) in items.into_iter().enumerate() {
        let count = i32::try_from(i + 1).expect("too many choices");
        if r.next_int_bound(count) == 0 {
            chosen = Some(item);
        }
    }
    chosen
}

/// Face name -> colour, a `java.util.HashMap<String, Color>` (iteration order
/// is Java's).
pub type ColorScheme = JavaHashMap<Color>;

/// `scheme.split(",")`: Java drops trailing empty strings.
fn java_split_comma(s: &str) -> Vec<&str> {
    let mut parts: Vec<&str> = s.split(',').collect();
    while parts.last() == Some(&"") {
        parts.pop();
    }
    parts
}

/// Typed puzzle interface. Use `DynPuzzle` when erasing the associated state.
pub trait Puzzle {
    type State: PuzzleState;
    fn short_name(&self) -> &str;
    fn long_name(&self) -> &str;
    fn wca_min_scramble_distance(&self) -> i32 {
        2
    }
    fn random_move_count(&self) -> i32;
    fn solved_state(&self) -> Self::State;
    fn solve_in(&self, state: &Self::State, n: i32) -> Result<Option<String>, Error> {
        if state.is_solved() {
            return Ok(Some(String::new()));
        }
        if self.wca_min_scramble_distance() > 2 {
            return Err(Error::Invariant(
                "implement a custom solver for minimum distance > 2".into(),
            ));
        }
        solve_in(state, n)
    }
    /// Puzzle.java:generateRandomMoves; remove each sampled move before testing
    /// redundancy, retaining the order of all remaining successors.
    fn generate_random_moves(
        &self,
        r: &mut dyn JavaRandom,
        _opts: &ScrambleOptions,
    ) -> Result<PuzzleStateAndGenerator<Self::State>, Error> {
        let mut ab = AlgorithmBuilder::new(MergingMode::NoMerging, self.solved_state());
        while ab.get_total_cost() < self.random_move_count() {
            let mut successors = ab.get_state().scramble_successors();
            loop {
                let index = choose(r, 0..successors.len()).ok_or(Error::NoScrambleSuccessor)?;
                let (m, _) = successors.remove(index);
                if !ab.is_redundant(&m)? {
                    ab.append_move(&m)?;
                    break;
                }
            }
        }
        Ok(ab.get_state_and_generator())
    }
    /// `getDefaultColorScheme()`: a *new* map. Puzzles without a drawing yet
    /// return [`Error::NotYetDrawable`] from this and the other drawing hooks.
    fn default_color_scheme(&self) -> Result<ColorScheme, Error> {
        Err(Error::NotYetDrawable(self.short_name().into()))
    }
    /// `getPreferredSize()`.
    fn preferred_size(&self) -> Result<Dimension, Error> {
        Err(Error::NotYetDrawable(self.short_name().into()))
    }
    /// `PuzzleState.drawScramble(colorScheme)`; `scheme` holds every face.
    fn draw_state(&self, _state: &Self::State, _scheme: &ColorScheme) -> Result<Svg, Error> {
        Err(Error::NotYetDrawable(self.short_name().into()))
    }
    /// `getFaceNames()`: the default scheme's faces, sorted.
    fn face_names(&self) -> Result<Vec<String>, Error> {
        let mut names: Vec<String> = self
            .default_color_scheme()?
            .keys()
            .map(str::to_owned)
            .collect();
        names.sort();
        Ok(names)
    }
    /// `parseColorScheme(scheme)`: comma-separated hex colours, or one
    /// character per face when the string has no comma after index 0, in
    /// [`Puzzle::face_names`] order. Empty = defaults. Java's `null` results
    /// become [`Error::InvalidColorScheme`].
    fn parse_color_scheme(&self, scheme: &str) -> Result<ColorScheme, Error> {
        let mut color_scheme = self.default_color_scheme()?;
        if scheme.is_empty() {
            return Ok(color_scheme);
        }
        let faces = self.face_names()?;
        let (colors, count): (Vec<String>, usize) = if scheme.find(',').is_some_and(|i| i > 0) {
            let parts: Vec<String> = java_split_comma(scheme)
                .into_iter()
                .map(str::to_owned)
                .collect();
            let n = parts.len();
            (parts, n)
        } else {
            // toCharArray: one entry per UTF-16 unit. A non-BMP char is never
            // a valid colour, so splitting by char gives the same outcome.
            (
                scheme.chars().map(String::from).collect(),
                scheme.encode_utf16().count(),
            )
        };
        if count != faces.len() {
            return Err(Error::InvalidColorScheme(format!(
                "expected {} colors, got {count}",
                faces.len()
            )));
        }
        for (face, c) in faces.iter().zip(&colors) {
            let color = Color::from_hex(c).map_err(|e| Error::InvalidColorScheme(e.to_string()))?;
            color_scheme.put(face.clone(), color);
        }
        Ok(color_scheme)
    }
    /// `getPreferredSize(maxWidth, maxHeight)`; 0 = unconstrained.
    fn preferred_size_within(&self, max_width: i32, max_height: i32) -> Result<Dimension, Error> {
        let preferred = self.preferred_size()?;
        if max_width == 0 && max_height == 0 {
            return Ok(preferred);
        }
        let (mut max_width, mut max_height) = (max_width, max_height);
        if max_width == 0 {
            max_width = i32::MAX;
        } else if max_height == 0 {
            max_height = i32::MAX;
        }
        let ratio = 1.0 * preferred.width as f64 / preferred.height as f64;
        // (int) Math.min(int, double): Java's cast saturates like Rust's `as`.
        let width = (max_width as f64).min((max_height as f64 * ratio).ceil()) as i32;
        let height = (max_height as f64).min((max_width as f64 / ratio).ceil()) as i32;
        Ok(Dimension::new(width, height))
    }
    /// `drawScramble(scramble, colorScheme)`: `scheme` entries override the
    /// defaults (`None` = Java `null` = defaults only). The drawing's children
    /// are moved into a group translated by (0.5, 0.5), as upstream does.
    fn draw_scramble(&self, scramble: &str, scheme: Option<&ColorScheme>) -> Result<Svg, Error> {
        let mut color_scheme = self.default_color_scheme()?;
        if let Some(overrides) = scheme {
            color_scheme.put_all(overrides);
        }
        let state = self.solved_state().apply_algorithm(scramble)?;
        let mut svg = self.draw_state(&state, &color_scheme)?;
        let mut g = Element::group();
        g.children_mut().append(svg.children_mut());
        g.translate(0.5, 0.5);
        svg.append_child(g);
        Ok(svg)
    }
    fn generate_wca_scramble(
        &self,
        r: &mut dyn JavaRandom,
        opts: &ScrambleOptions,
    ) -> Result<String, Error> {
        loop {
            let result = self.generate_random_moves(r, opts)?;
            if self
                .solve_in(&result.state, self.wca_min_scramble_distance() - 1)?
                .is_none()
            {
                return Ok(result.generator);
            }
        }
    }
}

/// Object-safe public generation API, blanket implemented for typed puzzles.
pub trait DynPuzzle {
    fn short_name(&self) -> &str;
    fn long_name(&self) -> &str;
    fn generate_wca_scramble(
        &self,
        r: &mut dyn JavaRandom,
        opts: &ScrambleOptions,
    ) -> Result<String, Error>;
    fn generate_seeded_scramble(&self, seed: &str) -> Result<String, Error> {
        self.generate_seeded_scramble_with(seed, &ScrambleOptions::default())
    }
    fn generate_seeded_scramble_with(
        &self,
        seed: &str,
        opts: &ScrambleOptions,
    ) -> Result<String, Error> {
        self.generate_wca_scramble(&mut Sha1Prng::seeded(seed.as_bytes()), opts)
    }
    fn generate_seeded_scrambles(&self, seed: &str, count: usize) -> Result<Vec<String>, Error> {
        self.generate_seeded_scrambles_with(seed, count, &ScrambleOptions::default())
    }
    fn generate_seeded_scrambles_with(
        &self,
        seed: &str,
        count: usize,
        opts: &ScrambleOptions,
    ) -> Result<Vec<String>, Error> {
        let mut r = Sha1Prng::seeded(seed.as_bytes());
        (0..count)
            .map(|_| self.generate_wca_scramble(&mut r, opts))
            .collect()
    }
    /// Fresh entropy per call from [`crate::host`] (std on native; on wasm32
    /// the installed hook, else `EntropyUnavailable`).
    fn generate_scramble(&self) -> Result<String, Error> {
        self.generate_wca_scramble(
            &mut Sha1Prng::try_from_entropy()?,
            &ScrambleOptions::default(),
        )
    }
    /// See [`Puzzle::default_color_scheme`].
    fn default_color_scheme(&self) -> Result<ColorScheme, Error>;
    /// See [`Puzzle::face_names`].
    fn face_names(&self) -> Result<Vec<String>, Error>;
    /// See [`Puzzle::parse_color_scheme`].
    fn parse_color_scheme(&self, scheme: &str) -> Result<ColorScheme, Error>;
    /// See [`Puzzle::preferred_size`].
    fn preferred_size(&self) -> Result<Dimension, Error>;
    /// See [`Puzzle::preferred_size_within`].
    fn preferred_size_within(&self, max_width: i32, max_height: i32) -> Result<Dimension, Error>;
    /// See [`Puzzle::draw_scramble`].
    fn draw_scramble(&self, scramble: &str, scheme: Option<&ColorScheme>) -> Result<Svg, Error>;
    /// `drawScramble(scramble, null).toString()`: the SVG text with the
    /// default colour scheme, byte-identical to TNoodle.
    fn draw_scramble_svg(&self, scramble: &str) -> Result<String, Error> {
        Ok(self.draw_scramble(scramble, None)?.to_string())
    }
}
impl<P: Puzzle> DynPuzzle for P {
    fn short_name(&self) -> &str {
        Puzzle::short_name(self)
    }
    fn long_name(&self) -> &str {
        Puzzle::long_name(self)
    }
    fn generate_wca_scramble(
        &self,
        r: &mut dyn JavaRandom,
        opts: &ScrambleOptions,
    ) -> Result<String, Error> {
        Puzzle::generate_wca_scramble(self, r, opts)
    }
    fn default_color_scheme(&self) -> Result<ColorScheme, Error> {
        Puzzle::default_color_scheme(self)
    }
    fn face_names(&self) -> Result<Vec<String>, Error> {
        Puzzle::face_names(self)
    }
    fn parse_color_scheme(&self, scheme: &str) -> Result<ColorScheme, Error> {
        Puzzle::parse_color_scheme(self, scheme)
    }
    fn preferred_size(&self) -> Result<Dimension, Error> {
        Puzzle::preferred_size(self)
    }
    fn preferred_size_within(&self, max_width: i32, max_height: i32) -> Result<Dimension, Error> {
        Puzzle::preferred_size_within(self, max_width, max_height)
    }
    fn draw_scramble(&self, scramble: &str, scheme: Option<&ColorScheme>) -> Result<Svg, Error> {
        Puzzle::draw_scramble(self, scramble, scheme)
    }
}
