---
title: Shorten the selection check that follows a full coverage refresh
status: done
type: task
blocked_by:
  - mara-2j398s
discovered_from: mara-848c1a
created_at: 2026-12-25T10:29:53Z
closed_at: 2026-12-25T12:01:08Z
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

- [x] Measure where the 195 s go, on a runner or with timestamps added to the script's notes, on both architectures.
- [x] Remove the largest avoidable part without weakening an assertion. None was found: see the measurements and `mara-2j398s`.
- [x] Prove on a runner: a full collection runs the check with the same notes as in run 51761449781 ("ran 52 cases, the 18 expected ones among them" and the `mara-in-process` line, with the counts of that day), and record the new duration here.

## Not in scope

- The rule for tests that end a `mara` by a signal, and coverage of the Node addon: see `mara-ryb5rz`.

## Measurements

The goal is not met: the check has no large avoidable part, and the 206 s were mostly a slow runner. The script now notes how long each step takes, and nothing else changed. Whether the issue closes on that was the maintainer's decision in `mara-2j398s`.

Measured on two full collections started by hand on the branch, one run per architecture each:

| Step | x64, run 51775300298 | arm | x64, run 51777064252 | arm |
| --- | --- | --- | --- | --- |
| Clone and `pnpm install` | 1 s | 2 s | 1 s | 2 s |
| cargo-affected's report, which builds the test binaries | 16 s | 33 s | 20 s | 38 s |
| Affected run | 90 s | 113 s | 98 s | 118 s |
| of that: release build of the WebAssembly module | 21 s | 23 s | 20 s | 21 s |
| of that: the 49 selected tests | 60 s | 74 s | 68 s | 79 s |
| The two runs of `mara-in-process` | 6 s | 9 s | 7 s | 9 s |
| Whole check | 113 s | 157 s | 126 s | 168 s |

- The limiter is the run of the selected tests, 53 to 54 % of the check on x64. The check asserts which tests run, so that part stays.
- The x64 runners of these runs collected the 1,013 tests in 340 s and 376 s. The runner of run 51761449781, where the check took 206 s, needed 677 s for 1,016. So the difference to 206 s is the runner, not the check.
- Both runs printed the same notes as run 51761449781: "ran 52 cases, the 18 expected ones among them" and "the 51 cases of mara-in-process ran".

Proof: `gh workflow run coverage.yml --ref perf/mara-9txztx-selection-check -f full=true`, runs 51775300298 and 51777064252, both green on both architectures. Locally `pnpm run checks:fast`.

Tried and ruled out:

- The lead in this issue, that the clone builds the test binaries from scratch since #288: that build is the 16 to 38 s of cargo-affected's report, and the test profile is then fresh in 0.06 s.
- Starting the clone with a copy of `target/wasm32-unknown-unknown` as well, to reuse the release builds of the module's dependencies (commit `e25ae213`, reverted): the release build took 20 s and 21 s with the copy against 21 s and 23 s without. Whether Cargo rebuilt the dependencies anyway or the three crates that depend on the edited file take that long on four cores was not examined, since at most those seconds are at stake.
- Not tried: running fewer of the selected tests, which would weaken the assertion.

Mara items: ADR-CI-CHECKS, ADR-NX-RUST-TASKS, unchanged.

## Summary of Changes

Closed without a shorter check, on the maintainer's decision of 2026-12-25 in `mara-2j398s`. What landed is the timing notes of `scripts/check-coverage-selection.sh` (pull request #302), which split the check's time in every later run. The check runs where it ran and asserts what it asserted.

Proof, verdict and what was ruled out are under "Measurements" above: runs 51775300298 and 51777064252, green on both architectures, and `pnpm run checks:fast`.
