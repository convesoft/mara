---
title: Give worktrees the coverage baseline of the main checkout
status: done
type: task
discovered_from: mara-jc2nb8
created_at: 2026-12-24T18:40:38Z
closed_at: 2026-12-24T18:51:31Z
---

Goal: a new worktree can select tests by coverage at once, and the baseline it uses is kept current without a schedule or a wrapper around the test command.

Context: the maintainer's design of 2026-12-24. A baseline lives in `target/affected/` of one checkout. Copying `coverage.db` and `nx-rust-context.json` from one worktree to another works: a scratch worktree with only those two files selected the same 67 tests of `mara` for an edit to `crates/mara/src/cli/read.rs` as a worktree with its own collection, with a commit ahead of the baseline's.

- A worktree does not collect. Its setup copies the baseline when the main checkout has one, and otherwise does nothing.
- A developer collects once in the main checkout after cloning.
- Collect with 8 test threads through Berth, so that other work on the machine goes on.
- The agent that merges a pull request refreshes the baseline in the main checkout afterwards when the baseline is 10 or more commits behind `main`, or when the pull request changed `Cargo.lock`, a `Cargo.toml` or `rust-toolchain.toml`. It does so only if that checkout is on `main` and clean, after a fast-forward.
- A stale baseline selects more tests, and one that no longer fits runs full suites: neither leaves a test out.

- [x] A script copies the two files from the main checkout into a worktree, and the worktree setup of the T3 project runs it
- [x] Measure a refresh without `--fullCollect` after one commit
- [x] AGENTS.md has the rule for the agent that merges
- [x] The docs tell a developer to collect after cloning
- [x] Register `test:affected`, or state why not

## Summary of Changes

- `scripts/copy-coverage-baseline.sh` copies `coverage.db` and `nx-rust-context.json` from the main checkout into a worktree, and does nothing in the main checkout, without a baseline there, or while a collection holds its lock. The worktree setup script of the T3 project, a setting outside the repository, now runs it where it exists.
- `scripts/refresh-coverage-baseline.sh` is the one command for after cloning and after a merge. It acts only on a main checkout that is on a clean `main`, fast-forwards it, and collects when the baseline is missing, 10 or more commits behind, or older than a change to `Cargo.lock`, a `Cargo.toml` or `rust-toolchain.toml`. It reads the baseline's commit from the database with `sqlite3`, and collects when that is not installed. `--force` collects in any case.
- AGENTS.md has the command `test:affected` and the rule to run the refresh script after a merge; `t3.json` registers the command; `docs/distribution.mara.md` has the section "Select tests locally".

Measured on 2026-12-24:

- A refresh without `--fullCollect` after a commit with a one-line Rust edit re-collected 50 tests in 37 s. After a commit with no Rust change it failed twice in 8 to 9 s: only the six tests that never yield coverage ran, cargo-affected refused a result without ranges, and nx-rust dropped the baseline's record, so the next collection was a full one. The scripts therefore collect in full. Reported to nx-rust in a thread of its own and recorded for cargo-affected in mara-bavqj1.
- The first collection in the main checkout through the script, with 8 test threads through Berth without its exclusive flag: 235 s, 20 min of CPU, 1,062 tests passed. A second run of the script kept the baseline ("0 commits behind").
- The copy script, run in this worktree, copied that baseline, and `test:affected` for an edit to `crates/mara/src/cli/read.rs` ran 67 tests of `mara` in 40 s. It was also tested in a throwaway repository for its four cases.

Checks: `pnpm run checks:fast` exits 0.
