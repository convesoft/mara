# Engineering template

Run `mara project init --template engineering` to use the extended vocabulary, acceptance rules, and readiness gates. The [default lean template](../project.mara.md#initialize-a-project) uses code checks and gates only the [results of linked tests](../results.mara.md#gate-contracts-on-their-tests).

| Page | Holds |
| --- | --- |
| [Readiness](readiness.mara.md) | Queries, result inputs, gates, views |
| [Engineering vocabulary](vocabulary.mara.md) | Types and relations of the `engineering` template |

## Acceptance rules

Each obligation of a rule is an invariant of error severity over accepted items, with one row per item that breaks it.

| Accepted type | Rule | Invariants |
| --- | --- | --- |
| Requirement | Has an accepted basis: it `Satisfies` a Need, `Decomposes` or `Derives from` a Requirement, or a Decision `Justifies` it. An accepted Verification `Verifies` it | `requirement-has-basis`, `requirement-verified` |
| Design | Has an accepted basis: it `Satisfies` a Requirement, `Contributes to` a Goal or `Decomposes` a Design. A justifying Decision is not a basis | `design-has-basis` |
| Risk | Has exactly one `Likelihood` and one `Consequence`, and `Threatens` an accepted Goal, Need or Requirement | `risk-assessed`, `risk-threatens` |
| Verification | Has a method and `Verifies` an accepted Requirement | `verification-has-method`, `verification-has-target` |
| Validation | Has a method and `Validates` an accepted Need or Goal | `validation-has-method`, `validation-has-target` |
| Term | No title or alias of it equals, after folding ([Fact bridge](../rules/index.mara.md#fact-bridge)), a title or alias of another accepted Term. No alias is empty or equals its own title | `term-unique`, `term-aliases` |
| Goal, Need, Scenario, Decision, Evidence | None | |

- The programs live in `.mara/rules/knowledge.dl` ([Queries](readiness.mara.md#queries)). Each invariant's message names what makes the item keep the rule.
- An empty alias is a malformed row, which validation reports before any program runs ([Metadata table](../format.mara.md#metadata-table)).
- No rule demands a chain: a Requirement may be implemented without a Design, and a Design may contribute straight to a Goal.
- Status records authority only. Implemented, verified, validated, ready and blocked are never a status or a field.

## Relation lifecycle

Invariants of error severity judge each relation by its class.

| Class | Relations | Rule | Invariant |
| --- | --- | --- | --- |
| Strict | Satisfies, Contributes to, Decomposes, Derives from, Threatens, Mitigates, Accepts, Verifies, Validates, Exercises | From an accepted source, the target is accepted | `links-to-accepted` |
| Developmental | Justifies, Supports | None: the target may be draft, accepted or retired | |
| Replacement | Supersedes | From an accepted or retired source, the target is retired | `supersedes-retired` |

`C supersedes B supersedes A` therefore stays valid after B retires. A link to a target that is no item is a broken link ([Built-in checks](../validation.mara.md#built-in-checks)), not a lifecycle failure.

## Risk level and blocking risks

A risk's level comes from its `Likelihood` (rows) and `Consequence` (columns).

| | Minimal | Minor | Moderate | Major | Severe |
| --- | --- | --- | --- | --- | --- |
| Rare | LOW | LOW | LOW | MEDIUM | MEDIUM |
| Unlikely | LOW | LOW | MEDIUM | MEDIUM | HIGH |
| Possible | LOW | MEDIUM | MEDIUM | HIGH | HIGH |
| Likely | MEDIUM | MEDIUM | HIGH | HIGH | HIGH |
| Almost-certain | MEDIUM | HIGH | HIGH | HIGH | HIGH |

- The matrix ships as 25 facts `risk_matrix(likelihood, consequence, level)` in `.mara/rules/risk-matrix.dl`, with the levels `low`, `medium` and `high`. A project tailors it by editing them.
- A risk that lacks a field, has two values of one, or whose pair has no cell, has no level. Whatever depends on that level is unavailable, never LOW.
- A `Mitigates` link does not lower a level. Only a changed `Likelihood` or `Consequence` does.
- A risk is relevant to a requirement when it `Threatens` the requirement, one of its ancestors through `Decomposes` and `Derives from`, a Need one of those satisfies, or a Goal such a Need contributes to. Sibling requirements never enter.
- A blocking risk is an accepted, relevant risk of level HIGH that no accepted Decision `Accepts`.

## Requirements

---

<a id="01M7CT60KVJ75RV9GPP3SEF0WX"></a>

### Accepted knowledge obeys its acceptance rules

| Type | Requirement |
| --- | --- |
| ID | REQ-TEMPLATE-ACCEPTANCE-RULES |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](../product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

In a project that uses the `engineering` template, an accepted item that breaks its acceptance or lifecycle rule is a validation error. A draft item never is. No rule requires a design, an implementation, a result or a validation.

---

## Decisions

---

<a id="01M7CT60NYQQPN6DG5J6WJCMSA"></a>

### Keep validity, completeness and readiness apart

| Type | Decision |
| --- | --- |
| ID | ADR-VALIDITY-NOT-READINESS |
| Status | Accepted |
| Justifies | [REQ-TEMPLATE-ACCEPTANCE-RULES](#01M7CT60KVJ75RV9GPP3SEF0WX) |
| Justifies | [REQ-TEMPLATE-GATES-PROVE-READINESS](readiness.mara.md#01M7CT60MNF0XPXR9NB6X74F3B) |

- **Decision** Invariants judge only whether accepted knowledge is authoritative, gates judge named items for a candidate, and missing downstream work is neither.
- **Rejected** One validity that also covers implementation and results. It turns the whole development lifecycle into document validity.
- **Rejected** Implemented, verified or ready as a status or a field. They depend on the candidate and go stale.
- **Rejected** A mandatory chain from goal to code. A small change needs only a requirement and its verification.

---

<a id="01M7CT60P4PXK6DMZZ28QQBBNY"></a>

### Ship a NASA-informed default risk matrix

| Type | Decision |
| --- | --- |
| ID | ADR-NASA-INFORMED-RISK-MATRIX |
| Status | Accepted |
| Justifies | [REQ-TEMPLATE-GATES-PROVE-READINESS](readiness.mara.md#01M7CT60MNF0XPXR9NB6X74F3B) |

- **Decision** A default of 25 cells informed by NASA/SP-2011-3422 §4.3.2.6, which a project tailors. It is neither NASA's own matrix nor a compliance claim.
- **Rejected** No default. Every result that depends on a risk level would stay unavailable until a project writes 25 cells.
- **Rejected** Likelihood times consequence as a score. A multiplication is not an adopted policy.

---

<a id="01M7CT60PAQ0JPNNETP6TH90DD"></a>

### Keep supersession links of retired items valid

| Type | Decision |
| --- | --- |
| ID | ADR-HISTORICAL-SUPERSESSION |
| Status | Accepted |
| Enforcement | Behavioral |
| Justifies | [REQ-TEMPLATE-ACCEPTANCE-RULES](#01M7CT60KVJ75RV9GPP3SEF0WX) |

- **Decision** A `Supersedes` link stays valid after the replacing item retires.
- **Rejected** Requiring an accepted source for every `Supersedes` link. A second replacement would invalidate the lineage that the first one records.
