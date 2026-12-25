---
title: A hosts test fails when Vitest's watchdog outlives its run
status: in-progress
type: bug
priority: low
discovered_from: mara-xfx1cp
created_at: 2026-12-25T15:09:25Z
---

## Goal

A hosts test passes when its Vitest run passed and left only a process that ends by itself.

## Context

In [attempt 2 of run 51794411759](https://github.com/convesoft/mara/actions/runs/51794411759/attempts/2) on arm64, `mara::hosts browser_unavailable` failed although its 10 Vitest cases passed. The check at `crates/mara/tests/hosts/node.rs:139` found a process named `vitest-watchdog` that still named the test's directory right after `vitest run` returned.

The test verifies REQ-UNAVAILABLE-NOT-PARTIAL. No file of the repository names that process, so Vitest 5.1.2 or one of its dependencies starts it (inferred). Seen once. None of the 15 failed CI runs of the 30 days to 2026-12-25 shows it.

Found while measuring mara-xfx1cp. The run was a measurement of a layout that was not kept, and the failure does not depend on the layout: the test ran alone in its process.

## Tasks

- [ ] Decide whether the check waits for that process to end or leaves it out by name
- [ ] Show with a repeated run that the check no longer fails on it
