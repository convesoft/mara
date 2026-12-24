---
title: Check browser scan freshness against the direct CLI
status: in-progress
type: task
tags:
  - verification
created_at: 2026-12-24T21:13:06Z
---

A browser workspace can return the same items after an ignore rule changes even though its scan hash must change. The browser fact queries in crates/mara/tests/hosts/node/browser/programs.test.ts omit scan_hash and scan_input. See the native session case in crates/mara/tests/daemon/fresh.rs.

Mara items are REQ-SCAN-HASH, REQ-SAME-RESULT-ON-EVERY-HOST and REQ-BROWSER-LOCAL-WORKSPACE.

- [ ] Query both facts in one warmed Chromium workspace and compare each response to direct CLI on the same files.
- [ ] Edit document contents and require the hash to stay fixed. Add an ignore pattern that matches no current document in a scanned directory. Require a changed hash and the corresponding input row.
- [ ] Remove the rule and require the original hash and input set. Keep the existing host checks and confirm the Rust host test runs the new assertions.
