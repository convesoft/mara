---
title: Refuse Apex, Go and Vitest reports with a malformed field
status: in-progress
type: bug
tags:
  - slop-audit
created_at: 2026-12-25T22:18:35Z
---

`mara results read` turns a field of the wrong type or shape into a default and prints rows that look valid. It must refuse the report with `invalid-report`, as REQ-READ-TEST-REPORT says: "If a report […] cannot be read, is malformed or lacks a required value, the operation fails and prints no rows."

Implements REQ-READ-TEST-REPORT, which is Accepted and stays as it is. Unit `fix:mara-src-results` of the slop audit.

- [ ] Apex: refuse a `testRunId` that is no text. An empty, null or absent one still means a synchronous run (mara-src-08/f8).
- [ ] Go: refuse an event without a textual `Package`, except the `build-output` and `build-fail` events of a build (mara-src-08/f9).
- [ ] Vitest: refuse a `location` without a line number. An absent or null `location` still means that Vitest gave none (mara-src-09/f6).
- [ ] Vitest: ask the maintainer how to read a file `message` that is no text (the second half of mara-src-09/f6).
- [ ] LSpec: ask the maintainer which dim text after a title is valid (mara-src-08/f10).
- [ ] Show that every fixture gives the same rows and exit status as before.

Known bugs beside this code that this issue leaves as they are: a Go `Test` that is no text counts as an event of the package, an unknown Vitest file status is accepted, and an empty Vitest title passes the check for a missing location.
