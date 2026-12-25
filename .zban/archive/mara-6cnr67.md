---
title: Remove the mechanical slop from the rules, templates and test queries
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T15:49:47Z
closed_at: 2026-12-25T16:40:58Z
---

The slop audit confirmed 20 mechanical findings in the Datalog rules of `.mara/rules/`, the shipped templates in `crates/mara/templates/` and the tree-sitter queries in `queries/`. Outcome: those files carry no comment that repeats the code, no dead rule and no wrapper that only drops columns, and every rule, view and query returns the same rows as before. The change touches no Mara item.

Each edit to `.mara/rules/` is mirrored in `crates/mara/templates/lean/rules/`, because AGENTS.md keeps the two aligned.

- [x] Apply the confirmed findings and record each skipped one with its reason
- [x] Show that the edited rules return the same rows as at the base
- [x] Pass the repository checks

The pull request gets its independent review before it merges.

The audit also reported bugs in `changes.dl` (mara-hvambb, mara-pvewe4) and in `queries/python/tests.scm`. Their behavior stays as it is here.

## Summary of Changes

Applied 17 of the 20 findings, 28 lines fewer.

- `changes.dl`: an edited decision no longer requests a baseline path that nothing reads. `kept_step` and `stated` are inlined.
- `grounding.dl`: `path_match` keeps only the code path, `risk_has_accepter` is inlined, and a comment names what an ADR's grounding holds.
- Engineering template: `has_summary` and `has_verification` are inlined. Comments no longer cite DES items that do not exist. They name no page instead, because a project that receives the template does not have Mara's `docs/`.
- `queries/`: four labels that repeated the pattern below them are gone, and the Bats comment states how Mara extends a test.

Skipped three findings:

- `rules-queries-01/f14` (inline `has_accepted_requirement_basis`): `query report requirement-has-basis` prints that relation as its `absent` leaf, so inlining changes the output.
- `rules-queries-01/f12` and `rules-queries-03/f14` (drop `path(Q)` from `path_match`): both remove a guard, which the campaign leaves to its guard pass.

Proof:

- `pnpm run checks:fast` passed with 1,280 tests run, as at the base. Both `wasm32` checks and `mara:test:performance` passed.
- Old and new lean rules gave equal output in 53 comparisons of views and queries on this repository and on copies with edited, retired and detached decisions.
- `verification-changes` and `test-changes` give only the `complete` row, with 1,252 tests in both revisions. The scan hash covers `changes.dl` and `grounding.dl`, so a baseline from the old rules is `unavailable` with `scan-differs`. The baseline used here is the base commit read with the new rules.
