# Changelog

The newest release is first. The tag of a release is `v` and the version, for example `v0.1.0-alpha.1`.

## 0.1.0-alpha.1

The first release. It has Stage 1 and Stage 2 of [SPEC.md](SPEC.md). No independent person examined the code.

### What it can do

- `init` writes the policy `zerotrust.yaml`. The policy names the protected files and folders. The only rule is `immutable`.
- `init --anchor <anchor> --key <public key file>` puts the public key of the owner into the anchor.
- `seal` makes one SHA-256 hash for each block of 1 MiB of each protected file. The owner signs the hashes and the policy with an Ed25519 SSH key.
- Each seal has a number and the hash of the seal before it. The seal goes into the anchor.
- `seal` shows each difference from the newest seal before the owner signs. For a changed policy, it shows each rule that the policy removes or adds.
- `seal` refuses a key that has no passphrase.
- `verify` compares the policy and the protected files with the newest seal. It gives `PASS` (status 0), `FAIL` (status 1), or `ERROR` (status 2).
- A `FAIL` line names the file, the blocks that changed, and a change of the size.
- `verify --fingerprint <fingerprint>` and `verify --key <key file>` examine that the key of the anchor is the key of the owner.
- `verify --seal-at-least <number>` finds an old copy of the anchor.
- `verify` does the signature check in its own code. `seal` and `verify --key` run only `/usr/bin/ssh-keygen`, with an empty environment.
- Each output line shows control characters, Unicode format characters, U+2028, and U+2029 as codes.
- The variable `ZEROTRUST_ANCHOR` can give the anchor in place of `--anchor`.
- On an Apple M3 Pro, `verify` reads one file of 8.0 GB in 2.2 seconds, with 87 MB of memory. "Speed" in [README.md](README.md) has the method.
- The release has files for Linux (x86_64 and ARM64) and for macOS (ARM64). Each file has an attestation of its build.

### Fixes

None. This is the first release.

### Known limits

"Limits" in [SPEC.md](SPEC.md) has the full list. [SECURITY.md](SECURITY.md) has the trust assumptions.

- zerotrust finds a change. It does not stop a change.
- It does not protect the anchor or the key. On the computer of the owner, an agent can often write the anchor and read the key file.
- An old copy of the anchor with the old data gives `PASS`, if `verify` gets no `--seal-at-least`.
- It does not find a change that an agent takes back before `verify` reads the file.
- It does not find a change of the permissions or of the times of a file, or a deleted empty folder.
- The rule `append_only` and the commands `run`, `audit`, and `reproduce` are not built.
- On ARM, the hashes do not use the SHA-256 hardware of the processor.
- The release has no file for Windows. `seal` and `verify --key` need `/usr/bin/ssh-keygen`.
- zerotrust is not on crates.io and not on PyPI.
