---
title: Decide which cause a query names when Soufflé's messages cannot be read
status: todo
type: bug
priority: low
tags:
  - slop-audit
  - maintainer
created_at: 2026-12-26T11:29:34Z
---

**Question for the maintainer:** may the text of these two reasons change? It is visible to users.

**Recommendation:** yes. Name a limit that stopped the run before an unreadable stream, and do not say that Soufflé aborted when only its messages could not be read.

Both happen only when Mara cannot read the file that holds Soufflé's error messages:

- `query report` gives a row without a proof the reason `provenance mode aborted: cannot read what Soufflé printed: <cause>`, although nothing shows that Soufflé aborted. `crates/mara/src/rules/explain.rs:460-492` puts the read error in the place of Soufflé's message.
- A run that was stopped at its time or memory limit names the unreadable file and not the limit, because `outcome` (`crates/mara/src/rules.rs:226-244`) reads the messages before it looks at how the run ended.

There is no command that shows it with an ordinary user and umask.

See REQ-EXPLAIN-OUTCOMES and REQ-PROGRAM-FAULTS-REPORTED in [evaluation](../docs/rules/evaluation.mara.md).

Checked: read at `ac3da879`, not reproduced.

- [ ] Get the maintainer's decision
- [ ] Each of the two cases names its cause as decided, and a test covers it
