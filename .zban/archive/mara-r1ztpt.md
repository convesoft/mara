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
- The three cases with long join chains run the native program once, not twice. nextest starts `library_operations` first. `library_timing` stays last in the first Hosts job.
- Proof: `pnpm run checks:fast` exits 0 on `d8e5cca0`. The full CI run 51851170564 of that commit passed.
- Local suite, medians of five runs: 19.7 s (19.6 to 20.7) before, 14.5 s (14.3 to 15.2) after. In the CI run the longest host test took 30 s on x64, against 39 to 66 s in five runs of `main`.
- Not reached: `hosts-x64-2` took 105 s. The npm tests beside its host tests ended 19 s after them and now bound the job.

Ruled out:

- Splitting only `library_parity` and `browser_limits`. In an imitation of the two jobs on four hardware threads each, three long tests then shared the second job, or the first job became slower.
- Comparing the four hosts of `library_operations` side by side. It saved 0.8 s of 19.4 s.
