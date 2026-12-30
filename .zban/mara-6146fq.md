---
title: Decide whether rule cleanups may change what query report prints
status: todo
type: task
priority: deferred
tags:
  - slop-audit
  - maintainer
  - deferred
discovered_from: mara-6cnr67
created_at: 2026-12-25T18:25:04Z
---

Ten findings of the slop audit simplify rules without changing the rows of any query or view, but `query report` then prints different proofs. The question for the maintainer is whether such a cleanup may change the text of a proof. The edits are ready on the branch `refactor/rules-report-output` (commit `9887d406`), which is pushed to the repository and has no pull request.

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

## Decision of 2026-12-26

The maintainer decided to change no rule file in this cleanup: skip these findings and decide later. This issue stays open and holds every rule finding that waits, the ten above, `rules-queries-01/f14` and the 28 below.

## 28 further findings

These findings also edit rule files and were not applied. Line numbers are those of commit `11355cbd`, which the audit read. The claims are the audit's, confirmed by a second reader. They were neither applied nor measured on `main`.

| Finding | File | Lines | Edit | What the audit found |
| --- | --- | --- | --- | --- |
| `rules-queries-01/f1` | `.mara/rules/changes.dl` | 327-329,343,347,359-360,404 | merge | now_linked and once_linked project the same five fields from the two Side.link instances, dropping only the line. I checked both definitions and all five uses with rg --hidden --no-ignore. Move the projection at 324–325 into Side and use cand and base qualifiers at the call sites. |
| `rules-queries-01/f2` | `.mara/rules/changes.dl` | 385,389-394 | merge | The first two could_be rules repeat gone, !moved, !remains and unclaimed, changing only which column must match. I checked the separate unclear case and the consumers with rg. Bind Q and E from unclaimed once and require (P = Q; D = E), leaving the unclear rule intact. |
| `rules-queries-01/f3` | `.mara/rules/changes.dl` | 487,496,507,518 | delete | Each of the four waiver findings joins cand.waiver(M, K, D) directly and through waiver_via(M, K, D, V). rg --hidden --no-ignore found one waiver_via rule, which requires that same triple, so the extra joins cannot exclude any row. |
| `rules-queries-01/f6` | `.mara/rules/grounding.dl` | 11-14,19-21,27-29 | merge | The two ancestry walks each reimplement the requirement-to-requirement part of requirement_basis, including a separate list of decomposes and derives_from. I checked the included invariants.dl with rg and verified that X always denotes a requirement in both walks. Use requirement_basis(X, A, "requirement", _, _) in each recursive step, preserving both walks and their distinct risk handling. |
| `rules-queries-01/f8` | `.mara/rules/grounding.dl` | 59,62-66 | merge | The two direct decision-to-goal rules differ only in the relation literal. I checked governing_goal with rg and the two targets in the schema. Use a disjunction for contributes_to and justifies in the first rule and keep the recursive rule for goals inherited through a requirement. |
| `rules-queries-01/f15` | `.mara/rules/invariants.dl` | 64,66-68 | merge | The second unretired_supersession rule repeats the replacement lookup and target-status check with only the source status changed. I compared both rules and checked the configured supersedes-retired message with rg. Bind the source status once and require (SS = "accepted"; SS = "retired") to preserve the exclusion of drafts. |
| `rules-queries-03/f1` | `crates/mara/templates/lean/rules/changes.dl` | 390-394 | merge | The second could_be clause repeats the gone, !moved, !remains and unclaimed joins of lines 385–389. I compared both clauses with nl and checked the separate unclear case at 395. Bind Q, U, E in the first unclaimed join and require (Q = P; E = D) to retain both alternatives. |
| `rules-queries-03/f2` | `crates/mara/templates/lean/rules/changes.dl` | 487,490-493 | merge | The waiver-added rule joins cand.waiver and resolves the same IDs again when it calls waiver_via. I checked all four callers with rg and compared the bindings with lines 527–532. Have waiver_via return I, KI and DI alongside the text, using _ for an unused ID, and keep the change-specific evidence joins. |
| `rules-queries-03/f3` | `crates/mara/templates/lean/rules/changes.dl` | 496,501-504 | merge | The waiver-expanded rule joins cand.waiver and resolves the same IDs again when it calls waiver_via. I checked all four callers with rg and compared the bindings with lines 527–532. Have waiver_via return I, KI and DI alongside the text, using _ for an unused ID, and keep the change-specific evidence joins. |
| `rules-queries-03/f4` | `crates/mara/templates/lean/rules/changes.dl` | 507,513-515 | merge | The waiver-changed for changed content rule joins cand.waiver and resolves the same IDs again when it calls waiver_via. I checked all four callers with rg and compared the bindings with lines 527–532. Have waiver_via return I, KI and DI alongside the text, using _ for an unused ID, and keep the change-specific evidence joins. |
| `rules-queries-03/f5` | `crates/mara/templates/lean/rules/changes.dl` | 518,522-525 | merge | The waiver-changed for a new accepting decision rule joins cand.waiver and resolves the same IDs again when it calls waiver_via. I checked all four callers with rg and compared the bindings with lines 527–532. Have waiver_via return I, KI and DI alongside the text, using _ for an unused ID, and keep the change-specific evidence joins. |
| `rules-queries-03/f8` | `crates/mara/templates/lean/rules/grounding.dl` | 11-14,20,28 | merge | rg and the include at line 5 show that requirement_basis_rel already maps exactly decomposes and derives_from to requirement. Both ancestry rules can use requirement_basis_rel(Rel, "requirement") in place of the second list of names. |
| `rules-queries-03/f9` | `crates/mara/templates/lean/rules/grounding.dl` | 25-29,32-34 | merge | The second recursive ancestry walk repeats the same edge traversal as direct_req_up. I traced both seeds and the mitigated_risk recursion with nl. Keep the live threatened requirement check on X, then join direct_req_up(X, A) at that seed to include X and its ancestors without repeating the recursive clause. |
| `rules-queries-03/f10` | `crates/mara/templates/lean/rules/grounding.dl` | 62-66 | merge | The two direct decision-to-goal rules differ only in the edge name. I checked the separate recursive rule at 67–70 and the schema targets with rg. The first rule can accept (Rel = "contributes_to"; Rel = "justifies") while preserving the live goal check and the indirect rule. |
| `rules-queries-03/f11` | `crates/mara/templates/lean/rules/grounding.dl` | 98-102 | merge | Both active_risk clauses derive the same subject, risk and threatened node after checking the same threatens edge and non-retired risk. I compared the two bodies and the recursive governing_adr consumer at 105–110. Use (scope_node(S, N); governing_adr(S, N)) as the first premise at line 94. |
| `rules-queries-03/f15` | `crates/mara/templates/lean/rules/grounding.dl` | 275-280 | merge | The two unavailable rules repeat both unenforced eligibility checks with the opposite source_complete test. I compared all four bodies and checked the n/a exclusion for decisions without enforcement. Bind the state in the first pair from the code completeness flag and keep both eligibility branches. |
| `rules-queries-03/f16` | `crates/mara/templates/lean/rules/invariants.dl` | 66-68 | merge | Both unretired_supersession clauses require a replacement whose target is not retired. I compared the source statuses with the configured invariant message and the lifecycle declaration. Bind the source status in the first clause and constrain it to accepted or retired. |
| `rules-queries-03/f17` | `crates/mara/templates/lean/rules/results.dl` | 50-55 | merge | The second positive-line fits clause repeats K > 0 and both containment checks. I compared the two bodies and read ADR-FIT-BY-LINE-OR-NAME with mara get. Keep the two name-matching alternatives as a disjunction of the two join pairs, then apply the three common bounds once. |
| `rules-queries-03/f18` | `crates/mara/templates/lean/rules/results.dl` | 113-118 | merge | Both result rules for a test with neither current nor stale cases repeat the declaration, candidate and two absence checks. I compared the adjacent clauses and checked the distinct missing-candidate case on line 119. Select not_run or unavailable from source_complete("test_case") inside the first rule. |
| `rules-queries-04/f5` | `queries/postgres/tests.scm` | 53,57,107,111 | merge | In all four pgTAP predicates, (un)?i?alike already matches unialike when both optional pieces participate. I ran rg --hidden --no-ignore for unialike and compared each alternative with its immediate predecessor. Removing the explicit \|unialike leaves both the assertion filters and the two-argument exceptions unchanged. |
| `rules-queries-01/f9` | `.mara/rules/grounding.dl` | 94,98-102 | merge | Both active_risk clauses join the same threatens edge to the same non-retired risk, with only the source of the threatened node changing. I checked active_risk and governing_adr with rg. Use (scope_node(S, N); governing_adr(S, N)) before the common edge and status tests to retain both paths, including recursion through accepting decisions. |
| `rules-queries-01/f13` | `.mara/rules/grounding.dl` | 269-280 | merge | Four enforcement_state rules repeat the same eligibility, absence of enforcement and absence of waiver, varying the contract type and scan completeness. I checked both consumers and the no-obligation exception with rg. Use one rule with (T = "requirement"; T = "decision", field(M, "enforcement", _)) and bind the state from the two source_complete cases. |
| `rules-queries-02/f1` | `.mara/rules/results.dl` | 50-55,113-118 | merge | The second line-based fits rule repeats the same case, declaration and range join, changing only the name test, and the second absent-case result repeats the same four predicates with the opposite completeness flag. I compared the pairs with rg and checked the shared-line and missing-case fixtures. Keep one range join with an equal-name or derived-title condition, and one absence rule with a two-row choice of state based on completeness. |
| `rules-queries-02/f3` | `crates/mara/templates/engineering/rules/knowledge.dl` | 141 | merge | colliding_term repeats the folded-name self-join and distinct-term check that term_collisions already performs. I checked both consumers with rg and read the term_unique cases. Use term_collisions(T, O, _, _, _) with the two existing accepted-term filters so the invariant and query use the same match criteria. |
| `rules-queries-02/f5` | `crates/mara/templates/engineering/rules/readiness.dl` | 37,110-127 | merge | The two result_as identity rules differ only in which input supplies a known value, and the validation block repeats verification's rank comparison and five completeness outcomes. git log -p shows b9ec7c53 fixed both blocks in parallel, and I checked the separate-source tests with rg. Use one identity rule over known_result and share the non-aggregate outcome rules keyed by result source, target and check, keeping candidate, context and revision matching separate. |
| `rules-queries-02/f7` | `crates/mara/templates/engineering/rules/readiness.dl` | 327 | merge | The risk-treatment view repeats the accepts edge and accepted-decision join used by the blocking gate. I traced risk_accepted, blocking_risk and accepted_by with rg and checked the multiple-decision cases. Retain the decision MID in the shared acceptance relation, project it for the gate and keep the view's empty fallback separate. |
| `rules-queries-01/f12` | `.mara/rules/grounding.dl` | 223 | delete | The final path_match clause rechecks path(Q) alongside norm_query_step(Q, ""). I checked both norm_query_step producers with rg, and only path(Q) can seed the raw value, which recursion always preserves. Keep the nonempty check to distinguish an empty input from `./`. |
| `rules-queries-03/f14` | `crates/mara/templates/lean/rules/grounding.dl` | 223 | delete | The only seed of norm_query_step(Q, N) is path(Q), and the recursive clause preserves Q. I checked both definitions and the final path_match branch with rg. The join at 225 already guarantees path(Q), even for a request with several paths. |

## What depends on the rules

The lead of the cleanup gave the maintainer this answer about the edits on `refactor/rules-report-output`:

- The rows of every shipped query, view, gate and invariant stay the same.
- On `main` only rule files name the affected relations.
- Proofs of `query report` get other wildcard and line numbers.
- `base.wanted` holds fewer rows.
- A project that copied the rules and wrote its own rule on `kept_step`, `stated`, `path_match` with two columns, `has_summary`, `has_verification` or `risk_has_accepter` stops compiling once it takes the new rules.

## Decision of 2026-12-29

The maintainer kept these findings postponed until the Blood port is complete. No rule file changes before that.
