---
title: Upgrade nx-rust to 1.0.0-rc.5 and let coverage select mara's tests
status: in-progress
type: task
discovered_from: mara-jc2nb8
created_at: 2026-12-24T15:54:12Z
---

Goal: Mara uses `@convesoft/nx-rust` 1.0.0-rc.5 with the options that mara-jc2nb8 asked for turned on, and the effect on affected runs through Nx is measured.

Context: rc.5 holds `executableCoverage` (convesoft/nx-rust#164), `skipDependencyCoverage` (#165), a baseline that no longer depends on `NEXTEST_TEST_THREADS` (#163) and a JUnit report per configuration of a test target (#168). With rc.4, an edit to `mara` or `mara-engine` ran every integration test of `mara` in affected mode: 691 to 701 tests in 185 to 198 s at 8 threads, against 81 to 87 s for the full suite at 32.

- [ ] Upgrade the plugin and the release-age exception
- [ ] Turn on `executableCoverage` and `skipDependencyCoverage` on `coverage-baseline`
- [ ] Collect a baseline at the default thread count and record time and memory
- [ ] Measure `nx affected -t test` for the four edits of mara-jc2nb8 against the full run
- [ ] Update AGENTS.md for whatever rc.5 changes in the reports or commands
- [ ] Record the numbers in mara-jc2nb8
