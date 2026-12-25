# Compare revisions

## Find what a change no longer protects

Use this in a [lean project](project.mara.md#ground-a-change-in-a-lean-project) with a [grammar and test query](results.mara.md#test-declarations). `project validate` accepts a requirement while one check is left. The comparison names the check that a change removed.

Export the reviewed revision, then compare the project with it. This Bash script needs `jq` and compares the files of the current directory with their merge base:

```bash
set -euo pipefail

# Every row of a view of the project in directory $1, one JSON list a line.
rows() {
  local project=$1 cursor= page
  shift
  while :; do
    page=$(mara --project "$project" query "$@" --limit 100 --format json ${cursor:+--cursor "$cursor"}) ||
      { echo "$page" >&2; return 1; }
    jq -c '.rows[].values' <<<"$page"
    cursor=$(jq -r '.next_cursor // empty' <<<"$page")
    [ -n "$cursor" ] || return 0
  done
}

base=$(git merge-base origin/main HEAD)
dir=$(mktemp -d)
git worktree add --quiet --detach "$dir/base" "$base"
trap 'git worktree remove --force "$dir/base"' EXIT
mara --project "$dir/base" query execute verification-snapshot \
  --input snapshot_revision="$base" --output "$dir/baseline.json"
rows . view verification-changes \
  --input baseline=@"$dir/baseline.json" --complete baseline --input baseline_revision="$base" \
  --input snapshot_revision="$(git describe --always --abbrev=40 --exclude='*' --dirty)" > "$dir/changes"
cat "$dir/changes"
```

The caller chooses both revisions. Mara computes the [scan hash](#what-the-scan-hash-covers) of each side and compares the two. If Mara 0.4.1-rc.2 or earlier created the project, [update it](#update-an-older-project) first.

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

To find lost tests that no contract links, [compare the tests](#find-lost-tests-that-no-contract-links) with the same baseline.

An affected item keeps the MID and ID of the baseline, also when the candidate deleted it. Do not pass `--id`: it cannot name a deleted item and hides the outcome of the comparison.

## Update an older project

Mara 0.4.1-rc.2 took the scan as an input, `snapshot_scan`. Its rules still work with a later Mara, but they compare only the labels that the caller passes. To have Mara compute the scan, install a later release and update the project:

1. Create a new lean project and take its comparison rules. If you edited `changes.dl`, merge the two files instead.

   ```bash
   new=$(mktemp -d)
   mara --project "$new" project init
   cp "$new/.mara/rules/changes.dl" .mara/rules/changes.dl
   ```

2. Remove `snapshot_scan` from the `inputs` of these three entries in `.mara/config.toml`. If the project lacks an entry, copy it from `$new`, together with `.mara/rules/results.dl` and its entries.

   ```toml
   [queries.verification-snapshot]
   inputs = ["snapshot_revision"]

   [views.verification-changes]
   inputs = ["baseline", "baseline_revision", "snapshot_revision"]

   [views.test-changes]
   inputs = ["baseline", "baseline_revision", "snapshot_revision"]
   ```

3. Run `mara project validate`.
4. Remove `--input snapshot_scan` from your commands. Mara refuses it as `unlisted-input`.
5. Export the baseline again. The views refuse every older export with `baseline-format`.

Merge the update before you compare other changes, because the base needs it too. To compare the update itself, run `cp -r .mara/. "$dir/base/.mara/"` in the script after `git worktree add`.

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

## Find lost tests that no contract links

`test-changes` takes the inputs of `verification-changes` and compares all [tests in source](results.mara.md#test-declarations), linked or not. Add this to the script, after its last `rows` command:

```bash
rows . view test-changes \
  --input baseline=@"$dir/baseline.json" --complete baseline --input baseline_revision="$base" \
  --input snapshot_revision="$(git describe --always --abbrev=40 --exclude='*' --dirty)"
```

Tests are the same when their file, suites and name are. The view returns `unavailable` rows, or one `complete` row and a row for each file, suite and name that has fewer tests than before:

| Change | Outcome | Reported when |
| --- | --- | --- |
| `test-removed` | `loss` | None is left, and no new test could be it |
| `test-reduced` | `loss` | Some of several with that name are left, and no new test could be the missing one |
| `test-moved` | `review` | Exactly one other file gained as many tests of that suite and name |
| `test-unclear` | `ambiguous` | A new test could be the missing one: one of the same file and name, else one of the same name, else one of the same file |
| `test-shortfall` | `loss` | More `test-unclear` tests of one name, or of one file, are missing than new tests could replace |

| Column | Holds |
| --- | --- |
| `before`, `before_suite`, `before_path`, `before_line` | The name, suites, file and first line in the baseline |
| `before_count`, `kept_count` | The number of such tests in the baseline, and how many are still there |
| `after`, `after_suite`, `after_path`, `after_line`, `after_count` | The test that it could be now. With several candidates, only the name or file that they share with it |
| `candidates` | The number of new tests, by file, suite and name, that it could be |

- In the `complete` row, `before` and `after` hold the two revisions, `before_count` and `after_count` the number of all tests. Two zeros mean that Mara found no test on either side.
- Several `test-unclear` rows can name the same new test, which replaces at most one of them. After five tests of a file gave way to one new test, the view has five such rows and a `test-shortfall`.
- A `test-shortfall` row names no test. `before` or `before_path` holds the shared name or file, `before_count` the number of missing tests, `after_count` the number of new ones, and `candidates` how many files, suites and names these have.
- A replaced test in the same file is `test-unclear`, although the number of tests stayed the same. A new test in another file with another name does not explain a loss.
- A shifted line and a new test give no row.
- The view reads source and says nothing about execution. A moved test is `review` because the runner may not find it in its new file. Look for `not_run` in [`test-execution`](results.mara.md#see-the-results-of-every-test) with a complete report of the candidate.
- A test that keeps its name can check less than before. Read its difference.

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
| `baseline-format` | The export has [another format version](#export-rows) than the rules. Export the baseline again |
| `baseline-revision` | The export is not of `baseline_revision` |
| `scan-differs` | The Mara release, `.mara/` or a `.gitignore` pattern is not the same on both sides, so the [scan hashes](#what-the-scan-hash-covers) differ. The rows below say what changed |
| `scan-input-modified` | A version or setting has another value, as `code.languages.rust.include = ["src/**/*.rs"]`, or a file has other contents. For a file, `before` and `after` hold `schema`, `program` or `gitignore`, with the path beside them |
| `scan-input-added`, `scan-input-removed` | Only the candidate or only the baseline has the version, setting or file. The columns of the other side are empty |
| `scan-cause-unknown` | The baseline does not list its scan inputs, lost rows or has another format, so Mara names no change. Export the baseline again |
| `baseline-code`, `candidate-code` | A code file could not be [scanned at its configured level](code.mara.md#operations-that-read-code) |
| `baseline-documents`, `candidate-documents` | A document could not be read, as one that is not UTF-8. There is a row for each, with the diagnostic code in `before` or `after` and the document's path and line beside it. Repair it, then export or compare again |
| `baseline-repeated-mid`, `candidate-repeated-mid` | Two items have the MID of the item named |
| `candidate-property` | The request gives none or several values for `snapshot_revision` |

If a tool added a `.gitignore` file, ignore its directory in the root `.gitignore` of both sides. For example, `python3 -m venv .venv` writes `.venv/.gitignore`, which Mara reads when a code pattern such as `**/*.mjs` reaches `.venv/`. For a change of `.mara/`, [compare both revisions under one version of it](#what-the-caller-decides).

A page that fails ends the export: a cursor is refused when the project changed. Start the export again.

## What the scan hash covers

The hash stands for the scan inputs. They decide which items, links and tests Mara finds in the documents and code:

| Input | What counts |
| --- | --- |
| Mara | The release, and the versions of its document parser, its code scanner and this hash |
| `.mara/config.toml` | Every setting, with the pins of grammars and test queries. The order of the languages counts, because the first one that matches a file reads it. Comments and layout do not count |
| The schema and each declared program | The path and the contents, comments included |
| Each `.gitignore` file in a [directory that Mara lists](engine.mara.md#project-inputs) | The directory and the patterns in their order. Comments and blank lines do not count, and a file without patterns is no input |

- The project's path, the revision that the caller names, and the documents and code do not count. The same `.mara/` and `.gitignore` files give the same hash in every checkout.
- Each Mara release has another hash. Export the baseline with the release that compares it.
- No request can supply the hash. A program reads it from [`scan_hash`, and the inputs from `scan_input`](rules/index.mara.md#fact-bridge).

## What the caller decides

- **The baseline.** Mara compares with the rows it is given. Take them from a revision that was reviewed, and keep them where the change cannot edit them. Run `mara project validate` on both revisions first.
- **The rules.** The view runs the rules of the candidate. A change of `.mara/` ends in `scan-differs`, unless it also edits the rule that says so. Review every change of `.mara/` and `.gitignore` files. Then copy one reviewed version of them into disposable checkouts of both revisions and compare these.
- **The checks.** A comparison runs nothing. Run the tests and use the gate [`tests-passed`](results.mara.md#gate-contracts-on-their-tests).
- **The exceptions.** A row says what changed. It does not say whether the maintainer agreed.

A kept marker does not show that the test still checks the same behavior, and an edited requirement or risk that waives nothing gives no row. Read the difference of the documents and tests for both.

## Export rows

`verification-snapshot` returns the rows of one revision. Pass them as they are.

Format 3 needs a Mara later than 0.4.1-rc.2, whose [`mara.dl`](rules/index.mara.md#fact-bridge) lacks `scan_hash`. The views refuse the older formats as a baseline:

- In format 2, which 0.4.1-rc.2 writes, `scan` is a label that the caller chose. It can equal the hash and stand for another scan.
- Format 1, which 0.4.1-rc.1 writes, also calls documents complete that were not UTF-8, and holds identical tests of one line once.

| `record` | Row |
| --- | --- |
| `snapshot` | A property without an item: `format` (3), `revision`, `scan` (the [scan hash](#what-the-scan-hash-covers)), `code` and `documents` (`complete` or `incomplete`), and `records`, the number of other rows |
| `item` | A goal, requirement, decision or `verification-gap` risk: its type in `name`, ID, status, required enforcement, place and `revision`. `value` holds its [content revision](rules/index.mara.md#fact-bridge) |
| `link` | A marker of a requirement or decision: the relation in `name`, and the path, line, modules or suites, and name of the declaration |
| `test` | A [test in source](results.mara.md#test-declarations), linked or not: `own` or `derived` in `name`. `value` numbers the tests with the same line, suites and name from 1 |
| `unread` | A document that could not be read, or a directory or `.gitignore` file that could hide one: the diagnostic code in `name`, and its path and line |
| `relation` | A relation between two exported items: its name, and the MID of the target in `value` |
| `snapshot-version`, `snapshot-setting`, `snapshot-file` | A [scan input](#what-the-scan-hash-covers). `name` holds what has the version, the setting's key, or `schema`, `program` or `gitignore`. `value` holds the value as TOML, or a hash of what counts of the file, and `path` the file |

An export of a project without items and code has the six properties and the scan inputs. It is a valid baseline.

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

In a lean project, `verification-snapshot` returns every requirement, decision, goal and `verification-gap` risk, the relations between them, each code link and each test, identical ones too, as [rows](#export-rows). The rows also state the revision that the caller names, the [scan hash](#01MAJ7XR48A5434F1TYZW8X9JA) that Mara computes with each input that it covers, the number of records, whether all documents and code were read, and why a document was not.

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

<a id="01MAGVTV2Q27G6K5JC1CFTWJWH"></a>

## Name each test that a change lost

| Type | Requirement |
| --- | --- |
| ID | REQ-LEAN-TEST-CHANGES |
| Status | Accepted |
| Derives from | [REQ-LEAN-VERIFICATION-SNAPSHOT](#01MAFNKRYEY7TDZ1P74XDVT3JE) |

`test-changes` returns a [row](#find-lost-tests-that-no-contract-links) for each file, suite and name of which the project has fewer tests than the baseline, whether a contract links them or not. Neither a new test nor an unchanged number of tests hides one. A move that is clear is `review` and never dropped, and a loss that new tests could explain is `ambiguous`. When more tests are missing than new ones could replace, a `loss` row says so.

---

<a id="01MAFNKRYEVJZ9TZRXCX8EMCKQ"></a>

## Never report an incomplete comparison as clean

| Type | Requirement |
| --- | --- |
| ID | REQ-LEAN-COMPARISON-UNAVAILABLE |
| Status | Accepted |
| Derives from | [REQ-LEAN-VERIFICATION-CHANGES](#01MAFNKRYENKY82N9BTQ5A7054) |
| Derives from | [REQ-UNAVAILABLE-NOT-PARTIAL](engine.mara.md#01M7BF6GXSJVVASJ4C8ZGHM909) |

If the baseline is missing, truncated, not marked complete, of another revision, format or scan, or if either side could not read a document or code file, `verification-changes` and `test-changes` return only `unavailable` rows with their reasons. For a document they name its path and line. Otherwise each returns one `complete` row besides its findings.

---

<a id="01MAJ7XR48A5434F1TYZW8X9JA"></a>

## Give each scan one hash that no caller sets

| Type | Requirement |
| --- | --- |
| ID | REQ-SCAN-HASH |
| Status | Accepted |
| Derives from | [REQ-LEAN-COMPARISON-UNAVAILABLE](#01MAFNKRYEVJZ9TZRXCX8EMCKQ) |

Mara gives a program one hash of [what decides](#what-the-scan-hash-covers) which items, code links and tests it finds. A change to any of these inputs changes the hash. Another project path or an edit of documents, code or tests keeps it, and no request can supply it.

---

<a id="01MAJBPJJ7424TQ6Y8HKVCK8F9"></a>

## Name each input that made two scans differ

| Type | Requirement |
| --- | --- |
| ID | REQ-SCAN-CHANGES |
| Status | Accepted |
| Derives from | [REQ-LEAN-COMPARISON-UNAVAILABLE](#01MAFNKRYEVJZ9TZRXCX8EMCKQ) |
| Derives from | [REQ-SCAN-HASH](#01MAJ7XR48A5434F1TYZW8X9JA) |

When `verification-changes` or `test-changes` returns `scan-differs`, it also returns an `unavailable` [row](#read-why-a-comparison-is-unavailable) for each [scan input](#what-the-scan-hash-covers) that was added, removed or modified. The row holds the old and new values of a version or setting, or the path of a schema, program or `.gitignore` file. If the baseline does not hold all its scan inputs, one row says that the cause is unknown, and no row names an input.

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

<a id="01MAGVTV8KEFRS6ZESNCH7EE0D"></a>

## Compare tests by the number of each name in a file

| Type | Decision |
| --- | --- |
| ID | ADR-TESTS-BY-COUNT |
| Status | Accepted |
| Justifies | [REQ-LEAN-TEST-CHANGES](#01MAGVTV2Q27G6K5JC1CFTWJWH) |
| Justifies | [REQ-LEAN-VERIFICATION-SNAPSHOT](#01MAFNKRYEY7TDZ1P74XDVT3JE) |

- **Decision** Count the tests of each file, suite and name on both sides. The export numbers identical tests of one line, so that each has a row, and `mara.dl` gives them in a relation of its own, because a new column would break programs that read `test_declaration`.
- **Decision** Report a clear move as `review`. After a file was renamed to a name that its runner ignores, both tests of it were still in source and none ran.
- **Decision** Give each lost test one row. With several candidates it holds their number, because naming each pair would grow with the square of a renamed file.
- **Decision** Compare the numbers of missing and new tests in a row of its own. Without it, one new test turned the loss of every other test of its file into `ambiguous`.
- **Decision** Refuse an export of format 1 as a baseline. It cannot show whether it left out a document or an identical test.
- **Rejected** The column of a test as part of its identity. Text added before it on its line would lose the test.
- **Rejected** Rows in `verification-changes`. Its rows are about contracts, and callers already decide by them.
- **Rejected** A verdict on moves. Which files a runner reads and who accepts a move is the policy of a project.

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

---

<a id="01MAJ7XR8WYG9STNXWCF16WFAK"></a>

## Compute the scan hash in the engine

| Type | Decision |
| --- | --- |
| ID | ADR-SCAN-HASH |
| Status | Accepted |
| Justifies | [REQ-SCAN-HASH](#01MAJ7XR48A5434F1TYZW8X9JA) |

- **Decision** The engine computes the hash and supplies it as a fact. Callers had to guess the inputs: two of them gave one scan different labels, and a label without the schema and rules reported `complete` after either changed.
- **Decision** Cover the release version of Mara besides the versions of its parser and scanner. Changes to what a grammar finds have landed without a new scanner version, and a baseline can outlive the release that wrote it. Each release therefore needs a new baseline.
- **Decision** Cover every setting of the configuration as Mara reads it, and the patterns of a `.gitignore` file. Comments and layout of either are no input. The schema and the programs count by their contents.
- **Decision** Refuse `snapshot_scan` as an input that the entry does not list. A label that was accepted and ignored would hide that it has no effect.
- **Decision** Give the export a new format version. A label in a baseline of format 2 can equal the hash and still stand for another scan.
- **Rejected** A fact named `snapshot_scan`. Projects of 0.4.1-rc.2 declare that relation, and Mara refuses a program that declares a relation of `mara.dl`.
- **Rejected** The key of the document snapshot. It changes with each edit of a document.
- **Rejected** The hash of the loaded grammars. A grammar that is missing on one machine already leaves the code incomplete.

---

<a id="01MAP8S3DJWQCKG6EYKYK39CPM"></a>

## Raise the scanner version once between stable releases

| Type | Decision |
| --- | --- |
| ID | ADR-SCANNER-VERSION |
| Status | Accepted |
| Justifies | [REQ-SCAN-HASH](#01MAJ7XR48A5434F1TYZW8X9JA) |

- **Decision** A change to what the scan gives raises `SCANNER_VERSION` by one only while it still equals that of the last stable release. Later changes before the next stable release leave it as it is, and prereleases do not count as stable.
- **Decision** Go back from 11 to 4, because 0.4.0 holds 3. Mara only compares the version for equality and writes no key that contains it to disk. No release has exported a scan hash that covers it, so a number can be used again.
- **Decision** Accept that a page cursor can outlive its build. The cursor of a result that reads code covers the version. If another build has the same version but scans differently, it can resume that cursor and skip or repeat a record, where it would otherwise refuse the cursor as stale. Start the pages again after changing the build.
- **Decision** Accept that two builds between stable releases can scan differently and still report the same release and scanner version. This holds for two builds of `main`, and for a build of `main` and the published prerelease with the same version. A baseline of one then passes for the other until the next release. [ADR-SCAN-HASH](#01MAJ7XR8WYG9STNXWCF16WFAK) already asks for a new baseline with each release.
- **Rejected** A new version for each change to the scan. Eight changes after 0.4.0 took it from 3 to 11.

---

<a id="01MAJBPJSHV6J4VRGQQGATK7WJ"></a>

## Compute the scan hash from the inputs that the export lists

| Type | Decision |
| --- | --- |
| ID | ADR-SCAN-INPUTS |
| Status | Accepted |
| Justifies | [REQ-SCAN-CHANGES](#01MAJBPJJ7424TQ6Y8HKVCK8F9) |
| Justifies | [REQ-SCAN-HASH](#01MAJ7XR48A5434F1TYZW8X9JA) |

- **Decision** The engine lists each scan input once, hashes that list and supplies both as facts. Two lists with different hashes therefore always differ in a row that explains the mismatch.
- **Decision** Give a version or setting with its value, and a file with its path and a hash of what counts. A program can be long, and the caller has both revisions to compare it.
- **Decision** Name no input when the baseline lacks the list, lost rows or has another format. Each missing row would look like an added input.
- **Decision** Keep format 3 of the export. No release has written it. Development builds after 0.4.1-rc.2 wrote it without the list and with another hash, so their baselines give `scan-cause-unknown`.
- **Rejected** A second function that lists the inputs beside the one that hashes them. A setting that only the hash covers would leave a mismatch without a cause.
- **Rejected** A row for each pattern of a list. The order of patterns and languages counts too, and a changed order would add or remove none of them.
