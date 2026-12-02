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

0trust obeys its own idea: a change cannot change the checks that examine it.

| Control | What it does |
|---|---|
| [SPEC.md](SPEC.md) | The law for what 0trust is. Only the owner changes it. |
| [ci/guard.sh](ci/guard.sh) | Deterministic checks: document size, source size, tests that only grow, no rule change in a code change. |
| Workflow `guard` | Runs the guard of `main` on each pull request. A pull request cannot change the rules that examine it. |
| Workflow `test` | Format, lints, and tests. It runs code that is not trusted, thus it has no secret. |
| Workflow `ai-review` | A model reads all of the diff as a second reader. It runs from `main` and does not run code of the pull request. |
| [ci/ruleset.json](ci/ruleset.json) | The branch rules for `main`: pull requests only, `guard` and `test` must pass. |

The AI review is advice. The deterministic checks and the owner decide.

## One account for now

This repository has one GitHub account: the owner. The owner writes each change with agents,
pushes a branch, opens a pull request, and merges it.

The rules enforce:

- No direct push to `main`. Each change goes through a pull request.
- `guard` and `test` must pass before a merge.
- A pull request cannot change the checks that examine it.

The rules do not enforce:

- An approval from a second person. Who has the token of the owner can merge when the checks
  pass. That includes an agent in the terminal of the owner. The merge is visible in the
  history, and the owner can revert it.

Use "Squash and merge" or "Rebase and merge". The rules reject a merge commit.

## Later: two accounts

With two accounts, one account writes a change and a different account approves it.
Do this before Stage 1 is complete. The signing key of Stage 1 needs the same separation.

| Account | Who uses it | What it does |
|---|---|---|
| Owner | The person, in the browser. | Approves, merges, and changes settings. It does not write changes. |
| Agent | Each coding agent, in the terminal. | Pushes branches and opens pull requests. It cannot change settings. |

Replace `<agent>` with the name of the agent account.

1. Make a second GitHub account for agents. The GitHub terms permit one machine account for each
   person. Turn on two-factor authentication.
2. As the owner, open Settings > Collaborators and add `<agent>`. As the agent, accept the invitation.
3. On the computer where agents work, sign in to `gh` as the agent:

       gh auth login --hostname github.com --git-protocol https --web

   `gh` shows a code. Do not let it open your usual browser: the owner is signed in there.
   Open `https://github.com/login/device` in a private window, sign in as `<agent>`, and enter the code.
4. In this repository, make `git` use the account that is active in `gh`:

       git config --local credential.https://github.com.helper ""
       git config --local --add credential.https://github.com.helper "!gh auth git-credential"

5. Make sure that this command gives `<agent>`:

       gh api user --jq .login

6. Make the branch rules strict. In the ruleset `main`, set "Required approvals" to 1. Turn on
   "Require review from Code Owners" and "Require approval of the most recent reviewable push".
   Make the same change in `ci/ruleset.json`.

`gh auth status` shows the active account. `gh auth switch` changes it.

Then each change goes this way:

1. The agent makes a branch, pushes it, and opens the pull request.
2. `guard` and `test` must pass. `ai-review` gives advice.
3. The owner reads the change in the browser, approves it, and merges it.

The owner does not push to the branch of an agent. The rules reject the approval of the person
who made the last push. If the change is wrong, the owner tells the agent to correct it.

Limits of the two accounts:

- The token of the owner is still on the computer. An agent that looks for it can find it and
  can change the rules. The change is visible in the history of the rules, but it is not stopped.
  To stop it, remove the owner from the computer where agents work: `gh auth logout --user <owner>`,
  and delete the `github.com` password in Keychain Access. Then the owner uses only the browser.
- An account that can push can read a repository secret through a workflow on its own branch.

## Contribute

Read [CLAUDE.md](CLAUDE.md). The rules are the same for a person and for an agent.
