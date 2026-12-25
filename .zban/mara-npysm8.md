---
title: Share three small helpers between the suites of mara
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-25T19:12:25Z
---

Goal: three small helpers that several suites of `mara` each wrote for themselves exist once, and the suites test exactly what they test today.

This is unit `X09` of the cross-area merges of the slop audit. ADR-TEST-SUPPORT-MODULES says where the shared code lives and how a suite includes it.

- [ ] `mara-tests-27/f2`: `mcp` and `prime` check the full guide with `support/guide.rs`. The two copies were identical.
- [ ] `mara-tests-32/f10`: `reads` and `validation` walk a project with `support/entries.rs`. The copies differed. The one of `validation` wins, because it tells a directory from an empty file and reads every entry that is not a directory. The one of `reads` recorded no bytes for both a directory and an entry that is neither a file nor a directory.
- [ ] `mara-tests-35/f2`: `results` and `template` read a report fixture with `report_fixture` in `support/reporters.rs`. The copies differed only in the panic message. The one that names the path wins.
- [ ] Each changed suite runs the same tests by name as before, and a broken check in each shared helper fails a named test.

Known bug left as it is: `reads/unchanged.rs` takes its first snapshot after a first read has already run (`mara-tests-32/b3` of the audit).
