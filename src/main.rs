//! zerotrust: deterministic verification of protected data. SPEC.md is the law for this program.

use std::process::ExitCode;

/// The exit status when zerotrust cannot give a verdict.
/// Status 0 is only for a check that ran and passed (SPEC.md, principle 2).
const NO_VERDICT: u8 = 2;

fn main() -> ExitCode {
    match std::env::args().nth(1).as_deref() {
        Some("--version") => println!("zerotrust {}", env!("CARGO_PKG_VERSION")),
        Some(command @ ("init" | "seal" | "verify")) => {
            eprintln!("zerotrust: `{command}` is not built yet. No check ran.");
            return ExitCode::from(NO_VERDICT);
        }
        _ => {
            eprintln!("Use: zerotrust <init | seal | verify | --version>. See SPEC.md.");
            return ExitCode::from(NO_VERDICT);
        }
    }
    ExitCode::SUCCESS
}
