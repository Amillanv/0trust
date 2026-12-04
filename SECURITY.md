# Security

A fault in zerotrust can give a false `PASS`. Report such a fault in private.

## Supported versions

| Version | Supported |
|---|---|
| The newest release | Yes |
| Each older release | No. Install the newest release. |

No independent person examined the code. Only the owner and AI reviews examined it.

## Report a vulnerability

1. Do not open a public issue or a public pull request.
2. Open https://github.com/Amillanv/zerotrust/security/advisories/new. Only the owner can read your report.
3. Give the output of `zerotrust --version`, the operating system, and the steps that show the fault.
4. Do not put a private key, a passphrase, or private data into the report.

The owner answers in the report. A repair comes in a new release, and [CHANGELOG.md](CHANGELOG.md) names it.

## Threat model

zerotrust answers one question: do the policy and the protected files agree with the newest seal
of the owner? zerotrust does not trust an agent: a program or a person that changes files in the
project. An agent wants a `PASS` for data that changed, or it wants to hide a change.

An agent can do these things:

- Change, add, or delete each file of the project, also the policy.
- Give a file a name with special characters.
- Put a program with the name `ssh-keygen` into the PATH, and set variables of the environment.

These are vulnerabilities, if the trust assumptions below are true:

- `verify` gives `PASS` or status 0, but the policy or a protected file differs from the newest seal.
- `verify` accepts a seal that the key of the anchor did not sign.
- A check did not run, and the status is 0.
- Text from a file, a file name, or an argument makes a false verdict line in the output.
- `seal` or `verify --key` runs a program that is not `/usr/bin/ssh-keygen`, or gives it a variable of the environment.
- A release file does not agree with its attestation.
- Each other way to a false `PASS` that "Limits" in [SPEC.md](SPEC.md) does not name.

These are not vulnerabilities. They are limits of the design, and "Limits" in [SPEC.md](SPEC.md) has the full list:

- An agent writes the anchor, or reads the key file and the passphrase.
- An agent puts a false zerotrust in the place of the real program, or controls the operating system.
- An old copy of the anchor with the old data gives `PASS`, if `verify` gets no `--seal-at-least`.
- An agent changes the data, uses it, and puts it back before `verify` reads it.
- A change of the permissions or of the times of a file gives `PASS`.

## Trust assumptions

A verdict is correct only if these are true:

- An agent cannot read the key of the owner and cannot write to the anchor.
- The zerotrust program that gives the verdict is the real program. The owner or CI runs it, and an agent does not report the verdict.
- `/usr/bin/ssh-keygen` is the real program of OpenSSH.
- An agent does not control the operating system of the computer that gives the verdict.
- SHA-256 and Ed25519 are secure.

A release file is the real program only if these are true also:

- Only the owner can push a tag to this repository. A tag `v*` starts the workflow `release`. An agent that has the credentials of the owner can push a tag also.
- GitHub Actions and Sigstore are correct. They make and keep the attestation of each release file.
- The Rust toolchain and the two dependencies, `sha2` and `ed25519-compact`, have no bad code. `Cargo.lock` holds the hash of each dependency.

The attestation shows that the workflow `release` of this repository built the file from the commit of the tag. It does not show that the code is correct.
