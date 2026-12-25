---
title: Report unread code files consistently in validation and queries
status: todo
type: bug
priority: deferred
tags:
  - deferred
  - backlog
related:
  - mara-dskbzq
discovered_from: mara-hk2arx
created_at: 2026-11-20T15:12:19Z
---

Goal: project validation and queries report unread code files by one stated rule. This work comes from mara-dskbzq.

Resolve the difference in unread-file diagnostics between project validation and queries. Keep the lazy scan consistent when an input is unavailable.

- [ ] Remove the unreachable inline scan and share the lazy scan and sorted diagnostic deduplication between validation and queries.
- [ ] The difference in merged diagnostics between `project validate` and the query operations is intended or removed; say which in `docs/code.mara.md#operations-that-read-code`

See REQ-UNAVAILABLE-NOT-PARTIAL, REQ-CODE-MARKER-LINKS and REQ-REPORT-EVERY-PROBLEM.

## Scope reduced on 2026-12-25

The maintainer agreed to remove the part on an external input named `code`. Commit `8d1da0fa` fixed it: the configuration refuses such an input with `invalid-relation`, and `crates/mara/tests/programs/inputs.rs` tests it.
