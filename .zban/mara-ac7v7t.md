---
title: Keep a Vitest file error in Blood whose message is no text
status: todo
type: bug
tags:
  - slop-audit
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-5k4t86
discovered_from: mara-z9tqq2
created_at: 2026-12-25T22:30:09Z
---

**Question.** What should `mara results read --reporter vitest` do with a file whose `message` is no text?

**Today.** Mara reads such a message as an empty one. When a test of the file failed too, the error of the file gives no row, so it is lost (audit finding mara-src-09/f6, second half).

**Why refusing the report is not clearly right.** Vitest declares `message: string`, but it writes other values. Vitest 5.1.2 copies the `message` of the thrown value. These two files, run with `--includeTaskLocation --reporter=json`, both got `"message": 42`:

- A file that throws `{ message: 42 }` while it loads. Mara prints its `error` row today, which is right. Refusing the report would lose it and every other row.
- A file whose test fails and whose `afterAll` throws `{ message: 42 }`. Mara prints the row of the test and loses the `error` row of the file.

REQ-READ-TEST-REPORT asks for rows "for every case and attempt" and for a refusal when a report "is malformed". It does not say which of the two holds for a value that the runner itself writes.

**Options.**

1. Count every `message` other than an empty text, null or an absent one as an error of the file. The first report keeps its rows, and the second gets the lost one.
2. Refuse the report with `invalid-report`. This follows Vitest's declared type and loses the results of a real run.

**Recommendation.** Option 1.

- [x] Choose an option.
- [ ] Build option 1 in the Blood reader and test it with both reports.

## Decision of 2026-12-29

The maintainer approved the recommended option for the Blood version alone. Rust stays unchanged. ADR-PORT-APPROVED-DIFFERENCES records it. It is built with mara-5k4t86.
