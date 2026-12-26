---
title: Run the grammar catalog check of a release beside its builds
status: done
type: task
created_at: 2026-12-26T10:55:26Z
closed_at: 2026-12-26T11:26:39Z
---

## Goal

Shorten a release by about three minutes. The grammar catalog check runs as the last step of the Dry run job, after every build and both installation checks, although it needs nothing from them.

## Context

The dry run 51840694487 of 2026-12-25 took 902 s. Its longest path is Prepare (23 s), Build on x64 (559 s), Verify install on x64 (79 s) and Dry run (220 s). The grammar catalog check takes 179 s of the Dry run job. 161 s of that compile the `code` test binary in the release profile from scratch, and the test takes 16.5 s.

As a job of its own that starts after Prepare, the check ends long before Verify install. Dry run then needs it beside Verify install, so that Dry run still cannot pass without it and `release-find-dry-run.sh` and the condition of Publish stay as they are.

Touches ADR-DISPATCHED-RELEASE, which this change keeps: a full run passes its own Dry run job before Publish.

Ruled out before building:

- Soufflé beside the Rust build inside the Build job. The release profile has no LTO and 16 codegen units, so the Rust build uses all four cores, and the jobs of CI showed that a rearrangement inside a job that is bound by the CPU moves time without removing it (mara-f8q0w3).
- Caches for the release. It builds every package from source by design.
- The check as a step of Pack dispatcher or of a Build job. It needs no new job, but it puts the check into a job with another purpose and leaves the Dry run job as the only place a reader looks for it.

## Tasks

- [x] Move the check into a job that starts after Prepare, and let Dry run need it
- [x] Keep the tests of the workflow true for the new order: the whole step, no bypass, and Publish off when the check failed
- [x] Measure a dry run of the branch against the dry runs of `main`

## Review of `21ea5a88`

An independent thermo-nuclear review cleared the head. It found no way to publish without the check: a failed, cancelled or skipped Grammar catalog job leaves Dry run skipped, a rerun keeps that, and `release-find-dry-run.sh` takes only a run whose Dry run passed. The checkout of default depth is enough, because the test reads the embedded catalog and fetches pinned files.

One gap in the tests, closed in the next commit: the test of what Dry run waits for ran only with `dryRun: true`. A condition on Dry run that asks for the check only in a dry run passed all tests and would let a live run publish after a failed check. The test now runs with both values, and that edit fails it.

Proof: `python3 mutate-release.py` applies eight edits to the workflow one at a time, and each fails a workflow test. The eighth is the one of the review. `pnpm run checks:fast` exits 0.

## Review of `ba9bc8b0`

An independent thermo-nuclear review cleared the workflow again and confirmed that the fix catches the edit of the first review, also for Verify install. It named three more edits that passed every workflow test. All three are gaps of the test model that `main` has too, and the next commit closes them:

- A condition on the line below `if:` was read as no condition. The model now fails on a condition in a form it cannot read.
- A condition that reads `inputs.dist_tag` saw an undefined value. The model now fails on any value of `github`, `inputs` or `needs` that the test does not set.
- The Publish cases gave every job before Publish the same result, so Publish could wait for Verify install in place of Dry run. The cases now set the jobs before Dry run apart from it, and one more case has a failed Grammar catalog with a skipped Dry run.

Proof: the mutation script now applies eleven edits, the three of this review among them, and each fails a workflow test. The unedited workflow passes. `pnpm run checks:fast` exits 0, with 255 Vitest cases.

## Review of `b4ea2239`

An independent thermo-nuclear review cleared the workflow a third time and confirmed that the three edits of the second review now fail. It found no harmless edit that the stricter model rejects. Two more edits passed the tests, and the next commit closes both:

- The case of a failed Build gave Verify install the result `failure`, where GitHub skips it. That weakened a case of `main`: Publish could take a skipped Verify install for a found dry run. The case now sets Build failed and Verify install skipped.
- A condition that goes on in a deeper line after `if:` was read up to the end of its first line. `main` has that gap too, and the new job makes it matter for Dry run. The model now fails on such a condition.

## Measurement

Four dry runs on 2026-12-26, started within five seconds at 11:02 UTC, on throwaway refs that add only the unpublished version `0.4.1-rc.99` (deleted after the runs). Seconds.

| Run | Side | Start to end of Dry run | Build x64 | End of Verify install to end of Dry run | Dry run job | Grammar catalog job |
| --- | --- | --- | --- | --- | --- | --- |
| 51938347733 | `main` at `49b46e88` | 835 | 452 | 275 | 273 | within Dry run |
| 51938353831 | `main` at `49b46e88` | 718 | 329 | 207 | 205 | within Dry run |
| 51938344824 | `21ea5a88` | 628 | 457 | 51 | 49 | 258, ends 287 before Verify install |
| 51938350863 | `21ea5a88` | 616 | 473 | 36 | 35 | 254, ends 299 before Verify install |

Verdict: a release is shorter by the time of the check, 776.5 s to 622 s in the means (20%). The x64 build differs between runners, so the time after Verify install is the steadier measure: 207 to 275 s on `main`, with 223, 232 and 252 s in the three dry runs of 2026-12-25, against 36 and 51 s. All four runs passed every job through Dry run and skipped Publish, Registry check and Tag.

Four earlier dispatches failed in Prepare, because npm has the version of `main`. They are deleted, so that no failed check stays on the commit of `main`.

## Summary of Changes

- `.github/workflows/release.yml`: the job Grammar catalog holds the check and starts after Prepare. Dry run needs it beside Verify install.
- `packages/mara-npm/tests/workflow.test.ts`: the tests hold the new order in a dry run and in a live run. The model fails on a condition it cannot read whole and on a value the test does not set. One test pins that Publish waits for Prepare and Dry run alone, and the Publish cases are those of `main`.
- `docs/distribution.mara.md`, the comment in `crates/mara/tests/code/add.rs` and the test counts in `AGENTS.md` follow.

Proof: a script applies fifteen edits to the workflow one at a time, the eight of the four reviews among them, and each fails a workflow test, while the unedited workflow passes. `pnpm run checks:fast` exits 0 with 1,095 nextest and 255 Vitest cases. ADR-DISPATCHED-RELEASE holds unchanged.

## Review of `ff8cc626`

An independent thermo-nuclear review cleared the workflow a fourth time and confirmed the two fixes. It blocked the merge on one regression of the tests: the case of a failed Build now gave Pack dispatcher the result `success`, so no Publish case had a failed Pack dispatcher, and Publish could run unless Pack dispatcher passed. `main` rejects that edit.

Cause: the Publish cases were rebuilt twice in this pull request to set the jobs before Dry run apart, and each version lost a case of `main`. The next commit takes them back to those of `main` and adds one test that Publish waits for Prepare and Dry run alone. With that, the condition of Publish can read no other job, so the cases need not vary the others.

The same commit closes a gap that `main` has too: a folded condition that goes on after a blank line was read up to that line.

Ruled out: Publish cases that give each earlier job its own result. They restate the graph of the jobs by hand, and two reviews each found a state they got wrong.
