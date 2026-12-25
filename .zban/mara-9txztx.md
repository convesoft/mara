---
title: Shorten the selection check that follows a full coverage refresh
status: in-progress
type: task
discovered_from: mara-848c1a
created_at: 2026-12-25T10:29:53Z
---

Goal: `scripts/check-coverage-selection.sh` takes clearly less than the 206 s it took on x64 after the first full refresh on `main`, with the same assertions and in the same runs as today.

Mara items: ADR-CI-CHECKS, ADR-NX-RUST-TASKS. The maintainer asked for this issue on 2026-12-25.

## Context

`.github/workflows/coverage.yml` runs the step "Check which tests the baseline selects" whenever a collection ran every test (`steps.collect.outputs.full == 'true'`): the nightly run, a run started by hand with `full=true`, a refresh in which nx-rust chose a full collection, and one after a lost baseline. `docs/distribution.mara.md` ("Continuous integration") states this rule. A failure withholds the new baseline.

## Evidence

- In run 51761449781 (`main` at `d37143b`) the step took 206 s on x64 (09:33:12 to 09:36:38 UTC) and 2.7 min on arm. The engine edit with its 52 cases took 195 s of that, the two runs of `mara-in-process` 11 s. The script prints nothing while it works, so the 195 s are not split between the clone, `pnpm install`, the build of the test binaries in the clone and the tests.
- The step delays publication in the window where a newer merge cancels the refresh: 51765987661 was cancelled two minutes after it started. A full refresh on a slow x64 runner takes about 18 min with the check and about 14.5 min without.
- Not verified, a place to look first: the clone starts from a copy of `target/debug`. Since #288 the host prerequisites build no debug `mara` when the grammars are restored, so that copy may hold only the dependencies of `mara-node`, and the clone may build the test binaries of the workspace from scratch.

## Ruled out: running the check only in the nightly collection

This was the first recommendation of this issue. An independent review of pull request #297 showed that it loses protection, and the maintainer has not decided on it:

- nx-rust chooses a full collection on push when a merged file is one that coverage cannot follow, such as a manifest. The rules that the check guards are in the root `Cargo.toml`. So the check runs on push in the case where a rule may have changed, not by chance.
- The check also depends on the baseline: it requires an exact baseline that narrows the selection, compares the selected with the executed cases and tests the fallback with an incompatible baseline and with none. Without it a full refresh could publish a baseline that fails these.
- Withholding the baseline protects pull requests after a change to the root `Cargo.toml`: against the previous baseline that change widens their selection to whole suites.
- With the check only at night, a failure there would withhold only the nightly baseline. One that a push refresh published the day before would stay in use.

Also ruled out: removing the check, because nothing else reports a rule that no longer matches.

## Tasks

- [ ] Measure where the 195 s go, on a runner or with timestamps added to the script's notes, on both architectures.
- [ ] Remove the largest avoidable part without weakening an assertion. If it is the build in the clone, reuse the builds of the job.
- [ ] Prove on a runner: a full collection runs the check with the same notes as in run 51761449781 ("ran 52 cases, the 18 expected ones among them" and the `mara-in-process` line, with the counts of that day), and record the new duration here.

## Not in scope

- The rule for tests that end a `mara` by a signal, and coverage of the Node addon: see `mara-ryb5rz`.
