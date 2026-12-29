---
title: Prove which Blood artifacts and tests ran
status: done
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-3kesx7
created_at: 2026-12-28T16:33:01Z
closed_at: 2026-12-28T17:43:11Z
---

Bind each fresh report to the exact clean source tree, evaluated Blood source, compiler, dependencies, target, profile and artifact bytes. Check test and release executables separately. Keep the existing dev evidence Rust workflow intact. Check a current candidate against the Rust-only contract list.

Mara items: ADR-PORT-EVIDENCE, ADR-TEST-EVIDENCE, ADR-PORT-PROOF, ADR-PORT-HOOKS, REQ-LEAN-TEST-GATE, REQ-LEAN-TEST-EXECUTION.

Check in disposable projects. Reproduce and reject a stale passing run relabeled with the newer failing SHA, absent paths, a wrong profile, unindexed test cases, refused cases, and missing reports. Run a positive and negative full proof through the installed results reader. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Use ADR-PORT-REPORTS. The runner must fail if it would treat a stale report as current. A package test can run without reading any MARA_* variable. Stage and compare the actual artifacts for those tests separately.

**Proof** On a disposable copy of 2d81b286 with these changes, `dev checks` passed 1,110 nextest and 233 Vitest cases, including all 13 new cases with Blood 0.0.25 and the installed Rust Mara. The enforcement map has no missing checks. The revision views were complete, retained the earlier tests and grew from 1,282 to 1,295 indexed tests. The new tests exercise a passing and a failing proof of a small four-artifact fixture, ambiguity, refusals, omitted tests, an older report relabeled with the newer failing commit, a shared store, misplaced hooks, different packages and a test that can pass without an artifact.

**Use** Run `dev exec node scripts/blood-evidence.mjs tests test release` for the workspace and both executables. Name a suite with `suite:functional`, `suite:hosts` or `suite:performance`. Naming any part gives partial evidence only. A complete run takes `--package <tarball>` for each assembled package, a clean Git tree, every build and every suite. The evidence command checks package bytes. The install tests still need to exercise them.

**Control** On a separate disposable copy with mara-xxp8ea and the port’s real workspace, the partial command ran all five tests uncached. Both builds reproduced byte for byte. Editing the version function invalidated the earlier report and both builds. A complete run refused the missing addon and browser. It credited none of the 415 contracts. Populate reference/blood-checks.tsv with actual replacement cases as they land. A named case must pass with the required markers. A nextest case that still passes with no candidate earns no credit.

**Rejected** A commit label alone, a reused store, comparing package test identity directly to build identity, and treating a partial run as a complete one. Use the evaluated source from a new store with the compiler, target, profile, dependencies and outputs. A machine without the pinned Blood and Mara skips twelve integration tests. Require those tests to run for port acceptance.

**Review and recheck** A saved nextest pass with a new label used to count after changing an assertion from 2 to 3. Rechecking now rebuilds and reruns the saved suites and their controls. Only fresh results count. The changed assertion now fails and earns no credit. The report must match Cargo’s list of enabled cases. A full run checks the independently listed debug and release builds. The debug performance suite covers 59 tests including the 31 absent from release. The other profile includes all 49 enabled release performance tests. Filtering out one case fails the proof. Only a successful full run reports success as complete. Checking a missing artifact or package fails. The optional tables in `reference/blood-checks/` share the checks of the root table, including duplicate detection.

**Proof** `dev checks` passed 1,110 nextest and 244 Vitest cases in a disposable copy. The installed Mara read all 24 evidence tests, 24 matching declarations and 28 passing verification links. Two passing tests had no link before that comparison caught them. The 10 real host tests passed in a fresh copy with the Rust modules and failed with neither module. This verifies preparation alone. Selecting the first Blood executable correctly reported the two failing version cases. The full proof awaits the remaining operations, addon and browser. A hash in the saved manifest cannot replace rerunning tests because a stale manifest can carry the new hash.

**Second review** A recheck now compares the source again after judging. It compares the saved gate rows with the saved reports, checks the run against fresh results, and retains and verifies the packages. Suite selection cannot choose two executables. Artifact-only checks verify the complete evaluated Blood identity. The standalone diagnostic_memory harness is required in the inventory. Missing rows of a failed full run remain unavailable.

**Proof** All six findings reproduced at bce2ddfb. The same disposable fixtures now reject a missing harness, an old identity, a missing cases.json, a concurrent source edit and a release binary selected in debug. The failed run correctly reports unavailable. Both clean controls passed. `dev checks` passed 1,110 nextest and 248 Vitest cases, including all 28 evidence tests. The installed Mara matched 28 declarations and 35 passing links. The workspace proof still reported five real tests and no credit for the 415 contracts at this revision. Both original version integration checks still detect the unfinished CLI.

The maintainer has since kept project convert in Rust. This change leaves the complete inventory in place. The follow-up under mara-0mn2dc must count the Rust-only cases separately and preserve each remaining assertion before acceptance.

**Third review** The four reported failures reproduced on dd9e1ea4. A relative path to Mara failed after a change of directory. Asking to compare a file in the old results deleted that input. A missing package left old proof valid. Relabeling stale Blood results gave one contract credit despite a failed check.

Resolve explicit paths in the caller's directory. Keep command lookup for a bare name. Invalidate an old run before checking its replacement and exclude stale reports from credit. A locked directory of per-run markers replaces the fixed invalidation file, which could overwrite a caller's file or its link. Only the last run started can publish. Check the attempt and report before removing a saved run. Refuse overlapping inputs and preserve unrelated files, even beside a foreign run.json.

**Proof** The same controls now reject stale reports with zero credit, missing packages and overlapping inputs. The relative reporter path works for recording and checking. File, link and interrupted-run controls passed. I repeated the foreign run.json case on a disposable directory and recovered both original files unchanged. dev checks passed 1,110 nextest and 252 Vitest cases. Installed Mara found all 32 new cases, 32 passing declarations and 41 passing verification links. Both views were complete from the original base with 1,282 tests before and 1,314 after. No check was missing or unavailable.

In a disposable combination with 39b9cd5a, record and check passed 12 Blood cases and credited exactly the guide and JavaScript query contracts. The original two version tests failed on the incomplete executable and the report stayed partial. The 22 conversion-only rows are still present for mara-7j7vjx.

**Rework** This replaces the recheck and the replacement of saved evidence that the reviews above describe. Four rounds found defects mostly there. ADR-TEST-EVIDENCE already refuses the reports of an earlier run, so judging them again was the wrong premise. The `check` command, its comparison of old and new results, and `scripts/blood-saved.mjs` with its markers, locks and ownership rules are gone. To check a source again, run it again.

Each run now writes a new directory `target/blood-evidence/<time>-<uuid>/`, which gets that name only when it is whole, and prints it. A run never reads, replaces or removes anything there. `result.json` has `passed` and `complete`, and a failed run exits 1. A refused run saves nothing. A killed run can leave a directory that ends in `.partial`. Remove old directories by hand. The guards of a fresh run stay. The end of the run compares the source, the generated Blood sources and the artifacts again.

**Defects fixed** Two passed on e8fa232f. A Rust test file that no binary compiles borrowed the names of other binaries, so a full proof passed. A test must now be in the binary and module of its file. Only files of `crates/mara/tests/support/`, which suites include by path, may match any binary. An addon or browser module of other evaluated source than the rest also passed. Now all artifacts of a run need the same `evaluated` digest, and an empty one fails.

**Commands** `dev exec node scripts/blood-evidence.mjs tests test release` gives partial evidence of the workspace and both executables. Add `suite:<name>`, `--filter <expression>`, `--artifact <name>=<file>`, `--package <tarball>` or `--mara <file>` as needed. Without a part it is the full proof, which needs a clean tree and the packages, and still refuses the missing addon and browser builds.

**Proof** On a disposable copy of the branch with main 36fe36e5, `dev checks` passed 1,110 nextest and 251 Vitest cases, including all 31 evidence tests. The tests of both defects fail on e8fa232f, where a full proof with an uncompiled test file passed. On the real workspace `tests test release` passed 12 of 12 Blood cases, credited 2 of the 415 contracts and stayed partial. Both original version tests failed on the unfinished executable, and that run exited 1. The new rule for test files finds all 758 declared integration tests of `mara` in the debug build.

**Fifth review** Four runs passed or gave credit without proof. Each is reproduced in the tests of the script, which fail on the scripts of bb5acc56.

- An uncompiled test file borrowed the name of another test. A test now counts only at the file and line that the compiler recorded in the test binary. Cargo's dep-info would not do: it also lists a file that a test embeds with `include_str!`.
- A test checked the path in `MARA_BIN` and then started Cargo's `mara`. The run now builds once, removes that `mara` and starts the tests through nextest's reuse of a build. The tests that prove contracts also run on substitutes that load and answer nothing, built with rustc. One that passes there gets no credit.
- `debug-assertions = true` in the release profile left release-only tests ignored. The run now refuses a test build whose settings, as Cargo reports them, are not those of its profile. A full proof also refuses an integration test that verifies a Mara item and that no suite runs. A suite can run ignored tests with `--run-ignored only` in its `args`.
- An unrelated package passed beside a valid one. Each package must now hold an artifact.

**Open for the full proof** `reference_budgets` is the only test of REQ-TIME-BUDGETS, and every configured suite ignores it because it needs the reference host. A full proof fails until a suite runs it.

**Rejected** Searching the tests for `CARGO_BIN_EXE_mara`. The host tests use it to find the directory of the build, and a test can find the executable without it.

**Controls** With Rust's own builds in place of the artifacts, all 663 functional and 10 hosts cases passed with Cargo's `mara` removed. On the substitutes no hosts case passed, and 9 functional cases did, the same 9 that pass without any artifact. Each guard, removed alone, fails its test.

**Sixth review** Three defects reproduced at 86814991. A second `--target-dir` in the `args` of a suite made the command delete `debug/mara` of a shared target directory. A result of the release build counted for a declaration that only the debug build has and ignores. A release artifact with `--release --dev` was accepted.

The settings no longer hold arguments, so the `args` named above are gone. An artifact names its `program` or its `module`. A suite names what it `needs`, its `filter` and, for ignored tests, `ignored` with `only` or `all`. The command derives the profile from the executable, writes every argument and refuses other settings. Each report counts only at the places of the build that ran it. An executable is removed only from the directory that the run made.

**Also fixed** An alias `nextest` in Cargo's configuration replaced `cargo nextest` and could build in another directory. The run now starts `cargo-nextest` itself. A suite's name also names its report, so it can hold no path.

**Proof** The reproductions, written in the old settings, fail on the scripts of 86814991. In a disposable clone all 264 Vitest cases, `dev check`, `dev assumptions` and 137 of 137 checks of `dev verify blood` passed. `tests test release` on the real workspace passed 120 of 120 Blood cases, credited 2 of the 415 contracts and stayed partial.

**Rejected** Refusing more arguments. Each round found another one that the refusals missed. A `profile` setting for a suite, because it could only repeat or contradict the executable.

**Seventh review** Six defects reproduced at e0e75412, all from settings that the run read from outside itself. An `[env]` table or a runner of Cargo's configuration, and extra arguments, a wrapper or a default filter of nextest's, let a broken candidate pass. A compiler from an included file built release tests with debug assertions. A path of nextest's report replaced a file of the user, and so did a link in `packages/mara-browser`.

The run no longer reads such settings. `scripts/blood-cargo.mjs` starts Cargo and nextest in `/`, with the pinned toolchain, a Cargo home made for the run and a nextest configuration that it writes. That keeps the repository's rule for `library_timing`. A source with a Cargo configuration, or with a link that leads out of it, is refused. Writes of the command into its copy go through `ownFile`.

**Cost** The dependencies are compiled again in each run with a suite, because the copy of an earlier build does not fit another Cargo home. One debug build took 59 s instead of 13 s.

**Proof** The new tests fail on the scripts of e0e75412. In a disposable clone all 266 Vitest cases, `dev check` and `dev assumptions` passed. `tests test release` passed 120 of 120 Blood cases with the same artifacts and the same 415 contracts, 2 of them proven, as at e0e75412. `suite:functional --filter 'test(version)'` gave the same 10 failures of the unfinished executable at both. In a trace of that run, Cargo and nextest opened no configuration outside the run.

**Rejected** Refusing or overriding settings one by one, which failed in four rounds. Cargo's registry through a link, because Cargo would write there without the lock of its usual home.
