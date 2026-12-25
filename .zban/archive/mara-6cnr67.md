---
title: Remove or correct the noise comments in the rules, templates and test queries
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T15:49:47Z
closed_at: 2026-12-25T16:40:58Z
---

The slop audit confirmed 20 mechanical findings in the Datalog rules of `.mara/rules/`, the shipped templates in `crates/mara/templates/` and the tree-sitter queries in `queries/`. Outcome: the comments that repeat the code, or cite something that does not exist, are gone or correct, and every query, view and `query report` prints what it printed before. The change touches no rule and no Mara item.

The edit to `.mara/rules/` is mirrored in `crates/mara/templates/lean/rules/`, because AGENTS.md keeps the two aligned.

- [x] Apply the findings that leave all output as it is, and record each other one with its reason
- [x] Compare `query report` with the old and new rules
- [x] Pass the repository checks

The pull request gets its independent review before it merges.

The audit also reported bugs in `changes.dl` (mara-hvambb, mara-pvewe4) and in `queries/python/tests.scm`. Their behavior stays as it is here.

## Summary of Changes

Applied 7 of the 20 findings, 2 lines fewer. They change comments only.

- `grounding.dl`: a comment names what an ADR's grounding holds.
- `knowledge.dl` and `risk-matrix.dl` of the engineering template: comments no longer cite DES items that do not exist. They name no page instead, because a project that receives the template does not have Mara's `docs/`.
- `queries/`: four labels that repeated the pattern below them are gone, and the Bats comment states how Mara extends a test.

Left out ten findings that change what `query report` prints. They wait for the maintainer on a branch of their own:

- `rules-queries-01/f4`, `f5`, `f10`, `f11` and their mirrors `rules-queries-03/f6`, `f7`, `f12`, `f13`, and `rules-queries-02/f6`: Soufflé numbers the wildcards of a program, and a proof prints them as `+underscore_732`. Removing or adding a wildcard renumbers the proofs of other rules in the program.
- `rules-queries-02/f4`: a proof names the file and line of each stated fact. The shorter comment in `readiness.dl` moves those lines.

Skipped three findings:

- `rules-queries-01/f14` (inline `has_accepted_requirement_basis`): `query report requirement-has-basis` prints that relation as its `absent` leaf.
- `rules-queries-01/f12` and `rules-queries-03/f14` (drop `path(Q)` from `path_match`): both remove a guard, which the campaign leaves to its guard pass.

Proof:

- `query report` gave the same output with the old and new files in 730 comparisons, as JSON and as text, over every gate and invariant of both templates and gates added on `grounding.dl`, `changes.dl` and `readiness.dl`.
- The queries equal the old ones once comment lines are removed.
- `pnpm run checks:fast` passed with 1,280 tests run, as at the base.
