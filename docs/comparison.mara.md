# Compare revisions

## Find what a change no longer protects

Use this in a [lean project](project.mara.md#ground-a-change-in-a-lean-project) with a [grammar and test query](results.mara.md#test-declarations). `project validate` accepts a requirement while one check is left. The comparison names the check that a change removed.

Export the reviewed revision, then compare the project with it. This Bash script needs `jq` and compares the files of the current directory with their merge base:

```bash
set -euo pipefail

# Every row of a query or view of the project in directory $1, one JSON list a line.
rows() {
  local project=$1 cursor= page
  shift
  while :; do
    page=$(mara --project "$project" query "$@" --limit 100 --format json ${cursor:+--cursor "$cursor"})
    jq -c '.rows[].values' <<<"$page"
    cursor=$(jq -r '.next_cursor // empty' <<<"$page")
    [ -n "$cursor" ] || return 0
  done
}

# What decides the rows besides the documents and code: Mara, its rules and what it scans.
scan() {
  { mara --version; cat "$1"/.mara/config.toml "$1"/.mara/schema.toml "$1"/.mara/rules/*.dl; } | sha256sum | cut -d' ' -f1
}

base=$(git merge-base origin/main HEAD)
dir=$(mktemp -d)
git worktree add --quiet --detach "$dir/base" "$base"
trap 'git worktree remove --force "$dir/base"' EXIT
rows "$dir/base" execute verification-snapshot \
  --input snapshot_revision="$base" --input snapshot_scan="$(scan "$dir/base")" > "$dir/rows"
jq -s . "$dir/rows" > "$dir/baseline.json"
rows . view verification-changes \
  --input baseline=@"$dir/baseline.json" --complete baseline --input baseline_revision="$base" \
  --input snapshot_revision="$(git describe --always --abbrev=40 --exclude='*' --dirty)" --input snapshot_scan="$(scan .)" > "$dir/changes"
cat "$dir/changes"
```

A project created by Mara 0.4.0 has neither entry. Take `.mara/rules/changes.dl` and the entries that name it from a new lean project, and merge them before the first comparison: the baseline needs them too.

When `checkout_writer` loses its marker, `$dir/changes` holds these two rows, the second one shown here by column:

| Column | Value |
| --- | --- |
| `item`, `id` | The MID of the affected item, `REQ-EDIT-REPLAY` |
| `outcome`, `change` | `loss`, `link-lost` |
| `origin`, `origin_id` | The MID and ID of the item where the change was made, here the requirement itself |
| `decision` | The ID of the governing or accepting decision, here empty |
| `relation` | `verifies` |
| `before`, `before_path`, `before_line` | `checkout_writer`, `src/writer.rs`, 3 |
| `after`, `after_path`, `after_line` | Empty, empty and 0: the candidate has no match |
| `via` | The path from the affected item to the change, as `REQ-CHILD decomposes REQ-PARENT justified_by ADR-LOG` |

An affected item keeps the MID and ID of the baseline, also when the candidate deleted it. Do not pass `--id`: it cannot name a deleted item and hides the outcome of the comparison.

## Act on the outcome

Collect every page first. Then decide by the `outcome` column:

| Rows | Meaning | Do |
| --- | --- | --- |
| An `unavailable` row, or no `complete` row | The evidence allows no comparison. It does not say that nothing was lost | Repair what [the reason](#read-why-a-comparison-is-unavailable) names and run both steps again |
| `complete` and `loss` | A check, a required level or an obligation is gone, or a waiver is new | Restore it, or have the maintainer accept the loss |
| `complete` and `ambiguous` | A link could be one of those in `after`, or be lost | Compare the two declarations |
| `complete` and `review` | A decision or waiver behind the item changed, or a link that is no check | Reassess the item and its checks |
| Only `complete` | The comparison found nothing | Nothing |

The view exits with status 0 whatever it finds.

| Change | Outcome | Reported when |
| --- | --- | --- |
| `link-lost` | `loss`, for `implements` `review` | A declaration no longer has its marker and no other link could be it |
| `link-retargeted` | `loss`, for `implements` and from `verifies` to `enforces` `review` | The declaration has another marker instead, which `after` holds |
| `link-unclear` | `ambiguous` | [Several links could be the old one](#how-links-match). There is a row for each |
| `enforcement-weakened` | `loss` | An accepted item requires less than before |
| `contract-removed`, `contract-retired` | `loss` | An accepted item with a required check was deleted, or is retired or draft |
| `waiver-added`, `waiver-expanded` | `loss` | A risk that waived nothing now waives the item, or one that waived others does too |
| `waiver-changed` | `review` | The risk or the accepting decision of a waiver has another text, or another decision accepts the risk |
| `decision-changed` | `review` | An accepted decision has another text. `before` and `after` hold the revisions that `get` returns |
| `decision-retired`, `decision-removed` | `review` | A decision that governs the item is retired or draft, or was deleted |
| `decision-detached` | `review` | The decision no longer governs the item. `before` holds the relation that is gone, or whose target is |

A decision governs a requirement when it justifies the requirement, one of its ancestors through `Decomposes` and `Derives from`, or a goal that one of these contributes to. A changed, retired or removed decision also has a row of its own, unless it is a `contract-removed` or `contract-retired`.

## How links match

A link of the baseline is compared only with links of the same item and relation, by file, modules or suites, and name of the declaration.

- A line shift is no finding. Neither is a move to another file when exactly one new link has the modules and name and the old declaration is gone.
- A new link in the same file, or with the same name, could be the old one after a rename. It is `link-unclear`, unless the baseline already had that test or the old declaration is still there.
- Without a grammar, or for a marker on a whole file, a link has no name. Then only the same file and line are the same link, and a line shift is `link-unclear`.
- Without a test query, two declarations of one name in one file cannot be told apart.
- An item keeps its identity through its MID. Moving an item or the target of its links is no change of its text. Renaming an ID changes the text of each item that links to it.

## Read why a comparison is unavailable

`before` and `after` hold what the baseline and the candidate say.

| Reason | Cause |
| --- | --- |
| `baseline-missing` | The input holds no property of an export, as when it is empty or was filtered with `--id` |
| `baseline-property` | A property is missing or has two values, as when pages of two exports were joined |
| `baseline-truncated` | The input has another number of records than the export stated |
| `baseline-not-complete` | The request does not mark `baseline` complete |
| `baseline-format` | The export has another format version than the rules |
| `baseline-revision` | The export is not of `baseline_revision` |
| `scan-differs` | The two values of `snapshot_scan` differ |
| `baseline-code`, `candidate-code` | A code file could not be [scanned at its configured level](code.mara.md#operations-that-read-code) |
| `baseline-documents`, `candidate-documents` | A document could not be read |
| `baseline-repeated-mid`, `candidate-repeated-mid` | Two items have the MID of the item named |
| `candidate-property` | The request gives none or several values for `snapshot_revision` or `snapshot_scan` |

A page that fails ends the export: a cursor is refused when the project changed. Start the export again.

## What the caller decides

- **The baseline.** Mara compares with the rows it is given. Take them from a revision that was reviewed, and keep them where the change cannot edit them. Run `mara project validate` on both revisions first.
- **The rules and the scan.** A change can weaken `.mara/` itself. The script then ends with `scan-differs`. Review that change, copy one reviewed `.mara/` into disposable checkouts of both revisions and compare these.
- **The checks.** A comparison runs nothing. Run the tests and use the gate [`tests-passed`](results.mara.md#gate-contracts-on-their-tests).
- **The exceptions.** A row says what changed. It does not say whether the maintainer agreed.

A kept marker does not show that the test still checks the same behavior, and an edited requirement or risk that waives nothing gives no row. Read the difference of the documents and tests for both.

## Export rows

`verification-snapshot` returns the rows of one revision. Pass them as they are.

| `record` | Row |
| --- | --- |
| `snapshot` | A property without an item: `format` (1), `revision`, `scan`, `code` and `documents` (`complete` or `incomplete`), and `records`, the number of other rows |
| `item` | A goal, requirement, decision or `verification-gap` risk: its type in `name`, ID, status, required enforcement, place and `revision`. `value` holds its [content revision](rules/index.mara.md#fact-bridge) |
| `link` | A marker of a requirement or decision: the relation in `name`, and the path, line, modules or suites, and name of the declaration |
| `test` | A [test in source](results.mara.md#test-declarations), linked or not |
| `relation` | A relation between two exported items: its name, and the MID of the target in `value` |

An export of a project without items and code has the six properties and `records` 0. It is a valid baseline.

## Requirements

---

<a id="01MAFNKRYEY7TDZ1P74XDVT3JE"></a>

## Export the protections of one revision

| Type | Requirement |
| --- | --- |
| ID | REQ-LEAN-VERIFICATION-SNAPSHOT |
| Status | Accepted |
| Derives from | [REQ-LEAN-ENFORCEMENT](project.mara.md#01M9R71EW5N84CVDX5ZA6DZG5S) |
| Derives from | [REQ-LEAN-CHANGE-IMPACT](project.mara.md#01MAF4NS5NNA0VVWFHBA4XG0FM) |

In a lean project, `verification-snapshot` returns every requirement, decision, goal and `verification-gap` risk, the relations between them, each code link and each test as [rows](#export-rows). The rows also state the revision and scan that the caller names, the number of records, and whether all documents and code were read.

---

<a id="01MAFNKRYENKY82N9BTQ5A7054"></a>

## Name each protection that a change lost

| Type | Requirement |
| --- | --- |
| ID | REQ-LEAN-VERIFICATION-CHANGES |
| Status | Accepted |
| Derives from | [REQ-LEAN-VERIFICATION-SNAPSHOT](#01MAFNKRYEY7TDZ1P74XDVT3JE) |

`verification-changes` compares all items and links of a baseline with the project, deleted ones included. It returns a [row](#act-on-the-outcome) for each lost or retargeted link, weaker required enforcement, removed or retired obligation, and new, wider or changed waiver. The row holds the baseline's identity and place and the candidate's, if any.

---

<a id="01MAFNKRYES66TQ9CSD8WF754F"></a>

## Trace a changed decision to what it governs

| Type | Requirement |
| --- | --- |
| ID | REQ-LEAN-DECISION-CHANGES |
| Status | Accepted |
| Derives from | [REQ-LEAN-VERIFICATION-CHANGES](#01MAFNKRYENKY82N9BTQ5A7054) |
| Derives from | [REQ-LEAN-GROUNDING](project.mara.md#01M9R71EQ863F87PMYD707BSF0) |

For each accepted decision that was changed, retired, removed or detached, `verification-changes` returns a `review` row for each requirement that it governed, with the decision, the item where the change was made and the dependency path. It never reports a changed decision as a lost check.

---

<a id="01MAFNKRYEYAKEX8Q4T1PZH6EF"></a>

## Match a link only when its identity is clear

| Type | Requirement |
| --- | --- |
| ID | REQ-LEAN-LINK-IDENTITY |
| Status | Accepted |
| Derives from | [REQ-LEAN-VERIFICATION-CHANGES](#01MAFNKRYENKY82N9BTQ5A7054) |

A shifted line and an identifiable move of a declaration or item give no finding. A link that could be one of several is `ambiguous`, and neither an unrelated check nor an unchanged number of links hides a lost one.

---

<a id="01MAFNKRYEVJZ9TZRXCX8EMCKQ"></a>

## Never report an incomplete comparison as clean

| Type | Requirement |
| --- | --- |
| ID | REQ-LEAN-COMPARISON-UNAVAILABLE |
| Status | Accepted |
| Derives from | [REQ-LEAN-VERIFICATION-CHANGES](#01MAFNKRYENKY82N9BTQ5A7054) |
| Derives from | [REQ-UNAVAILABLE-NOT-PARTIAL](engine.mara.md#01M7BF6GXSJVVASJ4C8ZGHM909) |

If the baseline is missing, truncated, not marked complete, of another revision, format or scan, or if either side could not read a document or code file, `verification-changes` returns only `unavailable` rows with their reasons. Otherwise it returns one `complete` row besides its findings.

---

## Decisions

---

<a id="01MAFNKRYEVF45WDC0SX4KVNMR"></a>

## Compare an exported baseline in a view

| Type | Decision |
| --- | --- |
| ID | ADR-BASELINE-EXPORT |
| Status | Accepted |
| Justifies | [REQ-LEAN-VERIFICATION-SNAPSHOT](#01MAFNKRYEY7TDZ1P74XDVT3JE) |
| Justifies | [REQ-LEAN-COMPARISON-UNAVAILABLE](#01MAFNKRYEVJZ9TZRXCX8EMCKQ) |

- **Decision** The caller exports the baseline with a query and supplies it as an input. Mara reads no Git history, and the caller chooses which revision it trusts.
- **Decision** The export states its number of records and what was read, so that the comparison finds a lost page without the caller's help. An empty export still has these properties.
- **Decision** One `complete` row says that the comparison was made. An empty result could also be a filtered or failed one.
- **Rejected** A gate. It judges items that a request names, and a deleted item cannot be named.
- **Rejected** Findings beside `unavailable` rows. A caller could take the visible ones for all of them.

---

<a id="01MAFNKRYE16SWS2WJHRW88HN7"></a>

## Take a declaration's file, suite and name as its identity

| Type | Decision |
| --- | --- |
| ID | ADR-LINK-BY-DECLARATION |
| Status | Accepted |
| Justifies | [REQ-LEAN-LINK-IDENTITY](#01MAFNKRYEYAKEX8Q4T1PZH6EF) |

- **Decision** Compare links by the path, suite and name of the declaration within one item and relation. Export unlinked tests too, so that a test the baseline already had is never taken for the old one under a new name.
- **Decision** Compare the text of an item by a hash that leaves out the paths of its links. `item move` rewrites these paths, so `revision` changes when nothing was edited.
- **Rejected** The number of links. Another test keeps it constant.
- **Rejected** The line as part of the identity. Each edit above a test would lose its link.
- **Rejected** A hash of the test's source. Every edit of a test would be a finding, and none says whether it still checks the same behavior.

---

<a id="01MAFNKRYEQDHTJQMVTW66HFXG"></a>

## Follow parents and goals to the decisions that govern

| Type | Decision |
| --- | --- |
| ID | ADR-GOVERNING-BY-ANCESTRY |
| Status | Accepted |
| Justifies | [REQ-LEAN-DECISION-CHANGES](#01MAFNKRYES66TQ9CSD8WF754F) |

- **Decision** Follow `Decomposes`, `Derives from` and `Contributes to` up to the decisions that justify what they reach, and show one shortest path.
- **Rejected** All the context that `grounding` shows. It also follows mitigated and operational risks, which connect requirements that do not depend on each other.
- **Rejected** Every path. Their number grows exponentially with the depth.
