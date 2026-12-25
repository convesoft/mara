---
title: Refuse Apex, Go and Vitest reports with a malformed field
status: done
type: bug
tags:
  - slop-audit
created_at: 2026-12-25T22:18:35Z
closed_at: 2026-12-25T22:44:12Z
---

`mara results read` turns a field of the wrong type or shape into a default and prints rows that look valid. It must refuse the report with `invalid-report`, as REQ-READ-TEST-REPORT says: "If a report […] cannot be read, is malformed or lacks a required value, the operation fails and prints no rows."

Implements REQ-READ-TEST-REPORT, which is Accepted and stays as it is. Unit `fix:mara-src-results` of the slop audit.

- [x] Apex: refuse a `testRunId` that is no text. An empty, null or absent one still means a synchronous run (mara-src-08/f8).
- [x] Go: refuse an event without a textual `Package`, except the `build-output` and `build-fail` events of a build (mara-src-08/f9).
- [x] Vitest: refuse a `location` without a line number. An absent or null `location` still means that Vitest gave none (mara-src-09/f6).
- [x] Vitest: ask the maintainer how to read a file `message` that is no text (the second half of mara-src-09/f6).
- [x] LSpec: ask the maintainer which dim text after a title is valid (mara-src-08/f10).
- [x] Show that every fixture gives the same rows and exit status as before.

Known bugs beside this code that this issue leaves as they are: a Go `Test` that is no text counts as an event of the package, an unknown Vitest file status is accepted, and an empty Vitest title passes the check for a missing location.

## Summary of Changes

- Apex, Go and Vitest reports with these malformed fields now fail with `invalid-report`, exit status 1 and no rows. This follows the second sentence of REQ-READ-TEST-REPORT.
- mara-ac7v7t asks the maintainer about a Vitest file `message` that is no text. Vitest 5.1.2 writes `"message": 42` itself when a file throws `{ message: 42 }`, and Mara reads one such report correctly today.
- mara-9jhc03 asks the maintainer about the LSpec finding. LSpec prints the summary of any passed result in that place, and a project can write its own.

Proof:

- `a_malformed_report_prints_no_rows` holds the malformed reports and failed on the old readers. `an_apex_run_without_an_id_has_its_start_time` and `a_vitest_case_without_a_location_beside_one_with_it_has_no_line` hold the forms that must keep working. The build events of Go are in the fixture that `a_real_report_gives_a_row_for_each_attempt_and_place` reads.
- `mara results read` of the base and of this change gave equal output and exit status for 16 reads that cover all 11 report fixtures. The same comparison showed a difference for one malformed report of each of the three changed readers, and failed when it compared the base with itself.
- `pnpm run checks:fast` passed with 1,078 nextest and 253 Vitest cases, two nextest cases more than the base.

Ruled out: refusing every Vitest `message` that is no text, because it would refuse a report that Vitest wrote, and accepting only `(<n> tests, seed <n>)` in an LSpec report, because it would refuse valid summaries.
