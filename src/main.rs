//! zerotrust: deterministic verification of protected data. SPEC.md is the law for this program.

mod policy;

use std::fs;
use std::io::Write;
use std::process::ExitCode;

/// The exit status when zerotrust did not finish its work (SPEC.md, "Verdict": ERROR).
/// Status 0 is only for checks that ran and passed (SPEC.md, principle 2).
const ERROR: u8 = 2;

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
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args[..] {
        ["--version"] => {
            println!("zerotrust {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        ["init"] => init(),
        ["seal"] => seal(),
        ["verify"] => Err("`verify` is not built yet. No check ran.".into()),
        _ => Err("Use: zerotrust <init | seal | verify | --version>. See SPEC.md.".into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            println!("ERROR {message}");
            ExitCode::from(ERROR)
        }
    }
}

/// Writes the first policy file. It does not replace a file: the owner wrote that one.
fn init() -> Result<(), String> {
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
    Ok(())
}

/// Reads the policy of the project. Gives its bytes and its protected paths.
fn read_policy() -> Result<(Vec<u8>, Vec<String>), String> {
    let name = policy::FILE;
    let bytes = fs::read(name)
        .map_err(|e| format!("cannot read {name}: {e}. Run `zerotrust init` in the project."))?;
    let text = std::str::from_utf8(&bytes)
        .map_err(|_| format!("{name} is not UTF-8 text. Write it again as plain text."))?;
    let paths = policy::parse(text)?;
    Ok((bytes, paths))
}

fn seal() -> Result<(), String> {
    let (_, paths) = read_policy()?;
    let count = paths.len();
    Err(format!(
        "the policy is good: {count} protected paths. The manifest is not built yet."
    ))
}
