---
title: Name the real cause in Blood when Soufflé's messages cannot be read
status: todo
type: bug
priority: low
tags:
  - slop-audit
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-e3swe7
created_at: 2026-12-26T11:29:34Z
---

**Question for the maintainer:** may the text of these two reasons change? It is visible to users.

**Recommendation:** yes. Name the time or output-size limit that stopped the run rather than the unreadable output, and do not say that Soufflé aborted when only its messages could not be read.

Both happen only when Mara cannot read a file that holds what Soufflé printed. For `query report` this is its standard error, and for a native run its standard error or its standard output:

- `query report` gives a row without a proof the reason `provenance mode aborted: cannot read what Soufflé printed: <cause>`, although nothing shows that Soufflé aborted. `crates/mara/src/rules/explain.rs:460-492` puts the read error in the place of Soufflé's message.
- A native run that was stopped at its time or output-size limit reports only that Soufflé's output cannot be read, because `outcome` (`crates/mara/src/rules.rs:226-244`) reads both streams before it looks at how the run ended. The memory limit is no such case: Mara recognizes it only from the standard error (`crates/mara-engine/src/evaluation/souffle.rs:31-38`).

There is no command that shows it with an ordinary user and umask.

See REQ-EXPLAIN-OUTCOMES and REQ-PROGRAM-FAULTS-REPORTED in [evaluation](../docs/rules/evaluation.mara.md).

Checked: read at `ac3da879`, not reproduced.

- [x] Get the maintainer's decision
- [ ] Each of the two cases names its cause in Blood, and a test covers it

## Decision of 2026-12-29

The maintainer approved the recommended option for the Blood version alone. Rust stays unchanged. ADR-PORT-APPROVED-DIFFERENCES records it. It is built with or after mara-e3swe7.
