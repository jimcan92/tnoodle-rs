#[cfg(unix)]
#[test]
fn non_utf8_argument_is_a_usage_error() {
    use std::{ffi::OsString, os::unix::ffi::OsStringExt, process::Command};
    let output = Command::new(env!("CARGO_BIN_EXE_tnoodle-cli"))
        .arg(OsString::from_vec(vec![0xff]))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("arguments must be valid UTF-8"));
    assert!(stderr.contains("usage:"));
    assert!(!stderr.contains("panicked"));
}
