---
title: Shorten the setup that every CI job runs before its own work
status: done
type: task
discovered_from: mara-c9qhw0
created_at: 2026-12-25T17:29:03Z
closed_at: 2026-12-25T19:34:00Z
---

## Goal

A full CI run in at most half of the 295 s it took on 2026-12-25 before the CI changes, so in 147 s or less. Implements ADR-CI-CHECKS.

## Context

With 14 jobs (mara-c9qhw0) a full run takes 154 s (145 to 198), the median of five reruns of run 51817385871. No single job bounds it any more. On x64 the medians are Hosts 119 and 125 s, Native 123, 98, 103 and 121 s and Release 116 s. The longest job of a rerun took 137 s (median). The first job starts 6 s after the request and the last one 10 s after it (10 to 17 s). The required check ends 9 s after the last job (7 to 10 s).

So another job of one kind shortens a run by little. What every job shares is the setup before its own work. From the start of a job to the start of its own step, in seconds, median (range) of those five reruns:

| Kind | x64 | arm64 |
| --- | --- | --- |
| Hosts | 41 (35 to 52) | 32.5 (25 to 90) |
| Native | 24 (17 to 48) | 23.5 (14 to 28) |
| Release | 29 (23 to 38) | 24 (22 to 28) |

One Hosts job on x64 (attempt 4) spent 40 s there. The runner took about 2 s to start the job, and the steps took 38 s:

| Step | Seconds |
| --- | --- |
| Checkout | 2.3 |
| Restore the Rust toolchain | 4.9 |
| `pnpm/action-setup` | 5.7 |
| `actions/setup-node` | 2.3 |
| cargo-nextest and cargo-hakari | 1.1 |
| `pnpm install --frozen-lockfile` | 3.8 |
| Restore Cargo's build directories | 5.7 |
| Restore Soufflé and its WebAssembly module | 3.2 |
| Host prerequisites, with the grammars and Chromium | 8.7 |

A Native or Release job skips the last row and the WebAssembly module. After the setup a Native job built its tests for 14 to 28 s before the first one ran (run 51815485249, one run).

Not tried:

- One cache entry for pnpm, Node and `node_modules` in place of three steps.
- A container image with the toolchains, built when their pins change. A job on a GitHub runner pulls the image on every start, so measure the pull before building anything.
- Splitting Release on x64, 116 s, into lint with the WebAssembly checks and the optimized tests.

Larger runners are ruled out by mara-4kq60p.

## Tasks

- [x] Measure each idea on one job before changing all of them, with five reruns per side
- [x] Keep `.github/actions/setup` usable by the release workflow, which restores no cache

## Built

Each job starts the setup action and the restores of the Rust toolchain, Cargo's build directories and Soufflé as background steps, and one step waits for all of them. GitHub added background steps on 2026-06-25, and the three ideas above did not name them. The setup action takes pnpm from its npm package with a pinned SHA-256 in place of `pnpm/action-setup`, which installs another version first and then updates it.

## Measurements

Five reruns per side on 2026-12-25, from 19:02 to 19:32 UTC. Each pair started within two seconds, so the two runs ran beside each other. No rerun was dropped. Both sides contain #349. Wall time is from the request to the end of the required checks. Medians, with ranges in brackets.

| Seconds | `main` at `453c8ea0`, run 51833040927, attempts 2 to 6 | `798d7ed8`, run 51833052643, attempts 2 to 6 |
| --- | --- | --- |
| Wall time | 154 (146 to 160) | 145 (129 to 154) |
| Longest job | 136 (122 to 139) | 120 (112 to 121) |
| Runner time of all jobs | 1,497 (1,371 to 1,536) | 1,330 (1,315 to 1,390) |
| From the last job to the end of the required checks | 9 (8 to 20) | 16 (8 to 25) |
| Before the own step, Hosts x64 | 36.5 (26 to 43) | 23 (20 to 32) |
| Before the own step, Hosts arm64 | 32 (24 to 38) | 23.5 (20 to 54) |
| Before the own step, Native x64 | 27.5 (18 to 39) | 15 (9 to 33) |
| Before the own step, Native arm64 | 23 (16 to 29) | 12 (10 to 19) |
| Before the own step, Release x64 | 31 (22 to 37) | 17 (16 to 18) |
| Before the own step, Release arm64 | 25 (21 to 29) | 15 (12 to 17) |

The wall times in order are 146, 151, 154, 160, 154 and 145, 129, 149, 136, 154. The change was faster in four pairs by 1, 22, 5 and 24 s and equal in the fifth.

Verdict: the gain of 9 s in wall time is smaller than the spread of the reruns, 14 s and 25 s. The gain of the longest job, 16 s, is not: its two ranges do not overlap. The median is below the goal of 147 s, and three of the five reruns are. The required check, which this change does not touch, ended later after the last job than on `main`, by 7 s in the median. An x64 Native job is the longest in all five reruns, so its tests bound a run now.

The pieces, eight runners per architecture (run 51830736747, attempt 1), in seconds:

| Piece | x64 | arm64 |
| --- | --- | --- |
| `pnpm/action-setup` | 4.5 (3.8 to 5.2) | 3.5 (2.7 to 4.3) |
| pnpm from its package | 0.7 (0.6 to 0.9) | 0.5 (0.5 to 0.7) |
| pnpm with `npm install` | 1.7 (1.3 to 1.9) | 1.5 (1.0 to 1.6) |
| `pnpm install`, nothing cached | 2.4 (1.6 to 2.6) | 1.7 (1.3 to 2.7) |
| Restore of `node_modules`, 75 MB | 2.0 (1.5 to 6.7) | 2.4 (1.1 to 6.9) |
| Pull of `rust:bookworm`, 573 and 529 MB | 25.5 (19.5 to 28.6) | 20.9 (19.4 to 29.8) |

Ruled out:

- One cache entry for pnpm, Node and `node_modules`. `node_modules` restores no faster than `pnpm install` runs, and the image already holds Node. The two entries would add 149 MB to a cache that is at its limit.
- A container image. The pull takes about as long as the whole setup of a Native job. Measured with a public image of the likely size, not with one of our own.
- Splitting Release. It was the longest job in one of the five reruns of `main` and in none of this change, so a split cannot shorten a run while the Native jobs are longer. Not built, judged from the job times.

## Other checks

- A run that only validates (51832229396) and one of affected tests (51832234547) passed on the change before #349 was merged into it. Skipped background steps do not block the wait.
- The setup action called as the release calls it, with no input and no cache, passed on `ubuntu-22.04`, `ubuntu-22.04-arm` and `ubuntu-24.04` (run 51832241114). No dry run of the release workflow was made.
- Seven edits that undo part of the background steps or the toolchain input each fail `ci-jobs.test.ts`. No test covers a return to `pnpm/action-setup`.
- actionlint 1.7.12 reports six findings for `background` and `wait`, which it does not know, beside `queue` in `release.yml`.

No cache entry was added. Those of the probe are deleted.

Mara items: ADR-CI-CHECKS.

## Fix round after two reviews

The correctness review of `1ec997d6` found no defect. The code quality review found four points, fixed in `1124dfeb`. The measurements above stay as they are: they are of `798d7ed8`, and a full run does the same work since.

- One `wait-all` step replaces the list of ids. The test no longer repeats the ids. It requires that the setup action and each restore run in the background, that every background step stands above the one wait, and that no step above the wait reads an output of one. It finds a key that is the first of its step.
- The restore of the coverage baseline stood below the wait in the foreground. It now runs beside the others, so the rule needs no exception. Only runs of the scopes `affected` and `in-process` have this step, so the full run is unchanged. The effect on those runs was not timed.
- The setup action states the pnpm version beside its checksums. When `package.json` names another version, a test fails, and the step fails before the download with a message that names the file and the three values. A new version with old checksums still fails only in CI, at the checksum.
- The header of the setup action says that CI restores its caches beside it.

Proof:

- Of 21 cases against `ci-jobs.test.ts`, the 18 that break a rule fail and the 3 valid ones pass. The valid ones are the unchanged files, a new background restore above the wait and `background` as the first key of a restore above it. The 18 include both edits of the reviewer, with the new restore below the wait: above it, `wait-all` now waits for it.
- A full run of `1124dfeb` (51839290080), one of scope `validate` (51839291681) and one of scope `affected` (51839298727) passed. In the validating run the Native jobs skip every background step, and the wait succeeds.
- Steps below the wait read outputs of the background steps. In the job `release-x64` of the full run the toolchain restore reports a cache hit, and "Remove a toolchain that was not restored whole", which runs unless `cache-hit` is `true`, is skipped.
- The affected run restored the coverage baseline beside the other steps and ran the full suites, because the baseline of `main` has other manifests than this branch (#365).
- A return to `pnpm/action-setup`, which no test covered before, now fails `ci-jobs.test.ts` too.
- `pnpm run checks:fast` exits 0.
- actionlint 1.7.12 reports seven findings in `checks.yml`: `background` six times, one of them new with the baseline restore, and the step with `wait-all`, reported before for `wait`. The one for `queue` in `release.yml` is older.
- The two draft pull requests for the measurements (#373 and #374) are closed and their branches deleted. They added no cache entry.

## Review of the fix round, and the release dry run

An independent review of `f8de465a` found no defect in the workflow or the release and confirmed that the four points are closed. It restored the coverage baseline one after the other and beside the other steps against a matching local baseline, and both selected the same tests for two sample edits, 7 and 58. It named two gaps in `ci-jobs.test.ts`, both fixed in the commit after `f8de465a`:

- A step above the wait that reads an output as `steps['toolchain']` passed the test, which looked only for `steps.toolchain.`. The test now finds both spellings. Proof: the setup step with its condition on that output, written with single quotes, with double quotes and with a dot, fails one test each time.
- The stub of `curl` wrote its log to an absolute path between single quotes, so an apostrophe in `TMPDIR` broke the two tests that run the step's script. The stub writes to a relative path. Proof: the 13 tests pass with `TMPDIR` set to a directory named `it's`.

`pnpm run checks:fast` exits 0 with these two changes.

The release dry run 51840694487 passed on `e7f5dd06`, which is `f8de465a` with the version set to the unpublished 0.4.1-rc.99: Prepare, both builds, Pack dispatcher, both installation checks and Dry run succeeded, and Publish, Registry check and Tag were skipped, as a dry run skips them. In the x64 build the action installed the Rust toolchain itself, the pnpm archive matched its checksum, and pnpm reported 12.21.0. A first dry run on `f8de465a` (51840533649) stopped in Prepare because the tag `v0.4.1-rc.3` exists, before any job used the action. The branch of the dry run is deleted.

Left as it is: the tests read the workflow as text, so an edit that the rules do not name can still pass them.

## An allowlist for reads above the wait

The review of `7905eab6` found no defect in the workflow or the release, and confirmed the release dry run from its jobs. It named two more gaps in the same check of `ci-jobs.test.ts`: `steps.toolchain['outputs']` and `steps[ 'toolchain' ]` passed it, and an unmatched bracket in a comment after an id made its regular expression invalid.

Two fixes had now tried to list the spellings of a read, and each list fell short. The check no longer lists them. Above the wait, every use of the `steps` context must be `steps.<id>` of a step that ran in the foreground, which are `scope`, `job` and `cache` today. An indexed spelling fails too, and the test builds no regular expression from an id. The review of `aa1ac7bf` found three ways past this rule, which the next section closes.

Proof, with the edit as the condition of the setup step: seven reads of a background step fail one test each (`steps['toolchain']`, `steps["toolchain"]`, `steps.toolchain.`, `steps.toolchain['outputs']`, `steps[ 'toolchain' ]`, `fromJSON(toJSON(steps)).toolchain` and `steps.souffle-wasm.`). Two reads of a foreground step pass (`steps.job.outputs.hosts` and `steps.scope['outputs'].scope`), and so does a comment with a bracket after the id of a foreground or a background step.

Accepted limit: a comment at the end of a line above the wait that names `steps` in another form fails the test. A comment on a line of its own does not.

## Three ways past the allowlist, and what the check is for

The review of `aa1ac7bf` named three edits that passed the allowlist. The next commit closes each:

- `Steps.toolchain` passed, because GitHub reads the names of an expression without regard to case and the test did not. It now compares in lower case.
- An alias above the wait whose anchor stands elsewhere, with a condition that reads a background step, passed, because the test read only the text above the wait. Every alias above the wait must now have its anchor there.
- A foreground step without an id put `steps.undefined` on the allowlist, so a background step with the id `undefined` could be read. Steps without an id no longer count.

Proof, with the edit as the condition of the setup step: `Steps.toolchain`, `STEPS.Toolchain` and the five other reads of a background step from the section above fail one test each. So do an alias anchored in the job's outputs, an alias anchored below the wait and a background step with the id `undefined`. `steps.job.outputs.hosts`, `Steps.Job.outputs.hosts` and `steps.scope['outputs'].scope` pass, and so do the unedited files.

What the check is for: it catches a slip while editing, and it is no proof. The tests read the workflow as text, so an edit that the rules do not name can pass them, such as a step above the wait that reads an environment variable which a background step sets. A read that slips through does not weaken a passing run, because every step that runs a check stands below the wait. A step above it that runs or skips wrongly fails or slows a job. The pull request that adds the mistake shows it only for the steps of a full run, because a change to a workflow makes its run full. A mistake in the restore of the coverage baseline, which only runs of the scopes `affected` and `in-process` have, shows on a later pull request, whose run then executes the whole suites without a baseline (inferred from the workflow, not tested).

## Closure check of `a5a12d36`

An independent check confirmed that each of the three edits passes at `aa1ac7bf` and fails one test at `a5a12d36`, and that the 13 tests pass on the files as they are. It found no defect in the workflow, the setup action or the release. It corrected one sentence of the section above, on which pull request shows a mistake, and named one accepted limit of the alias rule: an alias above the wait fails the test when its anchor stands outside the steps, even if its text reads no step, such as `runs-on: &os` reused as `OS: *os`. Write the expression out there.
