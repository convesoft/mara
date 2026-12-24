---
title: Check browser scan freshness against the direct CLI
status: done
type: task
tags:
  - verification
created_at: 2026-12-24T21:13:06Z
closed_at: 2026-12-24T22:03:49Z
---

A browser workspace can return the same items after an ignore rule changes even though its scan hash must change. The browser fact queries in crates/mara/tests/hosts/node/browser/programs.test.ts omit scan_hash and scan_input. See the native session case in crates/mara/tests/daemon/fresh.rs.

Mara items are REQ-SCAN-HASH, REQ-SAME-RESULT-ON-EVERY-HOST and REQ-BROWSER-LOCAL-WORKSPACE.

- [x] Query both facts in one warmed Chromium workspace and compare each response to direct CLI on the same files.
- [x] Edit document contents and require the hash to stay fixed. Add an ignore pattern that matches no current document in a scanned directory. Require a changed hash and the corresponding input row.
- [x] Remove the rule and require the original hash and input set. Keep the existing host checks and confirm the Rust host test runs the new assertions.

## Summary of Changes

- Added a case to crates/mara/tests/hosts/node/browser/programs.test.ts. One Chromium workspace queries scan_hash and scan_input after each write, and every response must equal direct CLI on the same files.
- A document edit keeps the hash and inputs. A docs/.gitignore rule that matches no document changes the hash and adds one input row while the items stay the same. Removing the rule restores both.
- Linked the Rust test browser_programs to REQ-SCAN-HASH and REQ-BROWSER-LOCAL-WORKSPACE. It already verified REQ-SAME-RESULT-ON-EVERY-HOST.
- browser_programs passes with 15 Vitest cases, the new one included. With a temporary change that kept the first ignore rules a process read, the new case failed on the stale hash and the other 14 passed. The change was reverted.
- No product defect was found, so only tests changed.
