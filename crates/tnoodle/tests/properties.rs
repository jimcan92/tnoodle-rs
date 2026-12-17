//! Property tests over every registry puzzle and a few hundred seeds
//! (seeded SHA1PRNG streams, as `generateSeededScrambles`; no proptest: the
//! inputs are the puzzles' own seeded generators, so shrinking would not
//! apply and a fixed seed list keeps failures reproducible).
//!
//! For each scramble: it parses and applies; applying its inverse returns to
//! solved; its length/shape follows the upstream generator's rules; seeded
//! generation is deterministic; `draw_scramble` returns well-formed SVG.
//! Puzzles that use wall-clock time or an unseeded solver RNG (A8) run in
//! deterministic mode so the property run is reproducible.
mod support;
use std::collections::HashMap;
use support::{for_each_puzzle, needs_deterministic, Visit};
use tnoodle::scrambles::{split_algorithm, DynPuzzle, Puzzle, PuzzleState, ScrambleOptions};

/// Scrambles per puzzle (fewer for the slow random-state solvers).
fn sample_size(key: &str) -> usize {
    match key {
        "444" | "444ni" => 25,
        "fto" => 60,
        "555" | "666" | "777" | "555ni" | "444fast" => 100,
        _ => 300,
    }
}

/// Inverse of every move name, found from a scrambled reference state: the
/// successor `m'` of `reference.apply(m)` that returns exactly to
/// `reference`. Moves of every registry puzzle except Square-1 are
/// state-independent permutations, so this inverse holds in any state. (A
/// solved reference would not do: on Clock, `y2` of the solved state equals
/// the solved state, so a no-op turn would pass as its inverse.)
fn inverse_map<S: PuzzleState>(reference: &S) -> HashMap<String, String> {
    reference
        .successors_by_name()
        .into_iter()
        .map(|(m, s)| {
            let inverse = s
                .successors_by_name()
                .into_iter()
                .find(|(_, back)| back == reference)
                .map(|(name, _)| name)
                .unwrap_or_else(|| panic!("no inverse for {m}"));
            (m, inverse)
        })
        .collect()
}

/// Square-1 twists are only legal in some states, so invert by notation:
/// (a,b) -> (-a,-b) (6 stays 6), / -> /.
fn sq1_inverse(m: &str) -> String {
    if m == "/" {
        return m.into();
    }
    let inner = m.trim_start_matches('(').trim_end_matches(')');
    let (a, b) = inner.split_once(',').unwrap();
    let neg = |v: &str| {
        let v: i32 = v.parse().unwrap();
        if v == 6 {
            6
        } else {
            -v
        }
    };
    format!("({},{})", neg(a), neg(b))
}

fn is_face_turn(m: &str, faces: &str) -> bool {
    let mut chars = m.chars();
    chars.next().is_some_and(|c| faces.contains(c)) && matches!(chars.as_str(), "" | "'" | "2")
}

/// Upstream's length/shape rule for one scramble (see each generator).
fn assert_shape<P: Puzzle>(key: &str, puzzle: &P, scramble: &str) {
    let moves = split_algorithm(scramble);
    let n = moves.len();
    let ctx = format!("{key}: {scramble}");
    match key {
        // TwoByTwoSolver.generateExactly(state, 11).
        "222" => {
            assert_eq!(n, 11, "{ctx}");
            assert!(moves.iter().all(|m| is_face_turn(m, "URF")), "{ctx}");
        }
        // min2phase with THREE_BY_THREE_MAX_SCRAMBLE_LENGTH = 21.
        "333" => {
            assert!(n <= 21, "{ctx}");
            assert!(moves.iter().all(|m| is_face_turn(m, "URFDLB")), "{ctx}");
        }
        // 333 scramble, then up to 2 wide reorientation turns (Rw/Fw family
        // then Uw family); trailing turns that would cancel are discarded.
        "333ni" => {
            let tail = moves.iter().rev().take_while(|m| m.contains('w')).count();
            assert!(tail <= 2, "{ctx}");
            assert!(n - tail <= 21, "{ctx}");
            assert!(
                moves[..n - tail].iter().all(|m| is_face_turn(m, "URFDLB")),
                "{ctx}"
            );
            let tail: Vec<char> = moves[n - tail..]
                .iter()
                .map(|m| m.as_bytes()[0] as char)
                .collect();
            assert!(
                matches!(tail[..], [] | ['R' | 'F'] | ['U'] | ['R' | 'F', 'U']),
                "{ctx}"
            );
        }
        // "R' U' F" + min2phase (<= 21, axis-restricted) + "R' U' F".
        "333fm" => {
            assert!(
                scramble.starts_with("R' U' F ") && scramble.ends_with(" R' U' F"),
                "{ctx}"
            );
            assert!((7..=27).contains(&n), "{ctx}");
            assert!(moves.iter().all(|m| is_face_turn(m, "URFDLB")), "{ctx}");
        }
        // threephase random state: outer and 2-layer wide turns only.
        // Upstream has no hard length cap (phase limits grow until a
        // solution is found); fixtures span 42..47, checked loosely here.
        "444" => {
            assert!((30..=60).contains(&n), "{ctx}");
            assert!(
                moves
                    .iter()
                    .all(|m| is_face_turn(&m.replace('w', ""), "URFDLB")),
                "{ctx}"
            );
        }
        // 444 scramble + up to 2 whole-cube rotations (plain append).
        "444ni" => {
            let tail = moves
                .iter()
                .rev()
                .take_while(|m| m.starts_with(['x', 'y', 'z']))
                .count();
            assert!(tail <= 2, "{ctx}");
            assert!((30..=60).contains(&(n - tail)), "{ctx}");
        }
        // Random-turn scramblers: exactly randomMoveCount turns.
        "444fast" | "555" | "666" | "777" => {
            assert_eq!(n as i32, puzzle.random_move_count(), "{ctx}");
        }
        // 60 random turns (some trailing ones may be discarded) + up to 2
        // half-cube reorientation turns (3Rw/3Fw then 3Uw).
        "555ni" => {
            let tail = moves
                .iter()
                .rev()
                .take_while(|m| m.starts_with('3'))
                .count();
            assert!(tail <= 2, "{ctx}");
            assert!((55..=60).contains(&(n - tail)), "{ctx}");
        }
        // 11 turns (PYRAMINX_MIN_SCRAMBLE_LENGTH) + one turn per unsolved tip.
        "pyram" => {
            let tips = moves
                .iter()
                .filter(|m| m.starts_with(|c: char| c.is_ascii_lowercase()))
                .count();
            assert_eq!(n - tips, 11, "{ctx}");
            assert!(moves[n - tips..]
                .iter()
                .all(|m| m.starts_with(|c: char| c.is_ascii_lowercase())));
        }
        // SkewbSolver.generateExactly(state, 11).
        "skewb" => assert_eq!(n, 11, "{ctx}"),
        // sq12phase: twists and slashes alternate; phase 1 + phase 2 is at
        // most 31 (maxlen2 = min(31 - length1, 17)) slashes.
        "sq1" => {
            let slashes = moves.iter().filter(|m| **m == "/").count();
            assert!((1..=31).contains(&slashes), "{ctx}");
            for pair in moves.windows(2) {
                assert!((pair[0] == "/") != (pair[1] == "/"), "{ctx}");
            }
            for m in moves.iter().filter(|m| **m != "/") {
                let inner = m.trim_start_matches('(').trim_end_matches(')');
                let (a, b) = inner.split_once(',').expect(&ctx);
                let (a, b): (i32, i32) = (a.parse().unwrap(), b.parse().unwrap());
                assert!((-5..=6).contains(&a) && (-5..=6).contains(&b), "{ctx}");
                assert!((a, b) != (0, 0), "{ctx}");
            }
        }
        // Pochmann: 7 lines of 5 x (R±± D±±) + U/U' (U' after D--).
        "minx" => {
            let lines: Vec<&str> = scramble.split('\n').collect();
            assert_eq!(lines.len(), 7, "{ctx}");
            for line in lines {
                let t: Vec<&str> = line.split(' ').collect();
                assert_eq!(t.len(), 11, "{ctx}");
                for (i, m) in t[..10].iter().enumerate() {
                    let face = if i % 2 == 0 { "R" } else { "D" };
                    assert!(
                        *m == format!("{face}++") || *m == format!("{face}--"),
                        "{ctx}"
                    );
                }
                assert_eq!(t[10] == "U'", t[9] == "D--", "{ctx}");
            }
        }
        // 9 front turns, y2, 5 back turns; each turn "<0..6><+|->".
        "clock" => {
            let names = [
                "UR", "DR", "DL", "UL", "U", "R", "D", "L", "ALL", "y2", "U", "R", "D", "L", "ALL",
            ];
            assert_eq!(n, names.len(), "{ctx}");
            for (m, name) in moves.iter().zip(names) {
                if name == "y2" {
                    assert_eq!(*m, "y2", "{ctx}");
                    continue;
                }
                let amount = m.strip_prefix(name).expect(&ctx);
                let (digit, sign) = amount.split_at(1);
                assert!(matches!(sign, "+" | "-"), "{ctx}");
                let v: i32 = digit.parse().expect(&ctx);
                assert!((0..=6).contains(&v), "{ctx}");
            }
        }
        // fto3phase: face turns of the 8 faces. No hard cap upstream;
        // fixtures span 24..31, checked loosely here.
        "fto" => {
            assert!((15..=45).contains(&n), "{ctx}");
            for m in &moves {
                let face = m.trim_end_matches('\'');
                assert!(
                    ["R", "L", "B", "D", "U", "F", "BR", "BL"].contains(&face),
                    "{ctx}"
                );
            }
        }
        _ => panic!("no shape rule for {key}"),
    }
}

/// A tiny well-formedness check: balanced tags, quoted attributes, no stray
/// `<`/`>`/`&` in text, a single `<svg>` root spanning the whole document.
fn assert_well_formed_svg(svg: &str, ctx: &str) {
    assert!(svg.starts_with("<svg"), "{ctx}: {svg:.40}");
    let bytes = svg.as_bytes();
    let mut stack: Vec<&str> = vec![];
    let mut i = 0;
    let mut roots = 0;
    let check_text = |text: &str| {
        assert!(!text.contains('>'), "{ctx}: stray > in {text:?}");
        let mut rest = text;
        while let Some(amp) = rest.find('&') {
            let entity = &rest[amp..];
            let end = entity.find(';').expect("unterminated entity");
            let name = &entity[1..end];
            assert!(
                matches!(name, "amp" | "lt" | "gt" | "quot" | "apos") || name.starts_with('#'),
                "{ctx}: bad entity &{name};"
            );
            rest = &entity[end + 1..];
        }
    };
    while i < bytes.len() {
        if bytes[i] != b'<' {
            let end = svg[i..].find('<').map_or(svg.len(), |p| i + p);
            let text = &svg[i..end];
            if stack.is_empty() {
                assert!(text.trim().is_empty(), "{ctx}: text outside the root");
            }
            check_text(text);
            i = end;
            continue;
        }
        // Find the closing '>' outside quotes.
        let mut j = i + 1;
        let mut quote = None;
        while j < bytes.len() {
            match (quote, bytes[j]) {
                (None, b'"' | b'\'') => quote = Some(bytes[j]),
                (Some(q), c) if c == q => quote = None,
                (None, b'>') => break,
                (None, b'<') => panic!("{ctx}: '<' inside a tag"),
                _ => {}
            }
            j += 1;
        }
        assert!(j < bytes.len(), "{ctx}: unterminated tag");
        let tag = &svg[i + 1..j];
        if let Some(name) = tag.strip_prefix('/') {
            assert_eq!(
                stack.pop(),
                Some(name.trim()),
                "{ctx}: mismatched </{name}>"
            );
        } else {
            let self_closing = tag.ends_with('/');
            let body = tag.trim_end_matches('/');
            let name_end = body.find(char::is_whitespace).unwrap_or(body.len());
            let name = &body[..name_end];
            assert!(
                !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == ':'),
                "{ctx}: bad tag name {name:?}"
            );
            // Attributes: name="value" pairs.
            let mut attrs = body[name_end..].trim();
            while !attrs.is_empty() {
                let eq = attrs
                    .find('=')
                    .unwrap_or_else(|| panic!("{ctx}: bad attrs {attrs:?}"));
                let attr = attrs[..eq].trim();
                assert!(
                    attr.chars()
                        .all(|c| c.is_ascii_alphanumeric() || "-:_".contains(c)),
                    "{ctx}: bad attribute {attr:?}"
                );
                let value = attrs[eq + 1..].trim_start();
                let q = value.chars().next().expect("attribute value");
                assert!(q == '"' || q == '\'', "{ctx}: unquoted attribute {attr}");
                let close = value[1..].find(q).expect("closing quote") + 1;
                check_text(&value[1..close]);
                attrs = value[close + 1..].trim_start();
            }
            if stack.is_empty() {
                roots += 1;
                assert_eq!(name, "svg", "{ctx}: root is {name}");
            }
            if !self_closing {
                stack.push(name);
            }
        }
        i = j + 1;
    }
    assert!(stack.is_empty(), "{ctx}: unclosed {stack:?}");
    assert_eq!(roots, 1, "{ctx}");
}

/// Runs the properties for one registry key (one test per key, so they run
/// in parallel and fail separately).
struct Properties(&'static str);
impl Visit for Properties {
    fn visit<P: Puzzle + Send + Sync + 'static>(&mut self, key: &'static str, make: fn() -> P) {
        if key != self.0 {
            return;
        }
        let start = std::time::Instant::now();
        let opts = ScrambleOptions {
            deterministic: needs_deterministic(key),
        };
        let puzzle = make();
        let solved = puzzle.solved_state();
        let count = sample_size(key);
        let seeds: Vec<String> = (0..count).map(|i| format!("prop-{key}-{i}")).collect();

        // One instance, seeds in order (A12: 444 depends on earlier calls).
        let scrambles: Vec<String> = seeds
            .iter()
            .map(|seed| DynPuzzle::generate_seeded_scramble_with(&puzzle, seed, &opts).unwrap())
            .collect();

        let reference = solved.apply_algorithm(&scrambles[0]).unwrap();
        let inverses = (key != "sq1").then(|| inverse_map(&reference));
        for (i, scramble) in scrambles.iter().enumerate() {
            // Parses and applies.
            let state = solved
                .apply_algorithm(scramble)
                .unwrap_or_else(|e| panic!("{key}: {scramble}: {e}"));
            assert!(
                !state.is_solved(),
                "{key}: {scramble} leaves the puzzle solved"
            );

            // Inverse returns to solved.
            let inverse: Vec<String> = split_algorithm(scramble)
                .into_iter()
                .rev()
                .map(|m| match &inverses {
                    Some(map) => map
                        .get(m)
                        .unwrap_or_else(|| panic!("{key}: unknown move {m}"))
                        .clone(),
                    None => sq1_inverse(m),
                })
                .collect();
            let back = state.apply_algorithm(&inverse.join(" ")).unwrap();
            assert!(
                back.is_solved(),
                "{key}: {scramble} then {}",
                inverse.join(" ")
            );

            assert_shape(key, &puzzle, scramble);

            // Drawing: well-formed SVG (first 20 scrambles; drawing all is slow
            // for nothing).
            if i < 20 {
                let svg = Puzzle::draw_scramble(&puzzle, scramble, None)
                    .unwrap()
                    .to_string();
                assert_well_formed_svg(&svg, &format!("{key} #{i}"));
            }
        }
        let solved_svg = Puzzle::draw_scramble(&puzzle, "", None)
            .unwrap()
            .to_string();
        assert_well_formed_svg(&solved_svg, &format!("{key} solved"));

        // Seeded generation is deterministic: a fresh instance replays the
        // same sequence (first 10) and the batch API agrees with itself.
        let again = make();
        for (seed, expected) in seeds.iter().zip(&scrambles).take(10) {
            assert_eq!(
                &DynPuzzle::generate_seeded_scramble_with(&again, seed, &opts).unwrap(),
                expected
            );
        }
        let batch_a =
            DynPuzzle::generate_seeded_scrambles_with(&make(), "prop-batch", 3, &opts).unwrap();
        let batch_b =
            DynPuzzle::generate_seeded_scrambles_with(&make(), "prop-batch", 3, &opts).unwrap();
        assert_eq!(batch_a, batch_b, "{key}");
        println!("{key}: {count} scrambles OK in {:?}", start.elapsed());
    }
}

macro_rules! property_tests {
    ($($name:ident => $key:literal,)*) => {
        $(
            #[test]
            fn $name() {
                for_each_puzzle(&mut Properties($key));
            }
        )*
        /// Every registry key has a property test above.
        #[test]
        fn property_tests_cover_registry() {
            support::assert_covers_registry();
            let keys = [$($key),*];
            for p in tnoodle::registry::PuzzleRegistry::ALL {
                assert!(keys.contains(&p.key()), "{} has no property test", p.key());
            }
        }
    };
}
property_tests! {
    properties_222 => "222",
    properties_333 => "333",
    properties_444 => "444",
    properties_444fast => "444fast",
    properties_555 => "555",
    properties_666 => "666",
    properties_777 => "777",
    properties_333ni => "333ni",
    properties_444ni => "444ni",
    properties_555ni => "555ni",
    properties_333fm => "333fm",
    properties_pyram => "pyram",
    properties_sq1 => "sq1",
    properties_minx => "minx",
    properties_clock => "clock",
    properties_skewb => "skewb",
    properties_fto => "fto",
}

/// The XML checker itself rejects malformed documents.
#[test]
fn svg_checker_rejects_malformed() {
    assert_well_formed_svg(
        "<svg a=\"1\"><g><path d='M 0 0'/></g><text>x &amp; y</text></svg>",
        "ok",
    );
    for bad in [
        "<svg><g></svg>",
        "<svg a=1></svg>",
        "<svg></svg><svg></svg>",
        "<svg>a & b</svg>",
        "<g></g>",
        "<svg><g></g>",
    ] {
        let result = std::panic::catch_unwind(|| assert_well_formed_svg(bad, "bad"));
        assert!(result.is_err(), "accepted {bad}");
    }
}
