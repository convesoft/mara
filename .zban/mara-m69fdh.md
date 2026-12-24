---
title: Give worktrees the coverage baseline of the main checkout
status: in-progress
type: task
discovered_from: mara-jc2nb8
created_at: 2026-12-24T18:40:38Z
---

Goal: a new worktree can select tests by coverage at once, and the baseline it uses is kept current without a schedule or a wrapper around the test command.

Context: the maintainer's design of 2026-12-24. A baseline lives in `target/affected/` of one checkout. Copying `coverage.db` and `nx-rust-context.json` from one worktree to another works: a scratch worktree with only those two files selected the same 67 tests of `mara` for an edit to `crates/mara/src/cli/read.rs` as a worktree with its own collection, with a commit ahead of the baseline's.

- A worktree does not collect. Its setup copies the baseline when the main checkout has one, and otherwise does nothing.
- A developer collects once in the main checkout after cloning.
- The agent that merges a pull request refreshes the baseline in the main checkout afterwards when the baseline is 10 or more commits behind `main`, or when the pull request changed `Cargo.lock`, a `Cargo.toml` or `rust-toolchain.toml`. It does so only if that checkout is on `main` and clean, after a fast-forward.
- A stale baseline selects more tests, and one that no longer fits runs full suites: neither leaves a test out.

- [ ] A script copies the two files from the main checkout into a worktree, and the worktree setup of the T3 project runs it
- [ ] Measure a refresh without `--fullCollect` after one commit
- [ ] AGENTS.md has the rule for the agent that merges
- [ ] The docs tell a developer to collect after cloning
- [ ] Register `test:affected`, or state why not
