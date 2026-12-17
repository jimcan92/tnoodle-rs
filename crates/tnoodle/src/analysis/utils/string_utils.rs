//! Port of `scrambleanalysis/utils/StringUtils.java`.

/// `StringUtils.stringCompareIgnoringOrder`: true if both strings have the
/// same characters, in any order ("UFR" == "FRU"). Java compares UTF-16
/// units; for the ASCII facelet strings used here that is the same as
/// comparing chars.
pub fn string_compare_ignoring_order(st1: &str, st2: &str) -> bool {
    let mut chars1: Vec<u16> = st1.encode_utf16().collect();
    let mut chars2: Vec<u16> = st2.encode_utf16().collect();
    if chars1.len() != chars2.len() {
        return false;
    }
    chars1.sort_unstable();
    chars2.sort_unstable();
    chars1 == chars2
}
