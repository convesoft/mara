---
title: Report the ordinary Soufflé relation width limit consistently across hosts
status: in-progress
type: bug
discovered_from: mara-8bwjy2
created_at: 2026-12-14T12:57:12Z
---

At 4a0dcdf a gate condition with a Mid followed by 21 number columns returns a failed outcome with its row. Adding a 22nd number column gives unavailable and a program-fault containing a C++ assertion and the native build path. The Chromium build prints different text. PR #107 handles provenance only, where metadata reduces the available width.

- [ ] Reproduce the 22 and 23 column boundary with the pinned CLI and browser. Give the same actionable diagnostic on ordinary evaluation under REQ-PROGRAM-FAULTS-REPORTED and REQ-SAME-RESULT-ON-EVERY-HOST, without exposing build paths.
- [ ] Preserve the distinct provenance diagnostic, unrelated errors, work counts and unavailable outcome on runtime faults.
