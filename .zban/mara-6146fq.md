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

Ten findings of the slop audit simplify rules without changing the rows of any query or view, but `query report` then prints different proofs. The question for the maintainer is whether such a cleanup may change the text of a proof. The edits are ready on the branch `refactor/rules-report-output` (commit `9887d406`), which stays unpushed on the device `omair` until the answer.

| Finding | Edit | What a report prints differently |
| --- | --- | --- |
| `rules-queries-02/f6` | Inline `has_summary` and `has_verification` in the engineering template's `readiness.dl` | The shipped gates `implementation-ready`, `verified` and `release-ready` print other wildcard numbers, such as `+underscore_723` instead of `+underscore_732`, and other line numbers for facts of `readiness.dl`. A gate that a project adds on `validation_status` prints `summary_rank(T,_)` instead of `has_summary("01M7…003")` |
| `rules-queries-02/f4` | Shorten stale comments in `readiness.dl` | The same shipped gates name other lines of the file for facts, such as 186 instead of 188 |
| `rules-queries-01/f10`, `03/f12` | Inline `risk_has_accepter` in the lean `grounding.dl` | `risk_accepted_by(K,_)` instead of `risk_has_accepter("01M7…020")`, and other wildcard numbers |
| `rules-queries-01/f11`, `03/f13` | Drop the unused second column of `path_match` in `grounding.dl` | `path_match("src/a.rs")` instead of `path_match("src/a.rs", "src/a.rs")`, and other wildcard numbers |
| `rules-queries-01/f5`, `03/f7` | Inline `kept_step` and `stated` in the lean `changes.dl` | Other wildcard numbers only. Soufflé cannot explain the rows that pass these two relations |
| `rules-queries-01/f4`, `03/f6` | Stop requesting unused paths through `base.wanted` in `changes.dl` | Other wildcard numbers. A gate on `base.wanted` itself passes for an edited decision, where it failed |

No shipped gate or invariant uses the lean `changes.dl` or `grounding.dl`, so those differences appear only in a project that adds a gate or invariant on them. Soufflé numbers the wildcards of a whole program, so any edit that adds or removes one changes the proofs of other rules.

The audit's finding `rules-queries-01/f14` was skipped for the same reason. It inlines `has_accepted_requirement_basis`, which the shipped invariant `requirement-has-basis` prints with the item's MID.

## Recommendations

**The agent that made the edits:** allow all of them. Almost any edit of a rule can renumber the wildcards, so protecting those numbers would freeze the rules. Alternatively, Mara could print `_` for a wildcard, which is a change to the engine.

**The lead of the cleanup:** decide by what the reader loses.

- Yes where only the wildcard numbers or a line number of a proof change, and for `path_match` and `base.wanted`.
- No where the inlining replaces a leaf that names the item. Before, a report prints `has_summary("01M7…003")` or `risk_has_accepter("01M7…020")`. After, it prints `summary_rank(T,_)` or `risk_accepted_by(K,_)`, a pattern without the item. The helper relation gives the reader the item's ID, so it is no wrapper that does nothing. The same holds for `rules-queries-01/f14`.

## Tasks

- [ ] Get the maintainer's decision
- [ ] Hand in the edits that the decision allows, and drop the others
