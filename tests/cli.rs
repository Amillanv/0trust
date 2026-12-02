//! Tests of the command line. They run the real program.

use std::process::Command;

fn status(args: &[&str]) -> i32 {
    let output = Command::new(env!("CARGO_BIN_EXE_zerotrust"))
        .args(args)
        .output()
        .unwrap();
    output.status.code().unwrap()
}

#[test]
fn version_passes() {
    assert_eq!(status(&["--version"]), 0);
}

/// A command that did not do a check must not give status 0 (SPEC.md, principle 2).
#[test]
fn no_check_is_never_a_pass() {
    let cases: [&[&str]; 5] = [&[], &["init"], &["seal"], &["verify"], &["unknown"]];
    for args in cases {
        assert_eq!(status(args), 2, "arguments: {args:?}");
    }
}
