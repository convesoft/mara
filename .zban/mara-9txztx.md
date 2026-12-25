---
title: Run the coverage selection check only in the nightly collection
status: todo
type: task
discovered_from: mara-848c1a
created_at: 2026-12-25T10:29:53Z
---

Goal: a refresh of the coverage baseline after a merge publishes without `scripts/check-coverage-selection.sh`. The nightly collection and a collection started by hand with `full=true` keep the check.

Mara items: ADR-CI-CHECKS, ADR-NX-RUST-TASKS. The maintainer asked for this issue on 2026-12-25 after reading the recommendation below.

## Context

`.github/workflows/coverage.yml` runs the step "Check which tests the baseline selects" whenever a collection ran every test (`steps.collect.outputs.full == 'true'`): the nightly run, a run started by hand with `full=true`, a refresh in which nx-rust chose a full collection, and one after a lost baseline. `docs/distribution.mara.md` ("Continuous integration") states this rule.

The check guards the two rules in `[[workspace.metadata.affected.rule]]` of `Cargo.toml`, which select by path the tests whose work coverage cannot see. A rule that stops matching makes pull requests skip those tests with no failure elsewhere.

## Evidence

- Cost: in run 51761449781 (`main` at `d37143b`) the step took 206 s on x64 (09:33:12 to 09:36:38 UTC) and 2.7 min on arm. The engine edit with its 52 cases took 195 s of that, the two runs of `mara-in-process` 11 s. The script prints nothing while it works, so the 195 s are not split further.
- It delays publication in the window where a newer merge cancels the refresh: 51765987661 was cancelled two minutes after it started. A full refresh on a slow x64 runner takes about 18 min with the check and about 14.5 min without.
- On push the check already runs only by chance: 51764814895 and 51766240595 were diff collections and skipped it.
- What the check tests is the rules, the test names and the versions of the tools, not the content of the baseline. A second run on the same day finds something only if one of those changed.
- A failure withholds the new baseline, but pull requests read the rules from their own `Cargo.toml`, so a broken rule selects too little with the old baseline as well. What the failure gives is the red run, and the nightly run gives that within 24 hours.
- Every push to `main` runs the full suites, so a test that a pull request wrongly skipped still runs after the merge.

## Recommendation

Run the step when `env.FULL == 'true'` instead of when the collection was full. Keep the script and its list unchanged. Ruled out: removing the check, because nothing else reports a rule that no longer matches.

## Tasks

- [ ] Change the condition of the step in `.github/workflows/coverage.yml` and its comment. The path is sensitive, so the change gets `thermo-nuclear-review`.
- [ ] Check whether the output `full` of the collect step still has a reader, and remove it if not.
- [ ] Rewrite the paragraph "Before a collection of every test publishes a baseline" in `docs/distribution.mara.md`, and ADR-CI-CHECKS if it names the rule.
- [ ] Update the test in `packages/mara-npm/tests/workflow.test.ts` if it holds the condition.
- [ ] Prove on a runner: a push refresh in which nx-rust chooses a full collection publishes without the step, and a run started by hand with `full=true` runs it.

## Not in scope

- The rule for tests that end a `mara` by a signal. The maintainer said on 2026-12-25 that Ripple, the successor of cargo-affected, will collect that coverage. The rule and its part of the script's list go when it does.
- Instrumenting the Node addon or the WebAssembly module so that the rule for the host tests narrows.
- Why the engine edit takes 195 s.
