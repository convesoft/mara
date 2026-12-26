---
title: Report the failed reads and malformed replies that the fix, template and programs test helpers hide
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-26T07:58:10Z
---

Helpers of three `mara` test suites make up an answer when a read fails or a reply is malformed. The test then passes on an empty value, or waits 120 seconds and names another cause. The slop audit found six places.

- [ ] `fix.rs`: the tree snapshot requires every file to be read (`mara-tests-18/f1`).
- [ ] `fix.rs`: the pause loop retries only while `paused` does not exist and reports any other read error at once (`mara-tests-18/f9`).
- [ ] `template/changes/scan.rs`: `append` keeps what the file holds, also when it is not UTF-8, and names the path when it fails (`mara-tests-40/f1`).
- [ ] `template/main.rs`: a reply that is not JSON fails, and `validate` requires the array of diagnostics (`mara-tests-41/f4`).
- [ ] `programs/main.rs`: a reply that is not JSON fails, and `diagnostics` requires the array (`mara-tests-29/f5`).
- [ ] `programs/main.rs`: the snapshot of the sandbox requires every file to be read (`mara-tests-29/f6`).

Only test code changes. The behavior of `mara` stays the same and no Mara item changes.
