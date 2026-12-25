---
title: Split the long Hosts tests so that no single test bounds a job
status: in-progress
type: task
discovered_from: mara-f8q0w3
created_at: 2026-12-25T21:04:29Z
---

In a full CI run, `library_parity` (52 s) and `browser_limits` (50 s) bound the job `hosts-x64-2`: its five tests hold 128 s of test time, but cores stand idle while these two run alone (run 51835260500, attempt 4). Together with the Native and Release changes, shorter Hosts tests bring a full run from 145 s to about 120 s.

Implements ADR-CI-CHECKS. The tests verify REQ-NODE-LIBRARY, REQ-BROWSER-LOCAL-WORKSPACE, REQ-SAME-RESULT-ON-EVERY-HOST, REQ-EVALUATION-TIME-LIMIT, REQ-PROGRAM-FAULTS-REPORTED and REQ-WORK-FOLLOWS-CHANGE.

- [ ] Find what the two tests spend their time on
- [ ] Split them into parts that nextest runs side by side, with the same Vitest cases and every `verifies` marker on a test that verifies it
- [ ] Show how the list shares the tests between the two Hosts jobs
- [ ] Measure the tests before and after, locally and in one full run on GitHub
