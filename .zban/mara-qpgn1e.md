---
title: Report a fault when Mara cannot read what Soufflé printed
status: in-progress
type: bug
tags:
  - slop-audit
created_at: 2026-12-26T08:27:14Z
---

When Mara cannot read what Soufflé printed, an evaluation goes on with empty or partial text. A warning that Soufflé printed there is a fault of the program, so such an evaluation can pass. Report the failed read as a fault. In the sandbox tests, a helper whose own setup fails counts as a child that the sandbox stopped. Make the tests fail there.

This is the unit `fix-rules-streams` of the cleanup audit, with the findings `mara-src-17/f6`, `mara-src-18/f9` and `mara-src-20/f6`.

The fix implements REQ-UNAVAILABLE-NOT-PARTIAL and REQ-PROGRAM-FAULTS-REPORTED, and REQ-EXPLAIN-OUTCOMES for a run that had already answered. The fault is the existing fault of the host, reported as `program-fault`.

- [ ] Report an unreadable stream file as a fault of the host in both kinds of run. Keep the 64 KiB cap, and keep reading a file that was never created as empty.
- [ ] Decide the read error of the console's standard output in `explain.rs`.
- [ ] Make the sandbox tests reject a helper whose setup failed.
- [ ] Compare rows, proofs and exit statuses with `main`.
