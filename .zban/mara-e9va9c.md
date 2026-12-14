---
title: Protect code completeness and report unread files consistently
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

Found while building code links in programs (mara-hk2arx).

`--complete <input>` adds `source_complete("<input>")` for any input the entry lists (`docs/rules/index.mara.md#inputs-a-request-supplies`). An entry whose program declares an input relation named `code` lets a request pass `--complete code`, which a program that uses code links cannot tell from Mara's own `source_complete("code")` (`docs/code.mara.md#operations-that-read-code`). With an unreadable code file, the explicit `engineering` template's `verified` gate could then fail a requirement as `not_implemented` instead of leaving it unavailable, or a project gate written the other way could pass.

Exotic: it needs a configuration that lists an input named `code`.

- [ ] Decide: refuse an input named `code` in the configuration (`invalid-relation`), or refuse `--complete code`
- [ ] Test: the request or entry is refused and names `code`

## mara-dskbzq

Resolve the difference in unread-file diagnostics between project validation and queries. Keep the lazy scan consistent when an input is unavailable.

- [ ] Remove the unreachable inline scan and share the lazy scan and sorted diagnostic deduplication between validation and queries.
- [ ] The difference in merged diagnostics between `project validate` and the query operations is intended or removed; say which in `docs/code.mara.md#operations-that-read-code`

See REQ-UNAVAILABLE-NOT-PARTIAL, REQ-EXTERNAL-RECORDS-AS-SUPPLIED, REQ-CODE-MARKER-LINKS, REQ-REPORT-EVERY-PROBLEM.
