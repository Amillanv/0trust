//! zerotrust: deterministic verification of protected data. SPEC.md is the law for this program.

mod anchor;
mod manifest;
mod policy;

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

/// The exit status when zerotrust did not finish its work (SPEC.md, "Verdict": ERROR).
/// Status 0 is only for checks that ran and passed (SPEC.md, principle 2).
const ERROR: u8 = 2;
/// The exit status when zerotrust found a change that the rules do not permit: FAIL.
const FAIL: u8 = 1;

/// The first policy. It protects nothing: the owner must name the paths.
const FIRST_POLICY: &str = "\
# The policy of zerotrust for this project. SPEC.md gives the rules.
# Name each protected file or folder below `protected:`, with two spaces before it.
# A folder ends with `/`. The only rule is `immutable`: no change. Example:
#   data/train.csv: immutable
#   evaluation/: immutable
version: 1
protected:
";

fn main() -> ExitCode {
    command().unwrap_or_else(|message| {
        line(&format!("ERROR {message}"));
        ExitCode::from(ERROR)
    })
}

/// Prints one FAIL line or one ERROR line. It shows a control character as its code. Thus a
/// name or an argument cannot start a new line, and cannot change what a terminal shows:
/// a line that starts with the word of a verdict comes only from zerotrust.
fn line(text: &str) {
    let mut shown = String::new();
    for c in text.chars() {
        if c.is_control() {
            shown.extend(c.escape_default());
        } else {
            shown.push(c);
        }
    }
    println!("{shown}");
}

/// Runs the command that the arguments name.
fn command() -> Result<ExitCode, String> {
    // `std::env::args` stops the program when an argument is not UTF-8 text. That is not a
    // verdict. Thus zerotrust reads the arguments as they are, and it gives an ERROR line.
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string())
        .collect::<Result<_, _>>()
        .map_err(|_| "an argument is not UTF-8 text. Give a path that is UTF-8 text.")?;
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        ["--version"] => {
            println!("zerotrust {}", env!("CARGO_PKG_VERSION"));
            Ok(ExitCode::SUCCESS)
        }
        ["init"] => init(),
        ["seal"] => seal(None),
        ["seal", "--anchor", folder] => seal(Some(folder)),
        ["verify"] => verify(None),
        ["verify", "--anchor", folder] => verify(Some(folder)),
        _ => Err(
            "Use: zerotrust <init | seal | verify | --version> [--anchor <folder>]. See SPEC.md."
                .into(),
        ),
    }
}

/// Writes the first policy file. It does not replace a file: the owner wrote that one.
fn init() -> Result<ExitCode, String> {
    let name = policy::FILE;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(name)
        .map_err(|e| format!("cannot make {name}: {e}. zerotrust does not replace a policy."))?;
    file.write_all(FIRST_POLICY.as_bytes())
        .map_err(|e| format!("cannot write {name}: {e}. Delete the file and run `init` again."))?;
    drop(file);
    // The check of `init`: the file on the disk is the file that it wrote.
    if fs::read(name).ok().as_deref() != Some(FIRST_POLICY.as_bytes()) {
        return Err(format!(
            "{name} is not what `init` wrote. Delete it and run `init` again."
        ));
    }
    println!("{name} is ready. Add the protected paths, then run `zerotrust seal`.");
    Ok(ExitCode::SUCCESS)
}

/// Reads the bytes of the policy file of the project, or gives `None` if it is absent.
/// An agent can write this path. Thus zerotrust does not open a link or a pipe there.
fn policy_bytes() -> Result<Option<Vec<u8>>, String> {
    let name = policy::FILE;
    if manifest::is_folder(Path::new(name))?.is_none() {
        return Ok(None);
    }
    let bytes = fs::read(name).map_err(|e| format!("cannot read {name}: {e}."))?;
    Ok(Some(bytes))
}

/// Reads the policy of the project. Gives its bytes and its protected paths.
fn read_policy() -> Result<(Vec<u8>, Vec<String>), String> {
    let name = policy::FILE;
    let bytes = policy_bytes()?
        .ok_or_else(|| format!("{name} is absent. Run `zerotrust init` in the project."))?;
    let text = std::str::from_utf8(&bytes)
        .map_err(|_| format!("{name} is not UTF-8 text. Write it again as plain text."))?;
    let paths = policy::parse(text)?;
    Ok((bytes, paths))
}

/// Adds the next seal to the anchor: a copy of the policy, and the manifest of the data.
fn seal(flag: Option<&str>) -> Result<ExitCode, String> {
    let (policy, paths) = read_policy()?;
    let anchor = anchor::find(flag)?;
    let manifest = manifest::build(&paths, true)?;
    let files = [
        ("policy", policy.as_slice()),
        ("manifest", manifest.as_bytes()),
    ];
    let number = anchor::add(&anchor, &files)?;
    let count = manifest
        .lines()
        .filter(|line| line.starts_with("file "))
        .count();
    println!(
        "seal {number} is in the anchor: the policy and the manifest. Protected files: {count}."
    );
    Err(format!(
        "seal {number} has no signature. The signature is not built yet."
    ))
}

/// Compares the project with the newest seal of the anchor. Prints one line for each difference.
fn verify(flag: Option<&str>) -> Result<ExitCode, String> {
    let anchor = anchor::find(flag)?;
    let number = anchor::newest(&anchor)?;
    if number == 0 {
        return Err("the anchor has no seal. Run `zerotrust seal` first.".into());
    }
    let policy = anchor::read(&anchor, number, "policy")?;
    let manifest = anchor::read(&anchor, number, "manifest")?;
    // An agent can write the policy of the project. Thus `verify` only compares its bytes. The
    // sealed policy decides which files `verify` examines.
    let name = policy::FILE;
    let mut failed = match policy_bytes()? {
        Some(bytes) if bytes == policy.as_bytes() => false,
        Some(_) => {
            line(&format!("FAIL {name}: the policy changed"));
            true
        }
        None => {
            line(&format!("FAIL {name}: absent"));
            true
        }
    };
    let now = manifest::build(&policy::parse(&policy)?, false)?;
    for (path, difference) in manifest::differences(&manifest, &now)? {
        line(&format!("FAIL {path}: {difference}"));
        failed = true;
    }
    if failed {
        return Ok(ExitCode::from(FAIL));
    }
    // No line of a check that did not finish has the word of the good verdict in it.
    Err(format!(
        "seal {number} has no signature, and the signature check is not built yet. zerotrust found no difference, but it cannot give a verdict."
    ))
}
