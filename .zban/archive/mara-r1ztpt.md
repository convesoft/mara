---
title: Split the long Hosts tests so that no single test bounds a job
status: done
type: task
discovered_from: mara-f8q0w3
created_at: 2026-12-25T21:04:29Z
closed_at: 2026-12-25T21:36:48Z
---

In a full CI run, `library_parity` (52 s) and `browser_limits` (50 s) bound the job `hosts-x64-2`: its five tests hold 128 s of test time, but cores stand idle while these two run alone (run 51835260500, attempt 4). Together with the Native and Release changes, shorter Hosts tests bring a full run from 145 s to about 120 s.

Implements ADR-CI-CHECKS. The tests verify REQ-NODE-LIBRARY, REQ-BROWSER-LOCAL-WORKSPACE, REQ-SAME-RESULT-ON-EVERY-HOST, REQ-EVALUATION-TIME-LIMIT, REQ-PROGRAM-FAULTS-REPORTED and REQ-WORK-FOLLOWS-CHANGE.

- [x] Find what the two tests spend their time on
- [x] Split them into parts that nextest runs side by side, with the same Vitest cases and every `verifies` marker on a test that verifies it
- [x] Show how the list shares the tests between the two Hosts jobs
- [x] Measure the tests before and after, locally and in one full run on GitHub

## Summary of Changes

- `library_operations`, `browser_joins`, `browser_explanations` and `browser_faults` take cases from `library_parity`, `browser_limits` and `browser_programs`. The 82 Vitest cases have the same names before and after, and the set of IDs that the tests verify is the same.
- nextest starts `library_operations` first. `library_timing` stays last in the first Hosts job. The three cases with long join chains first ran the native program once, not twice. The fix round below restores the second run.
- Proof: `pnpm run checks:fast` exits 0 on `d8e5cca0`. The full CI run 51851170564 of that commit passed.
- Local suite, medians of five runs: 19.7 s (19.6 to 20.7) before, 14.5 s (14.3 to 15.2) after. In the CI run the longest host test took 30 s on x64, against 39 to 66 s in five runs of `main`.
- Not reached: `hosts-x64-2` took 105 s. The npm tests beside its host tests ended 19 s after them and now bound the job.

Ruled out:

- Splitting only `library_parity` and `browser_limits`. In an imitation of the two jobs on four hardware threads each, three long tests then shared the second job, or the first job became slower.
- Comparing the four hosts of `library_operations` side by side. It saved 0.8 s of 19.4 s.

## Fix round after the review of `fceef5f6`

An independent review confirmed 82 cases and 371 assertions before and after, the fixtures of the four new tests, the two partitions and the lists of names. It did not clear the head, for two reasons.

- Two links were missing. `browser_programs` still checks that a rule which does not compile reports `program-failed`, so it keeps `@mara verifies REQ-PROGRAM-FAULTS-REPORTED`. `browser_faults` checks proofs and their failures, so it gets `@mara verifies REQ-EXPLAIN-OUTCOMES`.
- The single native run read the rows from `mara --debug-stats`. The plain CLI then no longer ran on the long chains. The cases run `cli` and `cliStats` again, as on `main`, and `cliWithStats` is gone. The split now moves cases and changes none.

The paragraph in `docs/distribution.mara.md` said that a rename moves every later test. It moves only those between the old place and the new one.

Cost of the second run on a busy 32-thread machine, medians of five alternated runs without the Nx cache: `browser_joins` 8.6 s (7.1 to 10.6) with one run and 11.9 s (10.2 to 15.0) with two, `browser_limits` 10.1 s (9.1 to 12.6) and 11.7 s (9.7 to 15.9). The local times in the summary above are from an idle machine and from the single run.

Ruled out: keeping the single run and adding one plain run for a short program. It would show that the flag changes no output there, and nothing about the long chains.

## Second fix round, after the review of `0dd1b5ba`

The review found the first round complete and one more loss. On `main` the case over four hosts started the package's daemon, and the two cases with missing grammars ran after it in the same module. Their client of that daemon was therefore answered by it. After the split no daemon ran when they started, so the first query ran in-process (REQ-FIRST-CALL-IN-PROCESS) and a daemon that returned fallback links could pass.

Both cases now start the package's daemon themselves and require one answer of the daemon for each call of its client, and none for a call of the embedded client. `mara daemon start` does nothing when the daemon runs, so the cases no longer depend on their order.

Proof: without the start, `library_parity` fails with "implemented: the daemon's answers", 0 for 1, while the comparison of the result still passes. With it, `pnpm nx run mara:test --skip-nx-cache --test hosts` passes its 14 tests.

## Third fix round, after the review of `d8194571`

The review found the daemon fix sound and audited what each case of the three old modules left behind for the cases after it: 14 cases of `library_parity`, 10 of `browser_limits` and 15 of `browser_programs`. One more dependency was lost. On `main` the case over four hosts left its browser workspace open on the page, and the case "Workspace handles JavaScript arguments and options" then created a second one through `createWorkspace`. No other test creates a workspace beside a live one.

That case now opens a workspace of the page's harness first, lets the library create its own, and then requires that the first still lists the items of its own files, as the CLI does. Then it closes it.

Proof: without the first workspace the case fails with a `TypeError` in place of the list. With it, `pnpm nx run mara:test --skip-nx-cache --test hosts` passes its 14 tests. No edit of the product was tried, so the proof is of the case's setup and not of a regression it would catch.

The premise that failed twice: a split that moves cases unchanged keeps what they prove. It does not when a case relied on what an earlier case left behind, a running daemon or an open workspace. The audit above is the direct test of that premise for all three modules.
