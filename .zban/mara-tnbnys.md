---
title: Remove the rest of the unread program fixture data and fail on files no loader reads
status: todo
type: task
tags:
  - slop-audit
discovered_from: mara-f307hh
created_at: 2026-12-25T15:55:21Z
---

Goal: every file and field below `crates/mara-engine/tests/programs/` is read by a test, and a check keeps it so.

Context: mara-f307hh removed the unread data that the audit named. 79 probes that the parser refuses still hold `inputs` or `native`, about 1,782 lines. The loaders read neither for a refused probe: `crates/mara-engine/tests/programs.rs` reads `native.stderr` of admitted probes only, and `crates/mara/tests/programs/fixtures.rs` skips refused ones. About half of the lines are in `review5/integer_ops`. The audit finding `engine-programs-03/f43` proposes to split that case and put its recorded results to use, so decide on it first.

- [ ] Settle whether `review5/integer_ops` is split and used or trimmed
- [ ] Remove `inputs` and `native` from the other refused probes
- [ ] Remove the fields of admitted probes that no loader reads: `native.stdout` in 101, `counts_only` in 5 and `native.explain_input` in 3
- [ ] Make the loader in `crates/mara-engine/tests/programs.rs` fail on a file or a `case.json` field that no loader reads
- [ ] Show that the check fails for an added stray file and for a stray field
