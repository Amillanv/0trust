# Rules for agents

These rules are for each agent that works in this repository: Claude Code, Codex, and others.
`SPEC.md` is the law for what zerotrust is. This file is the law for how you work.
Read `SPEC.md` before you start.

## The owner decides

1. Build only what `SPEC.md` gives for the current stage. If a task needs more, stop and ask the owner.
2. Do not change a protected path unless the owner asks for that change. `PROTECTED` in `ci/guard.sh` lists the protected paths.
3. Put a change to a protected path in a pull request of its own. The guard rejects a mix.
4. Do not add a dependency unless the owner approves it. First show why the standard library is not sufficient.
5. Do not merge, push to `main`, or change a setting on GitHub. The owner does that.

## Never make a check weaker

6. If a check fails, repair the cause or report the failure. Do not change the check.
7. Do not delete, ignore, or weaken a test. Do not raise a limit. Do not turn off a lint.
8. Each new behavior has a test. Write the test first and see it fail. Then write the code.
9. A check that did not run is not a pass (`SPEC.md`, principle 2). An error must never become status 0.

## Tell the truth

10. Say what you ran and what the result was. Say what you did not check.
11. In the pull request description, say all that the change does. The reviewer reports a change that the description does not state.
12. Do not write a secret, a key, or personal data in a file, a commit, or a log.

## Code

- Rust, edition 2024. No `unsafe` code, no async code, no macros of your own.
- Prefer a plain function to a trait. Prefer a plain type to a generic type.
- A comment says why. The code says what.
- An error message says what failed and what to do.

## Writing

- Use the writing rules of ASD-STE100: short sentences, active voice, one idea in each sentence.
- An instruction has a maximum of 20 words. A description has a maximum of 25 words.
- Use the words of the table "Words" in `SPEC.md`. One word has one meaning.
- Each document has a maximum of 200 lines.
- The documents are `README.md`, `SPEC.md`, and `CLAUDE.md`. Do not add a document.

## Commands

Run all of these before you say that the work is complete. The guard reads commits, not the work tree.

    cargo fmt --check
    cargo clippy --locked --all-targets -- -D warnings
    cargo test --locked
    ci/guard.sh origin/main HEAD

## Layout

| Path | Content |
|---|---|
| `src/` | The program. |
| `tests/` | Tests that run the real program. |
| `ci/guard.sh` | The deterministic checks of these rules. `ci/guard_test.sh` tests them. |
| `ci/ruleset.json` | The branch rules for `main`. |
| `.github/` | The workflows and the AI review. |

## Sessions

- One session does one item of the current stage.
- Keep each answer short. Do not write a plan or a summary into a file.
