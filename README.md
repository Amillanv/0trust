# zerotrust

Scientific integrity infrastructure for AI-assisted research.

**Zero-trust engineering without zero-trust psychology.**

Consider the growing number of scientists and engineers using coding agents to develop ML systems. They face a fundamental problem: the same agent can write the acquisition code, modify the data, train the model, implement the evaluation and report the results.

That is an enormous concentration of trust.

zerotrust is an attempt to build a framework that separates those responsibilities and provides deterministic verification independently of the coding agent.

## Status

Stage 1 is built. `init`, `seal`, and `verify` work: the owner signs a seal, and `verify` gives
`PASS`, `FAIL`, or `ERROR`. The only rule is `immutable`. The code is new. Only the owner and AI
reviews examined it.

zerotrust reads each byte one time and makes the hashes on all processors. Measured speed of
`verify`: 3.0 GB in a second. The data set was HIGGS, one file of 8.0 GB. The computer was an
Apple M3 Pro with 12 processors, with the file in the memory of the system.

[SPEC.md](SPEC.md) gives the purpose, the principles, the stages, and the limits.

## Install

zerotrust is not on crates.io and not on PyPI. The packages with that name there are different
software from other people. Install zerotrust from this repository:

    cargo install --locked --git https://github.com/Amillanv/zerotrust
    zerotrust --version

To build from a clone, run `cargo build --release`. The program is `target/release/zerotrust`.

The package, the repository, and the command have one name: `zerotrust`.

## Use

The owner does these steps. zerotrust needs `ssh-keygen` from OpenSSH to sign.
An agent must not be able to write the anchor or to read the signing key.

1. Make a folder for the anchor, outside the project. Use its real path, with no symbolic link.
2. In the project, make the policy. Then name the protected paths in `zerotrust.yaml`:

       zerotrust init

3. Put your public key into the anchor. The key is an Ed25519 SSH key with a passphrase:

       zerotrust init --anchor <anchor> --key ~/.ssh/id_ed25519.pub

4. Make a seal. `ssh-keygen` asks for your passphrase. zerotrust does not read the key file:

       zerotrust seal --anchor <anchor> --key ~/.ssh/id_ed25519

5. Examine the project at each later time:

       zerotrust verify --anchor <anchor>

| First word of the output | Status | Meaning |
|---|---|---|
| `PASS` | 0 | The policy and the protected files agree with the newest seal. The line shows the number of the seal and the fingerprint of the key. |
| `FAIL` | 1 | One line for each difference, or one line for a seal that is not from the key of the anchor. |
| `ERROR` | 2 | The check is not complete. The line says what to do. |

- The fingerprint in the `PASS` line is the fingerprint that `ssh-keygen -l -f <public key>` shows.
- After a change that you approve, run `seal` again. `verify` uses the newest seal.
- The variable `ZEROTRUST_ANCHOR` can give the anchor in place of `--anchor`.
- A program that reads the verdict uses the status, not the text.
- `seal` runs the first `ssh-keygen` of the PATH. It does not run one that is in the project.

## How this repository protects itself

zerotrust obeys its own idea: the guard that examines a change comes from `main`, not from the change.

| Control | What it does |
|---|---|
| [SPEC.md](SPEC.md) | The law for what zerotrust is. Only the owner changes it. |
| [ci/guard.sh](ci/guard.sh) | Deterministic checks: document size, source size, a number of tests that does not go down, no rule change in a code change. |
| Workflow `guard` | Runs the guard of `main` on each pull request. A pull request cannot change the guard that examines it. |
| Workflow `test` | Format, lints, and tests of the pull request. The workflow gives this job no secret and a token that can only read. |
| Workflow `ai-review` | A model reads all of the diff as a second reader. It runs from `main` and does not run code of the pull request. |
| [ci/ruleset.json](ci/ruleset.json) | The branch rules for `main`: pull requests only, `guard` and `test` must pass. |
| Actions policy `pull_request_target` | GitHub stops the event `pull_request_target` on a public repository by default. This policy of the repository permits it, because `guard` and `ai-review` must run from `main`. The owner set it in the settings. |

The AI review is advice. The deterministic checks and the owner decide.

## One account for now

This repository has one GitHub account: the owner. The owner writes each change with agents,
pushes a branch, opens a pull request, and merges it.

The rules enforce:

- No direct push to `main`. Each change goes through a pull request.
- `guard` and `test` must pass before a merge.
- A pull request cannot change the guard that examines it. The guard runs from `main`.

The rules do not enforce:

- An approval from a second person. Who has the token of the owner can merge when the checks
  pass, and can change the rules. That includes an agent in the terminal of the owner.
  A merge is visible in the history, and the owner can revert it.
- The quality of the tests. `test` runs the tests of the pull request. The guard counts the
  tests. It does not read them. A pull request can make a test weaker and pass.
- The `test` workflow. A pull request that changes only protected paths can change it. The guard
  shows the protected paths, but it does not stop the change.

Thus the owner must read each change to a test and each change to a protected path.

Use "Squash and merge" or "Rebase and merge". The rules reject a merge commit.

## Later: two accounts

With two accounts, the agent account writes a change and the owner account approves it.
The approval is independent only when an agent cannot use a credential of the owner.
A credential of the owner is the `gh` token, the git password, an SSH key, the browser session,
and, from Stage 1, the signing key. [SPEC.md](SPEC.md) makes the same assumption in "Limits".

Do all the steps before Stage 1 is complete.

| Account | Who uses it | What it does |
|---|---|---|
| Owner | The person, in the browser. | Approves, merges, and changes settings. It does not write changes. |
| Agent | Each coding agent, in the terminal. | Pushes branches and opens pull requests. It cannot change settings. |

Replace `<agent>` with the name of the agent account.

1. The owner makes a second GitHub account for agents. The GitHub terms permit one machine
   account for each person. Turn on two-factor authentication.
2. The owner opens Settings > Collaborators and adds `<agent>`. The agent account accepts the invitation.
3. The owner makes a place where agents work. No credential of the owner is in that place.
   Examples: a second user account of the operating system that is not an administrator,
   a container, or a different computer. A terminal in the user account of the owner is not such a place.
4. In that place, clone the repository and sign in to `gh` as the agent:

       gh auth login --hostname github.com --git-protocol https --web

   Enter the code in a browser that is signed in as `<agent>`, not as the owner.
5. In the clone, make `git` use the account that is active in `gh`:

       git config --local credential.https://github.com.helper ""
       git config --local --add credential.https://github.com.helper "!gh auth git-credential"

6. In the clone, make sure of three results:

       gh auth status                      # shows only <agent>
       git remote get-url --push origin    # starts with https://github.com/
       printf 'protocol=https\nhost=github.com\n\n' | git credential fill | grep username
                                           # gives username=<agent>

7. The owner revokes each credential that an agent was able to read before step 3. On GitHub:
   `gh` tokens are in Settings > Applications, personal access tokens are in Settings >
   Developer settings, and SSH keys are in Settings > SSH and GPG keys. Make a new value for
   each repository secret that was in a file on that computer.
8. The owner, in the browser, makes the branch rules strict. An agent does not do this step.
   In the ruleset `main`, set "Required approvals" to 1. Turn on "Require review from Code Owners"
   and "Require approval of the most recent reviewable push".
9. The agent makes the change of step 8 in `ci/ruleset.json`, in a pull request of its own.

If a step is not complete, the two accounts stop accidents only.

Then each change goes this way:

1. The agent makes a branch, pushes it, and opens the pull request.
2. `guard` and `test` must pass. `ai-review` gives advice.
3. The owner reads the change in the browser, approves it, and merges it.

The owner does not push to the branch of an agent: the approval of the person who made the last
push does not count for the merge. If the change is wrong, the owner tells the agent to correct it.

One limit stays: an account that can push can read a repository secret through a workflow on
its own branch. Thus give each repository secret a small spend limit.

## Contribute

Read [CLAUDE.md](CLAUDE.md). The rules are the same for a person and for an agent.

## Test data

The two files in `tests/data/` are copies of the Iris data set from the UCI Machine Learning
Repository, with no change. Their license is CC BY 4.0, not the license of the code.

Fisher, R. (1936). Iris [Dataset]. UCI Machine Learning Repository. https://doi.org/10.24432/C56C76

The speed in "Status" was measured on the HIGGS data set. It is not in this repository.

Whiteson, D. (2014). HIGGS [Dataset]. UCI Machine Learning Repository. https://doi.org/10.24432/C5V312

## License

Apache-2.0. The file [LICENSE](LICENSE) has the text.
