---
title: Run each performance test in one build on a full CI run
status: cancelled
type: task
discovered_from: mara-xfx1cp
created_at: 2026-12-25T15:09:34Z
closed_at: 2026-12-26T10:52:48Z
---

## Goal

Shorten the Native shards of a full CI run by not running the same performance tests in two builds.

## Context

A full run executes 28 tests of the binary `mara::performance` twice on each architecture. The Native shards run them from the debug build and the Release job from the optimized build. In run 51796162084 they took 181 s of the 1,255 s of test time of the three x64 shards. None of the 28 has an expectation that depends on the build.

The maintainer approved on 2026-12-25 that a full run executes them once, in the optimized build. A test that only the debug build has stays in the debug run.

Deferred until 2026-12-25, because the change shortened no run while Hosts was the slowest job of each architecture. The maintainer asked on that day to start it. The reason no longer holds since `2a419e92` (mara-c9qhw0):

- A full run has 14 jobs. The Native jobs 1 and 4 are among the slowest on x64, with medians of 123 s and 121 s in five reruns of run 51817385871.
- In run 51815485249 the binary `mara::performance` took 162 s of the 398 s of test time of `native-x64-1`, and 109 s of the 340 s of `native-x64-4`. The three longest tests are `work_counters::cold_counts` (40 s), `work_counters::hub_counts` (39 s) and `work_counters::moved_hub_fix_counts` (33 s).

Touches ADR-CI-CHECKS and ADR-COUNTERS-GATE-PULL-REQUESTS.

## Tried and ruled out

The branch `ci/performance-tests-once` (head `70870541`, not merged) excludes from the Native shards every module of the binary except `warm` and `warm_code`, which exist only in debug builds. With that filter a full run executes 1,070 tests, each in one job, against 1,069 with 28 of them twice before. An independent review confirmed the counts.

The branch guards the filter with a test that reads the Rust sources as text. Two reviews each found edits that pass that test and take tests out of every job:

- `#[path = "warm_code.rs"] mod code_warm;`, and a `cfg_attr` with a longer condition that ignores a test in the optimized build. Both fixed on the branch.
- `#![cfg(debug_assertions)]` inside an inline `mod tests`, and a comment after `#[test]` before a `cfg_attr(not(debug_assertions), ignore)`. Both still pass.

So a check that reads the sources is ruled out. Also ruled out:

- A nextest profile for the shards. It would restate the complement of `ci-functional`, which could then lose a new binary.
- Comparing the two builds in one job. No job builds both, and a second build of the dependencies takes minutes.
- `checks.yml` as an Nx input of `mara:test`, which the branch adds for its guard. After any workflow edit, `test:affected` selects all of `mara`'s tests until the coverage baseline is refreshed.

## Tasks

- [x] Let the Native and Release jobs each report the tests that their build has and that they run, and let the required check compare the two
- [x] Show that each of the four edits above fails that comparison
- [x] Measure the Native shards on five full runs per side

## Built

On a full run the Native jobs run only the modules `warm` and `warm_code` of `mara::performance`. Each Native and Release job lists its tests after the run, with the arguments of the run, and passes a report on as a job output:

`{"runs": [...], "leaves": [...], "ignored": [...]}`

Each required check compares the reports with `.github/scripts/performance-tests.mjs compare`. It fails unless exactly one job runs each test, and when a report is missing or empty, or the jobs state no common scope. Exempt are tests that every build ignores and the `_growth_per_doubling` tests that the Release job leaves out for the nightly run. On a run that is not full it compares only the scopes.

## Proof

- `cargo nextest list` with the commands of the workflow, x64. Before: Hosts 5 and 5, Native 265, 285, 253 and 253, Release 31, with 28 tests in two jobs. After: Native 259, 279, 247 and 243, the others unchanged, no test in two jobs. Both layouts hold the same 1,069 tests.
- The four edits, each built in both profiles in a disposable worktree and passed through the real `report` and `compare`. The unedited build exits 0. Each edit exits 1 and names the lost tests: 9 of `code_warm` for the `#[path]` module, `cold_counts` for the longer `cfg_attr`, 2 of `corpus::tests` for the inner `#![cfg(debug_assertions)]`, and `hub_counts` for the comment before the `cfg_attr`.
- On GitHub at `1a4c1813`: the full run 51832800856 passes, and its x64 Native and Release jobs ran 259, 279, 247, 243 and 31 tests, as listed. In run 51832773926, with the fourth edit, all 14 jobs pass and both required checks fail with "work_counters::hub_counts runs in no job". Run 51832780339 (scope `validate`) and run 51832777229 (scope `suites`, with the Release tests) pass.
- `pnpm run checks:fast` exits 0 at `1a4c1813`. actionlint reports only the known `queue` key in `release.yml`.

The pull requests 355, 356 and 357 of the three measurement runs are closed and their branches deleted.

## Ruled out while building

- Artifacts for the reports. Job outputs carry them without an upload or a download, and a full run needs about 22 KB for each architecture.
- Taking a missing report as a run that is not full. Each job states its scope instead, so that a job which lost its report fails the check.

## Measurements

Five reruns per side on 2026-12-25, from 19:23 to 19:53 UTC, alternated one at a time. No rerun was dropped. Both sides merge `main` at `44758743`. The baseline is that commit with a change that makes its run full (pull request 366, closed). Wall time is from the request to the end of the required checks. Medians, with ranges in brackets.

| Seconds | `main`, run 51835260500, attempts 2 to 6 | `3c954f86`, run 51835265867, attempts 2 to 6 |
| --- | --- | --- |
| Wall time | 157 (149 to 161) | 157 (152 to 188) |
| Longest job | 139 (132 to 141) | 135 (134 to 169) |
| Runner time of all jobs | 1,492 (1,457 to 1,541) | 1,425 (1,396 to 1,460) |
| `native-x64-1` | 132 (128 to 136) | 104 (99 to 120) |
| `native-x64-4` | 125 (84 to 141) | 91 (77 to 109) |
| `hosts-x64-2` | 124 (111 to 141) | 134 (123 to 135) |
| From the last job to the end of the required checks | 8 (8 to 11) | 12 (10 to 14) |
| One required check job, from start to end | 2.5 | 5 |

The wall times in order are 149, 158, 155, 161, 157 and 188, 175, 152, 156, 157.

Verdict: no gain in wall time. The Native jobs are shorter, the longest of them by 28 s, and its two ranges do not overlap. A Hosts job then ends last, on x64 in four of the five reruns and on arm64 in one, and this change does not touch Hosts. On `main` a Native job on x64 ended last in three reruns and a Hosts job on x64 in two. The comparison adds about 2.5 s to each required check, a sparse checkout and one Node process. Runner time falls by 67 s, or 4.5%.

So the change shortens a run only once the Hosts jobs are shorter than the Native jobs. With the shorter setup of mara-56m1gg a Native job on x64 ended last in all five reruns, by 3 to 26 s over the next kind of job, 8 s in the median. That margin less the 2.5 s of the comparison is what this change can then gain (inferred, not measured together).

## Fix round after the reviews of `3c954f86`

Two independent reviews cleared that head. The code quality review named three points, all fixed in `108e1428`:

- The comparison took the suite of a job from its name, so a renamed Native job dropped out of it. `checks.yml` now passes the suite on as an output, and a job of no known suite fails the check.
- The Release job listed its tests on every run. It now reports only on a full run.
- ADR-CI-CHECKS, `docs/distribution.mara.md` and the header of `ci-jobs.test.ts` said that Native runs every other test of the debug build. They now name the performance tests that Release runs.

Proof: the four workflow test files pass, 31 tests. Seven edits that undo one part each fail one test: the name deciding again, an unknown suite passing, the output missing, the output read from a job output that does not exist, Release reporting always, Release reporting on other runs, and `SCOPE` read from another output. `pnpm run checks:fast` exits 0 at `108e1428`.

## Review of the fix round, and the merge of `main`

An independent review of `8b3436af` found no defect in the workflow or the script. It rebuilt both profiles, confirmed the same 1,069 tests, 28 fewer debug runs and no test in two jobs, and confirmed the measurements from the ten reruns. It named two gaps in the tests, both closed in the commit after the merge of `main`:

- Renaming the workflow output `suite` passed the tests and would fail both required checks. `ci-jobs.test.ts` now pins the key with its value.
- A comparison that skipped a job without a report passed the tests, because each such case failed for another reason. `performance-tests.test.ts` now requires the reason of each failure: no report, an empty report, a report without its lists and one that is no JSON.

Proof: the output renamed to `group` fails one test, and a script that skips a job without a report fails one test. The 46 tests of the four workflow files pass unedited.

`main` is merged in for #360, which moved the setup of each job into background steps. The merge had no conflict.

Next: before #360 this change shortened no run, because a Hosts job ended last. With #360 a Native job on x64 ended last in all five measured reruns, so this change may now gain up to that margin, 8 s in the median, less the 2.5 s of the comparison (inferred, not measured). Shorter Hosts jobs would add to that. The split of the two long Hosts tests follows in its own issue, and the two are measured together against `main`.

## Review of the merge and of the two test fixes

An independent review of `b3e5bb9c` found no defect that the merge with #360 brought, and none in the workflow, the script or the required checks. The Native and Release steps have their tools below the wait, the three job outputs remain, and both sets of workflow tests hold. It confirmed that each of the two edits passed the 46 tests before the fix and fails one after it. It corrected the sentence above on what this change needs, and named two assertions that fail on a harmless edit: a description folded with `>-`, and a reworded diagnostic. Both are accepted, since the tests pin the text of the workflow and of the messages.

## Measurement after #360, alone and with the split Hosts tests

All on 2026-12-25, reruns of full runs of pull requests that merge the same commit of `main`. Medians in seconds, with ranges.

First series, 21:44 to 22:11 UTC, `main` at `414fced3`, five reruns per side:

| | `main` (#394) | This change | Split Hosts tests (#393) | Both (#395) |
| --- | --- | --- | --- | --- |
| Wall time | 154 (127 to 155) | 138 (129 to 153) | 141 (128 to 146) | 132 (123 to 148) |
| End of the last Native job on x64 | 122 (112 to 136) | 108 (94 to 109) | 133 (99 to 134) | 110 (96 to 116) |
| End of the last Hosts job on x64 | 142 (116 to 146) | 125 (99 to 141) | 121 (97 to 137) | 112 (79 to 124) |
| Runner time | 1,345 | 1,256 | 1,299 | 1,219 |

Second series, 22:21 to 23:06 UTC, `main` at `4895a02a`, ten reruns per side as simultaneous pairs, the candidate with this change and #393 after its fix rounds:

| | `main` (#394) | Both (#395) |
| --- | --- | --- |
| Wall time | 143.5 (127 to 154) | 149 (127 to 156) |
| End of the last Native job on x64 | 129.5 (114 to 137) | 105 (95 to 114) |
| End of the last Hosts job on x64 | 116.5 (89 to 146) | 135 (106 to 145) |
| End of the last Release job on x64 | 111 (82 to 133) | 104.5 (86 to 120) |
| Runner time | 1,330.5 (1,278 to 1,421) | 1,244 (1,228 to 1,321) |

What holds in both series: the Native jobs on x64 end 14 to 25 s earlier with this change, and a run uses about 6.5% less runner time. What does not hold: a shorter run. In the first series this change does not touch a Hosts job, yet its Hosts jobs ended 17 s earlier than those of `main`. The x64 runners differ in speed by a factor of two, which the builds of `hosts-x64-2` show with 11 to 30 s for the same work. Five reruns do not average that out. In the second series a Hosts job ended last in eight of ten reruns of the candidate.

So this change shortens a run only when no Hosts job ends after the Native jobs. The npm tests bound the last Hosts job, and `tests/pack.test.ts` bounds the npm tests with 35.5 s of 36.9 s. A follow-up splits that file, and the three changes are measured together.

Ruled out as a claim: the 154 s against 132 s of the first series. It was the draw of the runners.

## Reasons for Cancelling

The maintainer decided on 2026-12-26 to keep the CI layout of `main`, which runs a full run in 143.5 s against 295 s on the morning of 2026-12-25. This change shortens no run and takes debug assertions from 28 tests in CI. Pull request 358 is closed without merging. Its head is `0c40dd4b`.

Two more changes built on it are closed with it, and their issues exist only on their branches:

- Pull request 393 split the long Hosts tests into 14 (mara-r1ztpt). At equal runner speed the host tests of the last Hosts job on x64 fall from 57 to 75 s to 46 to 56 s. The job does not get shorter, because the npm tests beside them then end 11 to 18 s after the host tests.
- Pull request 411 split `tests/pack.test.ts` into four files (mara-ptk8fn). The sentence above that this file bounds the npm tests was wrong. The suite is bound by the CPU. Its files take 132 to 188 s in sum with three workers. With four CPUs and three workers the suite takes 14.7 s after the split against 14.2 s before it. It is shorter only on a machine with many threads, 6.5 s against 11.3 s on 32.

What the three have in common, and what a later attempt should not assume: that the longest job has idle cores which a rearrangement inside the job can use. The test phases use all four cores. Only less work in a job shortens it, so more jobs or fewer tests.

Not built, with the reason:

- A third Hosts job per architecture and a split of `browser_joins`, on top of this change and 393. Inferred 120 to 130 s for a run. It needs 16 test jobs in place of 14, so three concurrent runs fit the 60 jobs of the plan in place of four. The gain is as large as the spread between identical runs of `main`, 127 to 154 s.
- The npm tests before the builds of the last Hosts job, or on one architecture only. The first moves about 16 s inside a job that `browser_joins` then bounds. The second gives up coverage.

For any later comparison: identical x64 jobs differ in speed by a factor of two between runners. Five reruns per side gave 154 s against 132 s for a change that ten simultaneous reruns per side put at 143.5 s against 149 s. Use at least ten simultaneous pairs.
