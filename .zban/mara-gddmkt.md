---
title: Daemon and performance tests of work counts fail now and then on a busy machine
status: todo
type: bug
tags:
  - daemon
  - slop-audit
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

## Four more tests of the same kind

Seen on 2026-12-25 and 2026-12-26 on code that did not change, each once, on busy machines. The last two failed at a load average between 37 and 85 on 32 threads, and then passed 5 of 5 runs alone.

| Test | What it counted |
| --- | --- |
| `daemon` `warm::no_derivation_runs_between_a_writes_first_rename_and_its_hand_over` (`crates/mara/tests/daemon/warm.rs:120`) | Another number of file reads than expected |
| `performance` `warm::an_added_removed_or_renamed_document_is_parsed_only_when_its_contents_are_new` (`crates/mara/tests/performance/warm.rs:356`) | 2 parses, 1 expected |
| `performance` `warm::an_edited_document_is_read_by_the_request_and_by_a_derivation_before_it` (`warm.rs:317`) | One read or parse too many |
| `performance` `warm_code::a_document_edited_then_relation_list_scans_no_code` (`crates/mara/tests/performance/warm_code.rs:106`) | One read or parse too many |

Look for one cause first. Two leads from reading the code, neither proven:

- The tests edit with `fs::write`, which empties the file and then fills it. The watcher derives 50 ms after the last change. A test that is stopped between the two steps for that long lets a derivation read an unfinished file, and the finished one is read again.
- `Case::of` in `crates/mara/tests/support/derived.rs` judges only the first derivation before a request. The test of added, removed and renamed documents does not use it at all.

`code_add::no_other_operation_connects_to_another_machine` also logs other counts beside other tests than alone, but it checks none. `hosts browser_work_counters` has no watcher and is tracked in mara-tr2xrv.

- [ ] Each of the four tests gives the same result under a controlled delay, and no expected count gets looser
