---
title: Decide whether rule cleanups may change what query report prints
status: todo
type: task
tags:
  - slop-audit
  - maintainer
discovered_from: mara-6cnr67
created_at: 2026-12-25T18:25:04Z
---

Ten findings of the slop audit simplify rules without changing the rows of any query or view, but `query report` then prints different proofs. The commit that adds this issue holds them. The question for the maintainer is whether the text of a proof may change in such a cleanup.

- `rules-queries-02/f6` inlines `has_summary` and `has_verification` in the engineering template's `readiness.dl`. No shipped gate uses them, but the proofs of `implementation-ready`, `verified` and `release-ready` change, because Soufflé numbers the wildcards of the whole program: `item(M,T,+underscore_732,"accepted",…)` becomes `item(M,T,+underscore_723,"accepted",…)`.
- `rules-queries-02/f4` shortens stale comments in the same file. Those gates then name other lines of `readiness.dl` for the facts that a proof ends in, such as 186 instead of 188 for `ancestry("decomposes")`.
- `rules-queries-01/f4`, `f5`, `f10`, `f11` and their mirrors `rules-queries-03/f6`, `f7`, `f12`, `f13` edit the lean `changes.dl` and `grounding.dl`. No shipped gate or invariant uses those programs, so only a project that adds one sees other proofs.

Recommendation: allow them. Any edit of a rule can renumber the wildcards, so protecting those numbers would freeze the rules. Alternatively, Mara could print `_` for a wildcard, which is a change to the engine.

- [ ] Get the maintainer's decision
- [ ] Hand in the change, or drop it
