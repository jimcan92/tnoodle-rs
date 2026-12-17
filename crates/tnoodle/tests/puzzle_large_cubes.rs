mod common;
use tnoodle::registry;
#[test]
fn fixtures_555_both_sets() {
    common::assert_puzzle("555", registry::get("555").unwrap().as_ref(), |a, b| {
        assert_eq!(a, b)
    });
}
#[test]
fn fixtures_666_both_sets() {
    common::assert_puzzle("666", registry::get("666").unwrap().as_ref(), |a, b| {
        assert_eq!(a, b)
    });
}
#[test]
fn fixtures_777_both_sets() {
    common::assert_puzzle("777", registry::get("777").unwrap().as_ref(), |a, b| {
        assert_eq!(a, b)
    });
}
#[test]
fn fixtures_555ni_both_sets() {
    common::assert_puzzle("555ni", registry::get("555ni").unwrap().as_ref(), |a, b| {
        assert_eq!(a, b)
    });
}
