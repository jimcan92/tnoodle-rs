//! Phase 14a: every NxN cube key draws its fixture SVGs byte for byte
//! (`Puzzle.drawScramble(scramble, null).toString()`), in both fixture sets.
mod common;
use common::{load, FixtureSet};
use tnoodle::{
    registry,
    scrambles::Error,
    svglite::{Color, Dimension},
};

const CUBE_KEYS: [&str; 11] = [
    "222", "333", "444", "444fast", "555", "666", "777", "333ni", "444ni", "555ni", "333fm",
];

#[test]
fn cube_svgs_match_fixtures() {
    for key in CUBE_KEYS {
        let puzzle = registry::get(key).unwrap();
        for set in [FixtureSet::Deterministic, FixtureSet::Upstream] {
            let fixture = load(key, set);
            assert!(!fixture.svg.is_empty(), "{key}: no svg fixtures");
            for (i, e) in fixture.svg.iter().enumerate() {
                let got = puzzle.draw_scramble_svg(&e.scramble).unwrap();
                assert_eq!(got, e.svg, "{key} svg #{i} ({:?})", e.scramble);
            }
        }
    }
}

#[test]
fn cube_drawing_api() {
    let p = registry::get("333").unwrap();
    assert_eq!(p.face_names().unwrap(), ["B", "D", "F", "L", "R", "U"]);
    assert_eq!(p.preferred_size().unwrap(), Dimension::new(130, 98));
    assert_eq!(
        registry::get("222").unwrap().preferred_size().unwrap(),
        Dimension::new(90, 68)
    );
    // getPreferredSize(maxWidth, maxHeight)
    assert_eq!(
        p.preferred_size_within(0, 0).unwrap(),
        Dimension::new(130, 98)
    );
    assert_eq!(
        p.preferred_size_within(65, 0).unwrap(),
        Dimension::new(65, 49)
    );
    assert_eq!(
        p.preferred_size_within(0, 49).unwrap(),
        Dimension::new(65, 49)
    );
    assert_eq!(
        p.preferred_size_within(1000, 49).unwrap(),
        Dimension::new(65, 49)
    );

    // parseColorScheme: faces in sorted order B, D, F, L, R, U.
    let s = p.parse_color_scheme("").unwrap();
    assert_eq!(s, p.default_color_scheme().unwrap());
    let s = p.parse_color_scheme("000,111,222,333,444,555").unwrap();
    // Parsed colours have alpha 0, like Java's new Color(int).
    assert_eq!(s.get("B"), Some(&Color::rgba(0, 0, 0, 0)));
    assert_eq!(s.get("U"), Some(&Color::rgba(0x55, 0x55, 0x55, 0)));
    let s = p.parse_color_scheme("0123456").err();
    assert!(matches!(s, Some(Error::InvalidColorScheme(_))));
    // One char per face: a 1-char colour is never valid hex upstream either.
    assert!(matches!(
        p.parse_color_scheme("012345"),
        Err(Error::InvalidColorScheme(_))
    ));
    let s = p.parse_color_scheme("#123,111,222,333,444,555").unwrap();
    assert_eq!(s.get("B"), Some(&Color::rgba(0x11, 0x22, 0x33, 0)));
    assert_eq!(s.get("D"), Some(&Color::rgba(0x11, 0x11, 0x11, 0)));
    assert!(matches!(
        p.parse_color_scheme("000,111,222,333,444,xyz"),
        Err(Error::InvalidColorScheme(_))
    ));
    // Java's split drops trailing empty strings.
    assert!(p.parse_color_scheme("000,111,222,333,444,555,,").is_ok());

    // A partial override is merged into the defaults.
    let mut over = tnoodle::scrambles::ColorScheme::new();
    over.put("U", Color::PURPLE);
    let svg = p.draw_scramble("", Some(&over)).unwrap().to_string();
    assert!(svg.contains("#7c029e"));
    assert!(!svg.contains("#ffffff"));
    assert!(svg.contains("#ff0000"));

    // Invalid scrambles are rejected.
    assert!(matches!(
        p.draw_scramble_svg("R Q"),
        Err(Error::InvalidScramble { .. })
    ));
}

#[test]
fn other_puzzles_not_yet_drawable() {
    for key in ["pyram", "sq1", "minx", "clock", "skewb", "fto"] {
        let p = registry::get(key).unwrap();
        assert!(
            matches!(p.draw_scramble_svg(""), Err(Error::NotYetDrawable(_))),
            "{key}"
        );
    }
}
