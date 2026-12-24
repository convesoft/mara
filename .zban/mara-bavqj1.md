---
title: "Decide how Mara's changes to cargo-affected reach it: upstream issues or a fork"
status: todo
type: task
tags:
  - maintainer
related:
  - mara-jc2nb8
discovered_from: mara-jc2nb8
created_at: 2026-12-24T14:41:17Z
---

Goal: each change to cargo-affected that Mara's coverage collection would gain from is either proposed upstream, carried in a fork, or dropped, by the maintainer's decision.

Context: Mara pins cargo-affected at upstream commit c21ef98 (max-sixty/cargo-affected, 2026-12-20), in `.github/workflows/coverage.yml` and in the maintainer's mise configuration, because no release since 0.4.1 holds the coverage of started executables (#183) or rules that select single tests (#41). The measurements are in mara-jc2nb8, taken on 2026-12-24 on a machine with 32 threads and 14 GB of memory. This issue collects what they suggest changing in cargo-affected, so that a fork or an upstream issue can start from one page. Source references are to that commit.

Candidates, most valuable first:

1. Instrument workspace crates only. `collect` adds `-C instrument-coverage` to `RUSTFLAGS` (`src/collect.rs`, around lines 1654 to 1683), so every dependency is instrumented, and then drops the coverage of files under `/rustc/`, `/.cargo/` and `/target/` (`src/collect.rs:668`).
   - Measured with a `RUSTC_WRAPPER` script that removes the flag for crates whose manifest is outside the workspace: test time 168 s against 324 to 326 s at 8 test threads; at 32 threads 63 s, where the full instrumentation was stopped by systemd-oomd with 24.8 GB of swap; CPU 17 min against 60; raw profiles at most 67 to 281 MB against 6.5 GB.
   - Selection was the same, name by name, for four one-line edits (40, 623, 35 and 49 tests).
   - Upstream form: pass the flag through `RUSTC_WORKSPACE_WRAPPER`, which Cargo runs for workspace members only, behind a setting, because a repository with `path` dependencies outside its workspace needs them instrumented.
   - nx-rust is adding the same as `skipDependencyCoverage` (nxr-9bhdmb), which skips registry and git dependencies and keeps those that depend on a local crate. If upstream gains a setting, that option becomes a pass-through.
2. Make staged profiles readable before merging. `daemon::modes_hold_whatever_the_umask_and_a_lock_of_another_mode_is_refused` starts `mara` under `umask 0777`, so the child writes its profile with mode 000, and `llvm-profdata merge` of Rust 1.100.0 aborts on it ("PLEASE submit a bug report", exit 132). After `chmod 644` the same file merges. A few lines in the runner shim before the merge would give that test its coverage. The abort itself is a bug in LLVM's tool that could be reported there.
3. Drop generated dependency code from the database. The database holds ranges for files under the build directory, such as `target/affected/build/debug/build/cranelift-codegen/<hash>/out/isle_x64.rs`, although `llvm-cov export` gets `--ignore-filename-regex` with `/target/`. A comment at `src/collect.rs:660` says that the regex shrinks `files[]` only and that `coverage::build_function_map` filters by path key; why these paths pass that filter is not investigated. Of 600,889 stored ranges, 117,936 were in such files of cranelift's build scripts, which no change in the repository can touch. Candidate 1 removes them as a side effect for dependencies; a workspace crate's own generated code would still be stored.
4. A release, and a way to tell builds apart. The pinned commit and 0.4.1 both report version 0.4.1. nx-rust has to inspect a baseline to learn whether it holds the coverage of started executables (convesoft/nx-rust#164), and a version manager's shim hides a changed build. A release with #183 and #41 lets Mara pin a version again.
5. Coverage of forcibly terminated subprocesses. Upstream declined it on 2026-12-08 as #181: an opt-in mode using LLVM's continuous profiles (`-C llvm-args=-runtime-counter-relocation` and `%c` in `LLVM_PROFILE_FILE`), which a reporter showed to work on x86_64 Linux after `SIGKILL`. Only a fork can carry it. Mara's need is small: the tests that kill or interrupt `mara` on purpose have no coverage, are reported as new and run on every selection, and since PR #262 the test helper ends daemons with SIGTERM.

Not candidates: the nested-workspace path handling (nxr-hsds6e in nx-rust; Mara's workspace is at the root of its repository), and rules, which work as Mara needs since #41.

- [ ] Decide between upstream issues, a fork, or both, and for which candidates
- [ ] For candidate 1, measure nx-rust's `skipDependencyCoverage` on Mara first, so that the proposal cites the option as shipped
- [ ] File or implement what was decided, and link it here
- [ ] When a release or a fork replaces the pinned commit, update `.github/workflows/coverage.yml`, `docs/distribution.mara.md` and the mise pin
