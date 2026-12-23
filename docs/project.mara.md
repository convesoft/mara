# Project and schema

## Initialize a project

Run `mara project init` in the working directory or `mara --project <path> project init` to select another directory. Mara creates missing directories and resolves links in the root path.

| Template | Files |
| --- | --- |
| `lean` (default) | `.mara/schema.toml` with Goal, Requirement, Decision and Risk, `.mara/rules/invariants.dl` for [REQ-LEAN-ENFORCEMENT](#01M9R71EW5N84CVDX5ZA6DZG5S), `.mara/rules/grounding.dl` for [REQ-LEAN-GROUNDING](#01M9R71EQ863F87PMYD707BSF0), `.mara/rules/results.dl` for [test results](results.mara.md), `.mara/rules/changes.dl` for [comparing revisions](comparison.mara.md), `.mara/config.toml` |
| `engineering` | `.mara/schema.toml`, the vocabulary of [Types and relations](template/vocabulary.mara.md#types-and-relations), the programs `.mara/rules/knowledge.dl`, `.mara/rules/readiness.dl` and `.mara/rules/risk-matrix.dl` ([Queries](template/readiness.mara.md#queries)), `.mara/config.toml` |
| `empty` | `.mara/schema.toml`, with the statuses `draft`, `accepted` and `retired` and no type or relation; `.mara/config.toml` |

Both rule templates register error invariants, queries, and views over `.mara/rules/*.dl`. Lean registers the gate [`tests-passed`](results.mara.md#gate-contracts-on-their-tests), engineering its [readiness gates](template/readiness.mara.md). Each template writes the configuration last. The result lists `created` paths relative to the project root in write order.

- Before writing, Mara reports `legacy-project` for a 0.3.0 project, `symbolic-link` for a linked `.mara`, or `existing-file` for conflicting paths. Each diagnostic names the path at line 1.
- Before the first rename, failure removes newly created directories that are still empty. After a partial write, inspect the reported files before removing them and retrying. Mara refuses to overwrite them.

### Ground a change in a lean project

1. Run `mara schema list`. Use `mara schema get requirement` and `mara schema get verifies` to inspect fields and endpoints.
2. [Configure each code language](code.mara.md#index-code-comments). The generated examples are comments. Files outside the configured patterns contribute no markers.
3. Link a requirement to an accepted goal with `Contributes to`. Other accepted bases are a parent requirement through `Decomposes` or `Derives from`, a risk through `Mitigates`, or a decision that `Justifies` the requirement.
4. Put `// @mara implements REQ-LOGIN` on the implementation boundary and `// @mara verifies REQ-LOGIN` on the test that checks it. Use the language's configured comment prefix. Only an automated check counts as proof.
5. Inspect the views and run `mara project validate`. Follow `--cursor` until each result ends.

```sh
mara query view file-grounding --input path=src/
mara query view grounding --id REQ-LOGIN
mara query execute enforcement-links --id REQ-LOGIN
mara query view enforcement-map
```

`grounding` follows parents, goals, governing decisions, and active risks. `file-grounding` starts from code links under a path. If an expected item is missing, check `relation list REQ-LOGIN` and the language patterns. An incomplete index cannot establish coverage.

Requirements need a check by default. On a decision, set `Enforcement` to `Behavioral` to require either check. For either type, `Structural` requires `@mara enforces` on a type boundary, lint, or CI check that prevents the violation.

Inspect the paths and lines returned by `enforcement-links` to confirm that the checks exercise the obligation. For a deliberate gap, record an accepted risk with `Kind` set to `verification-gap` and `Threatens` pointing to the exact obligation. A separate accepted decision must link to that risk with `Accepts`. An operational risk grants no waiver.

### Select checks for changed paths

Use the lean views after [configuring code indexing](code.mara.md#index-code-comments). For an existing project, check `mara query list`. If the views are absent, initialize a separate directory and merge the new view entries and grounding rules into your project.

Suppose `src/login.rs` implements `REQ-LOGIN` and `src/reset.rs` implements `REQ-RESET`. Two tests in `src/auth_tests.rs` verify login. One also verifies reset. Save `[["src/login.rs"], ["src/reset.rs"]]` as `paths.json`.

```sh
mara query view affected-tests --input path=@paths.json --format json
mara query view change-impact --input path=src/login.rs --id REQ-LOGIN
mara query execute enforcement-links --id REQ-LOGIN
```

The first request returns two rows for `src/auth_tests.rs`, one for `REQ-LOGIN` and one for `REQ-RESET`. If `src/backup.rs` also implements login, the second request shows its location. The last request shows both login checks separately.

| View | Columns after the affected contract's MID and ID |
| --- | --- |
| `affected-tests` | Path of each file with a behavioral check, including changed files |
| `affected-enforcement` | Path of each file with a structural check, including changed files |
| `affected-risks` | Risk ID, risk status and grounding detail for each threat and accepting decision |
| `verification-gaps` | Required enforcement and [gap state](#01MAF4P61SWG9266HQETRNQG95) |
| `change-impact` | Path, line and declaration of each implementation outside the input paths |

- Supply `path` once. Use a repo-relative file, a directory with or without a trailing slash, or a [batch of one-column rows](rules/index.mara.md#inputs-a-request-supplies). Leading `./` prefixes are ignored. Both `.` and `./` select the whole project.
- Each `implements`, `verifies` or `enforces` marker on a matched path selects its draft or accepted requirement or decision. Repeat `--id` to keep specific contracts. Overlapping paths do not repeat rows.
- Only the risk view expands the selection through grounding. It follows threats to ancestors, goals and governing decisions, including those reached through mitigations. Retired risks are excluded.
- Read `rows[].values` in `query.columns` order and follow every `next_cursor`. An empty batch or no matches returns `rows: []`. Inspect diagnostics before relying on an empty result. An unreadable file can hide the link that would select a contract.

Combine the linked files with the runner's dependency selection. Keep the native selection when Mara finds nothing. Deduplicate equivalent checks per project runner and preserve any separate regression test. If the native selection is inconclusive, run the full suite.

A marker records a link. Only the runner can establish which checks ran and passed. With nextest, [match its report](results.mara.md) to the linked tests. Run linked checks separately if the runner cannot confirm their execution. Report checks that cannot run as missing evidence. A failed command blocks success.

These views see one revision. To find a check that a change removed, [compare it with a reviewed one](comparison.mara.md). To see the results of tests that no contract links, use [`test-execution`](results.mara.md#see-the-results-of-every-test).

## Project configuration

- The configuration is `.mara/config.toml`. The directory that contains `.mara/` is the project root.
- It declares every input by a path or pattern relative to the project root: document include patterns, the schema, Soufflé programs, and code languages with their include patterns, comment prefixes and optional pins of a grammar (version, checksum and, for a given repository, the repository) and a test query (commit and checksum) and whether to [keep them](code.mara.md#update-pins), in the optional `[code]` that [Index code comments](code.mara.md#index-code-comments) defines.
- A directory below the project root whose `.mara/` holds `config.toml` or `project.toml` is the root of another project. Nothing below it is an input, even where a pattern matches. A `config.toml` outside a `.mara/` directory makes no project.
- `project init` writes a template's configuration, schema and programs ([Initialize a project](#initialize-a-project)).
- The configuration and the schema are TOML. Each carries its own `format_version`, starting at 1. The configuration also holds the version of the document syntax, `[documents] format_version`.
- An unknown setting is an error.
- `.mara/project.toml` without `.mara/config.toml` marks a 0.3.0 project. Every operation except the conversion ([REQ-CONVERT-DIRECTIVE-CORPUS](migration.mara.md#01M7BF6H30RYJTH5Z2YERBJ690)) refuses it and names the conversion.
- Selection starts at the working directory and stops at the nearest directory, itself included, whose `.mara/` holds an entry named `config.toml` or `project.toml`. `--project` names that directory itself, relative to the working directory, and is not searched from. A directory that cannot be examined stops the search with an error, at line 1 of its configuration when its `.mara` is the cause. The project root is the selected directory with symlinks resolved.
- Every setting of the example is required. Until 0.4.0, a setting the binary does not implement yet is unknown; adding it keeps `format_version` 1.
- A path or pattern is relative to the project root, with `/` between non-empty parts and no `.` or `..` part. Loading checks nothing else of a pattern. In a pattern, a part `**` matches any number of path parts, none included; in any other part, `*` matches any run of characters, `?` one character, and every other character itself, so no pattern is invalid. Unlike 0.3.0, braces and character classes are no syntax: `{`, `}`, `[` and `]` match themselves.
- Mara follows no symbolic link in a project's own files. Loading refuses `.mara`, `.mara/config.toml` or a component of the schema path that is a symbolic link, with `symbolic-link` at line 1 of the configuration for the first two and at the line that names the schema otherwise. The ancestor search, `--project` and the check below refuse a `.mara` that is a symbolic link the same way; none follows or skips it. The rule is checked on the path as it is when Mara reads it; a process that changes the project's files during a load is outside what it covers.
- A schema path, as written, with a component that is another project's root is `outside-project` at the line that names it, and the schema is not read.
- Every operation that reads documents or the schema, except validation, refuses a project whose configuration or schema has an error and reports those diagnostics. `prime`, `project init` and `project convert` are unaffected.
- A `format_version` other than 1 is an error, and nothing else in its file, or in `[documents]`, is read. A missing `format_version` is an error, and the rest of its file or table is read as version 1. Any other problem leaves out only the setting it concerns.
- A configuration or schema that cannot be read is reported at line 1 of the configuration, or at the line that names the schema. Problems of selection, configuration and schema, and of the input inventory, have these codes ([Diagnostics](validation.mara.md#diagnostics)). The inventory reports at the path of the input concerned, at the line [Project inputs](engine.mara.md#project-inputs) gives:

| Code | Problem | Reported by |
| --- | --- | --- |
| `no-project` | No project root at or above the working directory | Selection |
| `not-a-project` | `--project` names a directory whose `.mara/` holds no `config.toml` | Selection |
| `legacy-project` | The selected directory is the root of a 0.3.0 project | Selection |
| `io-error` | A file or directory cannot be read; in the inventory, also an input or `.gitignore` that is not a regular file, or a name that is not UTF-8; in a write, a file that cannot be written | Selection, loading, inventory, writes |
| `outside-project` | The schema path enters another project's root | Loading |
| `symbolic-link` | `.mara`, the configuration or a component of the schema path is a symbolic link; in the inventory, a matched document, a `.gitignore` or a subdirectory's `.mara`; in a write, a file it writes or a directory above it ([Write procedure](authoring/writes.mara.md#write-procedure)) | Selection, loading, inventory, writes |
| `unsupported-gitignore` | A `.gitignore` the `ignore` crate cannot take: a line that is not UTF-8, or patterns it cannot compile | Inventory |
| `toml-syntax` | The configuration or schema is not UTF-8 TOML | Loading |
| `unsupported-format-version` | A `format_version` other than 1 | Loading |
| `unknown-key` | A key the format does not define | Loading |
| `missing-key` | A required key is absent | Loading |
| `invalid-value` | A value of the wrong type or form | Loading |
| `duplicate-name` | A name repeated where it must be unique | Loading |
| `undeclared-type` | A relation names a type the schema does not declare | Loading |
| `reserved-name` | A type named `code`, or a field or relation named `type`, `id` or `status` | Loading |

```toml
format_version = 1
schema = ".mara/schema.toml"

[documents]
format_version = 1
include = ["docs/**/*.mara.md"]
```

## Schema file

| Declaration | Holds |
| --- | --- |
| Schema | Format version; the `Status` values, one list for every type |
| Type | Name, ID prefix, description, fields |
| Field | Name, value kind (`text` or `enum`), allowed values, required, repeatable |
| Relation | Forward name, inverse name, description, allowed target types per source type, same-type constraint, acyclic constraint |

- The source `code` in a relation's targets stands for code markers ([Index code comments](code.mara.md#index-code-comments)). No type may be named `code`.
- "Type" replaces the term "flavour" used before v0.4.0.
- `types`, `relations`, `fields` and the flags `required`, `repeatable`, `same_type` and `acyclic` are optional; a flag defaults to `false`. Every other key of the example is required. A description is not empty.
- Every name, statuses and values included, is lowercase ASCII letters and digits in parts joined by single `_` or `-`. An ID prefix is uppercase letters and digits in parts that each end with `-` ([Human-readable IDs](identity.mara.md#human-readable-ids)).
- No field or relation name, forward or inverse, is `type`, `id` or `status`. Forward and inverse names are all distinct, and no field has the name of a relation its type is a source of.
- `statuses`, the `values` of a field and the targets of a source each list at least one name, none twice, and `targets` names at least one source. A repeated entry is reported at its later occurrence, whether or not it is otherwise valid. Only an `enum` field has `values`.
- Every target is a declared type. With `same_type`, a source lists only its own type, and `code` is no source.
- A schema with errors still loads: each invalid declaration, or invalid part of one, is left out once its other parts are checked.
- Declared names are collected as written before declarations are checked, so a collision is reported whether or not its declarations are kept, at its later occurrence in the file. An inverse name that repeats a relation name or an earlier inverse name is left out, and so is a field with the name of a relation its type is a source of.

A custom schema can declare its own types and relations.

```toml
format_version = 1
statuses = ["draft", "accepted", "retired"]

[types.need]
id_prefix = "NEED-"
description = "A stakeholder capability, condition or result."

[types.requirement]
id_prefix = "REQ-"
description = "One precise, necessary, verifiable obligation."

[types.risk]
id_prefix = "RISK-"
description = "An uncertain cause with an adverse consequence."

[types.risk.fields.likelihood]
kind = "enum"
values = ["rare", "unlikely", "possible", "likely", "almost-certain"]

[types.term]
id_prefix = "TERM-"
description = "A canonical definition whose ambiguity affects engineering work."

[types.term.fields.aliases]
kind = "text"
repeatable = true

[relations.satisfies]
inverse = "satisfied_by"
description = "The source is intended to fulfil the target."
targets = { requirement = ["need"] }

[relations.implements]
inverse = "implemented_by"
description = "Code realizes the target."
targets = { code = ["requirement"] }

[relations.supersedes]
inverse = "superseded_by"
description = "The source replaces the target."
targets = { need = ["need"], requirement = ["requirement"] }
same_type = true
acyclic = true
```

## Requirements

---

<a id="01M7BF6H8ND7YSXFMWCM0KXAAY"></a>

### Each operation runs against one project

| Type | Requirement |
| --- | --- |
| ID | REQ-ONE-PROJECT-PER-OPERATION |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

An operation uses the nearest ancestor directory that holds a project configuration, or the directory given by `--project`. It never combines projects.

---

<a id="01M7BF6H8Z02SNKXD2XPGVD87M"></a>

### Initialize a project from a template

| Type | Requirement |
| --- | --- |
| ID | REQ-PROJECT-INIT |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

In the current or a named directory, `project init` writes the same files in the same order with no template as with `--template lean`. The caller can also select `engineering` or `empty`. Mara refuses to overwrite an existing file and reports every file it creates.

---

<a id="01M9R71EW5N84CVDX5ZA6DZG5S"></a>

### Check accepted requirements and decisions in lean projects

| Type | Requirement |
| --- | --- |
| ID | REQ-LEAN-ENFORCEMENT |
| Status | Accepted |
| Decomposes | [REQ-PROJECT-INIT](#01M7BF6H8Z02SNKXD2XPGVD87M) |

With a complete code index, lean validation requires `enforces` or `verifies` for each accepted requirement and each accepted decision with behavioral enforcement. Structural enforcement requires `enforces`, and decisions without an enforcement field need no check. Only an accepted `verification-gap` risk can waive a check, and only if it threatens the item and an accepted decision distinct from the item accepts the risk.

---

<a id="01M9R71EQ863F87PMYD707BSF0"></a>

### Find the items that govern a change

| Type | Requirement |
| --- | --- |
| ID | REQ-LEAN-GROUNDING |
| Status | Accepted |
| Decomposes | [REQ-PROJECT-INIT](#01M7BF6H8Z02SNKXD2XPGVD87M) |
| Contributes to | [GOAL-BOUNDED-CONTEXT](product.mara.md#01M7BF6H5B5Q7V0GB9CFXF1KJ8) |

In a lean project, `grounding` shows a requirement or decision and its governing items. With code indexing enabled, `file-grounding` shows that context for the items linked from a file or directory. The `enforcement-map` view shows the required and observed checks, marker counts and waiver status for each non-retired requirement and decision.

---

<a id="01MAF4NS5NNA0VVWFHBA4XG0FM"></a>

### Find checks and other implementations for changed paths

| Type | Requirement |
| --- | --- |
| ID | REQ-LEAN-CHANGE-IMPACT |
| Status | Accepted |
| Derives from | [REQ-LEAN-GROUNDING](#01M9R71EQ863F87PMYD707BSF0) |

Each non-retired requirement or decision linked from any input path is an affected contract. For each contract, `affected-tests` lists each file with a `verifies` link once and `affected-enforcement` does the same for `enforces`. The `change-impact` view lists each `implements` location outside all input paths for that contract.

---

<a id="01MAF4P5SX6NBYNC4GDZ30273K"></a>

### Trace risks to affected contracts

| Type | Requirement |
| --- | --- |
| ID | REQ-LEAN-AFFECTED-RISKS |
| Status | Accepted |
| Derives from | [REQ-LEAN-CHANGE-IMPACT](#01MAF4NS5NNA0VVWFHBA4XG0FM) |

For each affected contract, `affected-risks` returns the active risks in its grounding context. Each row identifies the contract, risk, status, threatened item and any accepting decision.

---

<a id="01MAF4P61SWG9266HQETRNQG95"></a>

### Distinguish missing checks from incomplete scans

| Type | Requirement |
| --- | --- |
| ID | REQ-LEAN-VERIFICATION-GAPS |
| Status | Accepted |
| Derives from | [REQ-LEAN-CHANGE-IMPACT](#01MAF4NS5NNA0VVWFHBA4XG0FM) |
| Derives from | [REQ-LEAN-ENFORCEMENT](#01M9R71EW5N84CVDX5ZA6DZG5S) |

For each affected accepted contract without a waiver or a sufficient check, `verification-gaps` returns the required enforcement and one outcome. The outcome is `missing` if the code scan is complete and `unavailable` otherwise. Decisions without an enforcement field have no obligation.

---

<a id="01M7BF6H97RDY6XY07F5SC4777"></a>

### The project's schema defines the vocabulary

| Type | Requirement |
| --- | --- |
| ID | REQ-SCHEMA-DEFINES-VOCABULARY |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

Types, fields, allowed values and relations come only from the project's schema. Mara builds in only the `Type`, `ID` and `Status` keys.

---

<a id="01M7BF6H9F8E7RB3XBSE0EKAR3"></a>

### Inspect the schema

| Type | Requirement |
| --- | --- |
| ID | REQ-SCHEMA-INSPECTION |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

Schema inspection lists the types and relations and returns each one's description, ID prefix, fields and endpoints.

---

## Decisions

---

<a id="01MAF4P6E6QEAZ2G6CDZK3VS4R"></a>

### Select check files by contract

| Type | Decision |
| --- | --- |
| ID | ADR-LEAN-CHECK-FILES |
| Status | Accepted |
| Justifies | [REQ-LEAN-CHANGE-IMPACT](#01MAF4NS5NNA0VVWFHBA4XG0FM) |

- **Decision** Use a contract and file pair for check selection. Keep the contract first so callers can filter by ID and explain why they selected a shared file.
- **Rejected** A row per marker repeats files for runners that take paths. Callers that need individual declarations can query `enforcement-links`.
- **Rejected** A single row per file loses the other contracts that the file checks.
