---
title: Report what project convert and its test helpers cannot read
status: in-progress
type: bug
tags:
  - slop-audit
created_at: 2026-12-26T08:24:19Z
---

`mara project convert` drops two things it cannot read without a word, and three helpers of its test suite make up an answer when a read fails. The slop audit found four places.

- [ ] `tests/convert/main.rs`: `exists`, `stamped` and `finish` fail on a failed read or a malformed reply (`mara-tests-10/f2`).
- [ ] `tests/convert/main.rs`: the pause loop retries only while `paused` does not exist (`mara-tests-10/f3`).
- [ ] `src/convert/discover.rs`: a document below a directory whose name is not UTF-8 is reported (`mara-src-10/f10`).
- [ ] `src/convert/schema.rs`: `flavours`, `fields` or `relations` that is no mapping is reported (`mara-src-12/f8`).

REQ-CONVERT-DIRECTIVE-CORPUS states the outcome of both product fixes: the converter "reports whatever it leaves out". No project that 0.3.0 read whole and that converts today may be refused.
