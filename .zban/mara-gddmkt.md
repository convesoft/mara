---
title: The daemon test of file reads after a write fails now and then on a busy machine
status: todo
type: bug
tags:
  - daemon
discovered_from: mara-vtprgq
created_at: 2026-12-25T10:41:38Z
---

Goal: `warm::a_write_reads_no_other_input_again_after_its_renames` gives the same result however busy the machine is, or shows a real extra read of the daemon.

Context: it failed once on 2026-12-25 in `pnpm run checks:fast` on the branch of mara-vtprgq, which changes no daemon code. Several worktrees built at the same time, and the load average was 58 on 32 threads.
- `crates/mara/tests/daemon/warm.rs` near 99: `file_reads of the write after the watcher` was 5, and 2 was expected. The counts were `check_steps` 0, `code_scans` 0, `hashes` 6, `parses` 1, `program_runs` 0 and `snapshot_builds` 1.
- It then passed 15 of 15 runs alone with `--stress-count 15`, and passed in the next full run.
- Not proven: that the load is the cause. The counts also fit a write that handled its files in more than one step.

- [ ] Reproduce the failure under a controlled delay, not with a busy machine
- [ ] Say whether the test or the daemon is at fault, and fix that one
- [ ] No count of the test gets looser

Relates to mara-8hw038, which added the test, and REQ-WORK-FOLLOWS-CHANGE.
