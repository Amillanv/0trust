# 0trust

Scientific integrity infrastructure for AI-assisted research.

**Zero-trust engineering without zero-trust psychology.**

Consider the growing number of scientists and engineers using coding agents to develop ML systems. They face a fundamental problem: the same agent can write the acquisition code, modify the data, train the model, implement the evaluation and report the results.

That is an enormous concentration of trust.

0trust is an attempt to build a framework that separates those responsibilities and provides deterministic verification independently of the coding agent.

## Status

Stage 0. The program does not verify data yet. Do not use it to protect data.

[SPEC.md](SPEC.md) gives the purpose, the principles, the stages, and the limits.

## Build

    cargo build --release
    ./target/release/0trust --version

The package name is `zerotrust`. The command is `0trust`.

## How this repository protects itself

0trust obeys its own idea: a change cannot approve itself.

| Control | What it does |
|---|---|
| [SPEC.md](SPEC.md) | The law for what 0trust is. Only the owner changes it. |
| [ci/guard.sh](ci/guard.sh) | Deterministic checks: document size, source size, tests that only grow, no rule change in a code change. |
| Workflow `guard` | Runs the guard of `main` on each pull request. A pull request cannot change the rules that examine it. |
| Workflow `test` | Format, lints, and tests. It runs code that is not trusted, thus it has no secret. |
| Workflow `ai-review` | A model reads all of the diff as a second reader. It runs from `main` and does not run code of the pull request. |
| [ci/ruleset.json](ci/ruleset.json) | The branch rules for `main`: pull requests only, `guard` and `test` must pass, the owner approves. |

The AI review is advice. The deterministic checks and the owner decide.

## Contribute

Read [CLAUDE.md](CLAUDE.md). The rules are the same for a person and for an agent.
