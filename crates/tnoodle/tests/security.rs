use tnoodle::{
    min2phase::tools,
    multi_bld,
    scrambles::{Error, ScrambleOptions},
    svglite::Element,
};

#[test]
fn malformed_min2phase_moves_are_rejected() {
    for input in ["B''", "B'2'", "'", "2", "X", "UU", "B2'"] {
        assert_eq!(tools::from_scramble(input), None, "{input}");
    }
    assert!(tools::from_scramble("U R2 B'").is_some());
}

#[test]
fn multi_blind_attempts_are_bounded() {
    for attempts in [101, 2_000_000, usize::MAX] {
        assert!(multi_bld::generate_seeded_multi_bld(
            "seed",
            attempts,
            180,
            &ScrambleOptions::default()
        )
        .is_err());
    }
}

#[test]
fn error_text_is_bounded_at_character_boundaries() {
    assert_eq!(
        Error::InvalidMove("X".into()).to_string(),
        "Unrecognized turn X"
    );
    let text = Error::InvalidMove("🎲".repeat(101)).to_string();
    assert_eq!(text, format!("Unrecognized turn {}…", "🎲".repeat(100)));
}

#[test]
fn svg_escapes_attributes_styles_and_text() {
    let mut element = Element::new("text");
    element.set_attribute("title", "&<>\"'");
    element.set_style("font-family", "&<>\"'");
    element.set_content(Some("&<>\"'".into()));
    let svg = element.to_string();
    assert_eq!(svg.matches("&amp;&lt;&gt;&quot;&apos;").count(), 3);
}

#[test]
fn frozen_host_clock_generation_and_zero_entropy() {
    use tnoodle::{host, rng::Sha1Prng};
    // This integration-test executable alone owns the process-wide hooks.
    host::set_entropy_source(Some(|_| true));
    assert!(matches!(
        Sha1Prng::try_from_entropy(),
        Err(Error::EntropyUnavailable)
    ));
    host::set_entropy_source(None);
    host::set_millis_clock(Some(|| 0.0));
    let start = std::time::Instant::now();
    let result = tnoodle::registry::get("333").unwrap().generate_scramble();
    host::set_millis_clock(None);
    assert!(result.is_ok(), "{result:?}");
    let elapsed = start.elapsed();
    eprintln!("native frozen-clock generation: {elapsed:.3?}");
    assert!(elapsed.as_secs() < 10);
}
