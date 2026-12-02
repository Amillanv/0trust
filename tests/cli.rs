//! Tests of the command line. They run the real program.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn status(args: &[&str]) -> i32 {
    let output = Command::new(env!("CARGO_BIN_EXE_zerotrust"))
        .args(args)
        .output()
        .unwrap();
    output.status.code().unwrap()
}

/// Makes an empty folder for one test. Each test gives a different name.
fn folder(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

/// Runs the real program in `dir`. Gives the exit status and the standard output.
fn run(dir: &Path, args: &[&str]) -> (i32, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_zerotrust"))
        .args(args)
        .current_dir(dir)
        .env_remove("ZEROTRUST_ANCHOR")
        .output()
        .unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    (output.status.code().unwrap(), text)
}

/// Runs `seal` in a new project that has only a policy with this text.
fn seal_policy(name: &str, text: &str) -> (i32, String) {
    let project = folder(name);
    fs::write(project.join("zerotrust.yaml"), text).unwrap();
    run(&project, &["seal"])
}

#[test]
fn version_passes() {
    assert_eq!(status(&["--version"]), 0);
}

/// A command that did not do a check must not give status 0 (SPEC.md, principle 2).
/// `init` is not in this list: it is built, and it has tests of its own below.
#[test]
fn no_check_is_never_a_pass() {
    let cases: [&[&str]; 4] = [&[], &["seal"], &["verify"], &["unknown"]];
    for args in cases {
        assert_eq!(status(args), 2, "arguments: {args:?}");
    }
}

#[test]
fn init_writes_a_policy_that_protects_nothing() {
    let project = folder("init_writes");
    let (status, _) = run(&project, &["init"]);
    assert_eq!(status, 0);
    let text = fs::read_to_string(project.join("zerotrust.yaml")).unwrap();
    assert!(text.contains("\nversion: 1\nprotected:\n"), "{text}");
    // The new policy names no path. Thus `seal` must stop and must say why.
    let (status, output) = run(&project, &["seal"]);
    assert_eq!(status, 2);
    assert!(output.contains("protects nothing"), "{output}");
}

#[test]
fn init_does_not_replace_a_policy() {
    let project = folder("init_keeps");
    let policy = project.join("zerotrust.yaml");
    fs::write(&policy, "the policy of the owner").unwrap();
    let (status, output) = run(&project, &["init"]);
    assert_eq!(status, 2);
    assert!(output.starts_with("ERROR "), "{output}");
    assert_eq!(
        fs::read_to_string(&policy).unwrap(),
        "the policy of the owner"
    );
}

#[test]
fn seal_reads_a_good_policy() {
    let text = "# A comment.\nversion: 1\nprotected:\n  data/iris.data: immutable\n\n  evaluation/: immutable\n";
    let (status, output) = seal_policy("policy_good", text);
    assert_eq!(status, 2);
    assert!(output.contains("2 protected paths"), "{output}");
}

#[test]
fn an_unknown_key_in_the_policy_gives_error() {
    let text = "version: 1\ncolor: blue\nprotected:\n  data/: immutable\n";
    let (status, output) = seal_policy("policy_unknown_key", text);
    assert_eq!(status, 2);
    assert!(
        output.starts_with("ERROR ") && output.contains("unknown key"),
        "{output}"
    );
}

#[test]
fn a_duplicate_key_in_the_policy_gives_error() {
    let text = "version: 1\nprotected:\n  data/: immutable\nprotected:\n  more/: immutable\n";
    let (status, output) = seal_policy("policy_duplicate_key", text);
    assert_eq!(status, 2);
    assert!(
        output.starts_with("ERROR ") && output.contains("two times"),
        "{output}"
    );
}

/// Each of these policies is YAML, or looks like YAML, but it is not in the subset.
/// `seal` must stop with ERROR, and the line must name the cause.
#[test]
fn a_policy_that_is_not_in_the_subset_gives_error() {
    let cases = [
        (
            "path_two_times",
            "  data/: immutable\n  data/: immutable\n",
            "two times",
        ),
        (
            "path_inside_a_folder",
            "  data/: immutable\n  data/iris.data: immutable\n",
            "inside",
        ),
        (
            "alias",
            "  data/: &rule immutable\n  more/: *rule\n",
            "unknown rule",
        ),
        // A path can have only the permitted characters. Thus no sign of YAML can be in it.
        ("alias_as_a_path", "  *data: immutable\n", "can have only"),
        ("quotes", "  \"data/\": immutable\n", "can have only"),
        (
            "comment_in_a_path",
            "  data/a #b: immutable\n",
            "can have only",
        ),
        (
            "space_before_the_colon",
            "  data/ : immutable\n",
            "can have only",
        ),
        (
            "space_in_a_path",
            "  my data/: immutable\n",
            "can have only",
        ),
        (
            "letter_that_is_not_ascii",
            "  caf\u{e9}/: immutable\n",
            "can have only",
        ),
        (
            "backslash",
            "  data\\iris.data: immutable\n",
            "can have only",
        ),
        (
            "starts_with_a_hyphen",
            "  -data/: immutable\n",
            "can have only",
        ),
        ("list", "  - data/\n", "key: value"),
        ("rule_of_stage_2", "  data/: append_only\n", "not built"),
        ("no_rule", "  data/:\n", "unknown rule"),
        (
            "leaves_the_project",
            "  ../secret.csv: immutable\n",
            "stay in the project",
        ),
        ("absolute_path", "  /etc/passwd: immutable\n", "relative"),
        ("four_spaces", "    data/: immutable\n", "two spaces"),
        ("tab", "\tdata/: immutable\n", "tab"),
        ("nothing", "", "protects nothing"),
    ];
    for (name, lines, cause) in cases {
        let text = format!("version: 1\nprotected:\n{lines}");
        let (status, output) = seal_policy(&format!("policy_{name}"), &text);
        assert_eq!(status, 2, "{name}: {output}");
        assert!(
            output.starts_with("ERROR ") && output.contains(cause),
            "{name}: {output}"
        );
    }
    let cases = [
        ("no_version", "protected:\n  data/: immutable\n", "version"),
        (
            "version_2",
            "version: 2\nprotected:\n  data/: immutable\n",
            "version: 1",
        ),
        (
            "flow_style",
            "version: 1\nprotected: {data/: immutable}\n",
            "alone on its line",
        ),
        (
            "path_with_no_protected",
            "version: 1\n  data/: immutable\n",
            "below `protected:`",
        ),
    ];
    for (name, text, cause) in cases {
        let (status, output) = seal_policy(&format!("policy_{name}"), text);
        assert_eq!(status, 2, "{name}: {output}");
        assert!(
            output.starts_with("ERROR ") && output.contains(cause),
            "{name}: {output}"
        );
    }
}

#[test]
fn a_policy_that_is_not_utf8_text_gives_error() {
    let project = folder("policy_not_utf8");
    fs::write(project.join("zerotrust.yaml"), [0xff, 0xfe, b'\n']).unwrap();
    let (status, output) = run(&project, &["seal"]);
    assert_eq!(status, 2);
    assert!(
        output.starts_with("ERROR ") && output.contains("UTF-8"),
        "{output}"
    );
}
