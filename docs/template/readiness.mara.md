# Engineering template: readiness

In an [engineering project](index.mara.md), run `mara query gate implementation-ready --id <ID>` with a requirement ID. A draft requirement fails with `not_accepted`. Use [`query report`](../rules/evaluation.mara.md) to trace a condition. For `verified` and `release-ready`, [supply results](#results-a-request-supplies) for the candidate you want to check.

## Queries

| Query | Rows, for the item in the first column |
| --- | --- |
| `requirement-basis` | Requirement: each basis candidate with its type, relation and status |
| `design-basis` | Design: each basis candidate with its relation and status |
| `term-collisions` | Term: each other Term that shares a folded title or alias, with its status, the value and the kind of match |
| `relation-lifecycle` | Source item: relation, target, both statuses and the class |
| `implemented` | Requirement, Design or Verification: each code link that implements it, directly or, for a Requirement, through an accepted Design that satisfies it |
| `risk-level` | Risk: likelihood, consequence and level |
| `risk-scope` | Requirement: every node through which a risk can be relevant to it ([Risk level and blocking risks](index.mara.md#risk-level-and-blocking-risks)) |
| `relevant-risks` | Requirement: each relevant risk with its status and the node it threatens |
| `verification-status` | Requirement: each Verification with its status and its result for the candidate |
| `validation-status` | Need or Goal: each Validation with its status and its result in its context, and one summary row |
| `result-stamps` | Verification or Validation: each item it verifies or validates, with the ID and current revision of both; what a recorder copies into its results |

- A query keeps items of every status. Invariants, gates and views decide which statuses count.
- Invariants, gates and views are written over these relations, so they cannot disagree.
- A lookup along one relation gets no query; `relation list` answers it.
- Invariants live in `.mara/rules/knowledge.dl` with `requirement-basis`, `design-basis`, `term-collisions` and `relation-lifecycle`, without the per-requirement closures (`risk-scope`, `relevant-risks`), so validation never computes them. `.mara/rules/readiness.dl` includes it and the risk matrix, and holds the other queries, the gates and the views.
- `implemented` reads the `implements` rows of `code_link` ([Fact bridge](../rules/index.mara.md#fact-bridge)), so `readiness.dl` uses code links and its requests read code ([Operations that read code](../code.mara.md#operations-that-read-code)); `knowledge.dl` does not.
- The template's programs use only constructs that Soufflé can explain ([REQ-EXPLAIN-OUTCOMES](../rules/evaluation.mara.md#01M7BF6HCQX66B3MYRH5BZM6BE)).

## Results a request supplies

| Input | Columns |
| --- | --- |
| `candidate` | Candidate identity; one row |
| `verification_result` | Verification ID, Requirement ID, candidate, revision of each, result |
| `validation_context` | Validation ID, context; one row for each Validation the request names |
| `validation_result` | Validation ID, Need or Goal ID, context, revision of each, result |

A result must match both IDs, both [current revisions](../rules/index.mara.md#fact-bridge), and the requested candidate or context. Supply one distinct candidate and one distinct context per Validation. A missing or ambiguous choice matches no results for that check. A context can name a deployment or an observation window.

The worst matching result wins, in order from `fail` through `error` and `inconclusive` to `pass`. Any other value counts as `error`.

| Matching results | Complete source | Incomplete source |
| --- | --- | --- |
| At least one adverse result | Worst result | Worst result |
| Only passes | `pass` | `unavailable` |
| None | `pending` | `unavailable` |

Collect all CI shards before adding `--complete verification_result` or `--complete validation_result` to a request. Use both flags when both sets are complete. Each [completeness claim](../rules/index.mara.md#inputs-a-request-supplies) covers only that result source. Mara tracks [code completeness](../code.mara.md#operations-that-read-code) separately.

The `validation-status` summary takes the worst status of the target's accepted Validations. It ranks `pending`, then `unavailable`, between `inconclusive` and `pass`. Its Validation, status, and context fields are empty. Without an accepted Validation the summary is `not-validated`.

### Upgrade an RC engineering project

The 0.4.0 release candidate rules can pass a single CI shard even when another shard failed. Installing stable 0.4.0 leaves your project's rules unchanged.

1. With the stable executable, run `mara --project <empty-directory> project init --template engineering` outside your checkout.
2. Compare the new `.mara/rules/readiness.dl` with your project's copy. To adopt the fix, merge the changes to the Verification and Validation outcome rules and their helper relations. Preserve your custom rules.
3. Run `mara project validate` in your project. Check `verified` and `release-ready` with current passing results. Omit the relevant completeness flag to confirm `unavailable`, then supply the complete set and its flag to confirm a pass.

## Gates

| Gate | Subjects | An item fails when | An item is unavailable when |
| --- | --- | --- | --- |
| `implementation-ready` | Requirements | It is not accepted, it breaks an acceptance or lifecycle rule, or a blocking risk is relevant to it ([Risk level and blocking risks](index.mara.md#risk-level-and-blocking-risks)) | A relevant accepted risk has no level |
| `verified` | Requirements | It lacks acceptance or an accepted Verification. A complete code scan found no implementation. An accepted Verification has an adverse or `pending` result for it. | The code scan is incomplete and no implementation was found, or an accepted Verification has an `unavailable` result for it. |
| `release-ready` | Requirements and Validations | A Requirement fails either gate above. A Validation lacks acceptance, an accepted target, or a unique context, or has an adverse or `pending` result for any target. | A Requirement is unavailable in either gate above, or a Validation has an `unavailable` result for any target. |

- If a pinned grammar fails, `verified` and `release-ready` still count implementations in other files scanned at their configured level. Without such evidence, `query report` shows `code_unavailable` unless another condition fails.
- A failure stands beside an unavailable fact: the item is failed ([Gate scope and outcome](../rules/index.mara.md#gate-scope-and-outcome)).
- A Validation must pass for every Need or Goal it validates.
- Every accepted Verification of a requirement must pass; one pass does not cover another.
- No gate requires a Design, and none adds decomposed, parent or sibling requirements to the named items.
- `release-ready` judges only the Validations a request names. Naming none claims no validation.

## Views

| View | One row per | Columns |
| --- | --- | --- |
| `delivery-readiness` | Requirement | Knowledge validity, implementation, verification for the candidate, blocking risks |
| `requirement-verification` | Requirement and Verification | Implementation path, code links, the Verification and its status, its result for the candidate |
| `risk-treatment` | Requirement and relevant risk | Threatened node, assessment and level, mitigations, accepting Decision, blocking or not |

- A row stays when a fact is absent, and its cell says so. Missing, unavailable and failed stay distinct.
- A view defines no meaning of its own: it renders relations that the queries and gates define.
- An implementation cell is `direct`, `design`, `missing` or `unavailable`; a verification cell the worst result of the accepted Verifications, or `none`; a risks cell `blocking`, `unavailable` or `clear`.
- `requirement-verification` gives a requirement without a Verification one row with an empty Verification and status `none`. `risk-treatment` has a row for each node through which a risk is relevant and for each accepted Decision that accepts the risk, whose MID it gives; with no such Decision that cell is empty.
- The four other designed views (outcome coverage and validation, engineering basis and rationale, knowledge validity, change impact) are not in the first release (mara-7h4z9f).

## Requirements

---

<a id="01M7CT60MNF0XPXR9NB6X74F3B"></a>

### Gates pass only on proven readiness

| Type | Requirement |
| --- | --- |
| ID | REQ-TEMPLATE-GATES-PROVE-READINESS |
| Status | Accepted |

A gate of the `engineering` template passes only when every named item is proven ready for the supplied candidate or context. A failed, missing, stale, or unavailable fact cannot prove readiness, and a passing result requires a complete result source. No gate result changes validity.

---

## Decisions

---

<a id="01M7CXC2NESPHY4HB3QXEDTAJ2"></a>

### Bind a result to the revision of what it checks

| Type | Decision |
| --- | --- |
| ID | ADR-RESULTS-BOUND-TO-BOTH-REVISIONS |
| Status | Accepted |
| Enforcement | Behavioral |
| Justifies | [REQ-TEMPLATE-GATES-PROVE-READINESS](#01M7CT60MNF0XPXR9NB6X74F3B) |

- **Decision** A result carries the revision of its Verification or Validation and of the Requirement, Need or Goal it was produced for, and counts only while both are current.
- **Rejected** The revision of the Verification or Validation alone. A requirement that changes while its verification stays the same would keep its old passes.
