# Rules

Run `mara query list` to find the project's checks and their inputs. In a lean project, try `mara query execute requirement-basis --id REQ-APPROVAL` after [linking a requirement](../authoring/index.mara.md#link-a-requirement-to-a-goal). The row identifies the goal, the relation, and the goal's status.

## Edit Soufflé rules

Editor support for `.dl` files comes from the community. The VS Code extensions can lag behind Soufflé. Run `mara project validate` to check your programs against [Mara's restrictions](#admitted-program-profile).

| Editor | Tool | Last Marketplace update |
| --- | --- | --- |
| VS Code | [`W4RH4WK.souffle-syntax`](https://marketplace.visualstudio.com/items?itemName=W4RH4WK.souffle-syntax) for syntax highlighting | 2018 |
| VS Code | [`i-daridis.souffle-lang-server`](https://marketplace.visualstudio.com/items?itemName=i-daridis.souffle-lang-server) for a language server | 2023 |
| Editors with Tree-sitter | [`tree-sitter-souffle` grammar](https://github.com/langston-barrett/tree-sitter-souffle) | Not applicable |

## Rule reference

| Page | Holds |
| --- | --- |
| [Rule evaluation](evaluation.mara.md) | Running Soufflé, limits, faults, explanations |
| [Rules decisions](decisions.mara.md) | Soufflé, program profile, consumers, fact bridge, gates |

## Programs and their consumers

One program's output relations serve several consumers; presentation never defines different facts.

| Consumer | Configuration entry | Effect |
| --- | --- | --- |
| Query | Program and relation | Returns the output rows |
| View | Program and relation | Renders the same rows |
| Invariant | Program, relation, severity and message | Evaluated by validation; an error-severity failure makes documentation invalid |
| Gate | Program; subject, condition and unavailable relations | Judges the items a request names ([Gate scope and outcome](#gate-scope-and-outcome)); never changes documentation validity |

- Every entry has a name and a description, and lists the inputs a request must supply ([Inputs a request supplies](#inputs-a-request-supplies)). `query list` shows them all.
- `[rules] programs` lists the patterns that declare program files ([Project configuration](../project.mara.md#project-configuration)); the line of the first pattern that matches a file declares it. `time_limit_seconds`, optional, from 1 to 3600, sets the time limit ([REQ-EVALUATION-TIME-LIMIT](evaluation.mara.md#01M7CMW70G711Z67QEWW5Z0MK0)). An entry table without `[rules]` is `missing-key`.
- A name starts with a lowercase ASCII letter and holds lowercase ASCII letters, digits, `-` and `_`; it is unique across the four tables (`duplicate-name`). An entry whose name is invalid or taken is still checked, then left out. An entry's `program` is a file that a pattern declares.
- `inputs` is optional and empty by default. An invariant has none, since validation supplies none, and its `description` defaults to its `message`. `severity` is `error` or `warning`. A gate's `subjects` and `conditions` name at least one relation; `unavailable` is optional.
- Against its admitted program, an entry naming a relation or input that the program does not declare is `undeclared-relation`; a consumed relation whose first column is no symbol, or an input whose facts Mara supplies, is `invalid-relation`; both at the configuration line that names it. Such an entry does not run. Since they are found only against the admitted program, they are reported by validation and fail the operations that evaluate the entry, as a compile error does, and do not refuse the project to operations that evaluate nothing ([Project configuration](../project.mara.md#project-configuration)).
- A request addresses a consumer only by its name. A relation without an entry is not reachable.
- The first column of a consumed relation is the MID of the item its row is about. It gives a failure its path and line, and a query or view request that names items gets only their rows.
- A row of an invariant relation is one failure. A row whose first column is no item's MID is reported at the configuration line that names the relation.
- `query report` explains one row of an invariant or gate outcome ([REQ-EXPLAIN-OUTCOMES](evaluation.mara.md#01M7BF6HCQX66B3MYRH5BZM6BE)).
- An empty result has no pass or fail meaning of its own; the consumer defines it.
- A gate reports conditions, not permission to release, deploy or act.

```toml
[rules]
programs = [".mara/rules/*.dl"]

[queries.requirement-basis]
program = ".mara/rules/engineering.dl"
relation = "requirement_basis"
description = "Basis candidates of a requirement, with their status"

[invariants.requirement-verified]
program = ".mara/rules/engineering.dl"
relation = "unverified_requirement"
severity = "error"
message = "Accepted requirement has no accepted verification"

[gates.verified]
program = ".mara/rules/gates.dl"
description = "Named requirements are implemented and pass every accepted verification"
subjects = ["requirement"]
conditions = ["not_accepted", "not_implemented", "verification_not_passed"]
unavailable = ["code_unavailable", "result_unavailable"]
inputs = ["candidate", "verification_result"]
```

## Gate scope and outcome

A gate request names the items to judge; an empty scope is refused. Mara judges each named item by the rows of the gate's relations whose first column is that item:

| Rows for the item | Item outcome |
| --- | --- |
| None in a subject relation | Not applicable: the gate cannot judge this item |
| Any in a condition relation | Failed |
| Otherwise, any in an unavailable relation | Unavailable |
| Otherwise | Passed |

- The gate passes only when every named item passed. It is failed when an item failed or is not applicable, and unavailable otherwise.
- The result lists each item's outcome with the rows that caused it.

## Inputs a request supplies

- An input is a relation that a program declares and its consumer lists as an input, such as a candidate or verification results. `mara.dl` declares none ([Fact bridge](#fact-bridge)).
- A request supplies each input its consumer lists: one value inline (`--input candidate=abc123`), or a JSON file holding a list of rows in the relation's column order (`--input verification_result=@results.json`). MCP's `input` is an object from each input's name to one value as a string or to its list of rows; a string there is always one value, never a file.
- For an input of one column, the list can hold the values themselves: `["src/a.rs", "src/b.rs"]` supplies the same rows as `[["src/a.rs"], ["src/b.rs"]]`. One list uses one form. An input of several columns takes only a list of rows.
- An inline value is one row of one column, written as a decimal integer for a number column. A file path is relative to the directory the command runs in.
- A request that omits a listed input, supplies one its consumer does not list or supplies one twice, or marks one complete that its consumer does not list, is refused and names it.
- Mara checks every supplied row before the run: the number of columns, a string for a symbol column, and an integer from −2,147,483,648 to 2,147,483,647 for a number column. A wrong row refuses the request and names its row and column, because Soufflé would read it as 0 or an empty string.
- `--complete <input>` states that the input holds every record of its source; Mara then adds `source_complete("<input>")`. Mara itself adds `source_complete("code")` when the code scan is complete ([Operations that read code](../code.mara.md#operations-that-read-code)).
- Inputs are never stored. They are part of the evaluation key ([Evaluation limits and errors](evaluation.mara.md#evaluation-limits-and-errors)).

## Query requests and results

| Operation | Takes | Result |
| --- | --- | --- |
| `query list` | `--limit`, `--cursor` | `entries`: `name`, `kind` (`query`, `view`, `invariant`, `gate`), `description`, `inputs` (names), by table, then by name |
| `query execute <name>`, `query view <name>` | `--id`, `--input`, `--complete`, and `--limit` and `--cursor` or `--output` | `query`: `name`, `kind`, `relation`, `columns` (`name`, `type` `symbol` or `number`); `rows`: `item`, the node of the item whose MID the first column holds or `null`, and `values`, in the order of their values |
| `query gate <name>` | `--id` at least once, `--input`, `--complete`, `--limit`, `--cursor` | `gate`: `name`, `outcome`; `items`: `item`, `outcome` (`passed`, `failed`, `unavailable`, `not-applicable`), `rows` (`relation`, `role` `subject`, `condition` or `unavailable`, `values`) |
| `query report <name>` | `--id` once, `--input`, `--complete`, `--limit`, `--cursor` | `report`: `name`, `kind` (`invariant`, `gate`), `item`, `outcome`; `rows`: `relation`, `role` for a gate, `values`, and either `proof` or `unexplained`, the reason there is none |

- `--id` takes an ID or MID, repeatable: a query or view returns only the rows about those items, a gate judges each once in the order given. A gate request without `--id`, and a report request without one `--id`, are rejected as `invalid-argument` before anything runs.
- `query list` reads the configuration and the schema only and runs nothing. The others evaluate the entry's program once with the snapshot's facts; every other entry of that program shapes the same run, and an input that only another entry lists is read empty, as validation reads it.
- A request is refused before any run for a name that no entry of the operation's kind has (`unknown-entry`, naming the operation that runs it), an unknown or ambiguous `--id`, or an input refusal of [Inputs a request supplies](#inputs-a-request-supplies) (`missing-input`, `unlisted-input`, `repeated-input`, `invalid-input`).
- If evaluation succeeds with an empty relation, `query execute` and `query view` return `rows: []` in JSON and exit with status 0.
- A missing or refused program, an entry that does not fit its program, a compile error or a runtime fault causes evaluation to fail. A query or view then returns `program-failed` with diagnostics.
- On evaluation failure, a gate and all its items are `unavailable` with no rows. Every page includes all evaluation diagnostics before the inventory diagnostics, which keep their usual budget.
- A project whose configuration or schema has an error refuses every `query` request as `invalid-project` before any outcome, as every operation but validation ([Project configuration](../project.mara.md#project-configuration)); `unavailable` is the outcome of a gate whose evaluation failed.
- A query, view, gate or report also lists the diagnostic of each document that was refused as a whole, because its items are missing from the facts.
- Results page as reads do ([Read results](../retrieval.mara.md#read-results)). The result key covers the evaluation key, the operation, the entry and the named items' MIDs.
- `query execute` and `query view` with `--output <file>` write the `values` of every row, in the order of the pages, to the file as one JSON array, which `--input <name>=@<file>` takes ([REQ-OUTPUT-FILE](../hosts.mara.md#01MAMZPKHZAHYTPSPR4G41QKMH)). An empty relation gives `[]`. `--limit` and `--cursor` are then rejected as `invalid-argument` before anything runs. The result has `output`, the file as given, `rows_written` and the diagnostics in place of `query` and `rows`.
- Both forms of `query execute` and `query view` hold the same JSON; the human form of a view is a Markdown table under the column names, that of a query one line per row. A gate exits with 0 only when it passed.
- A file that `--input` names counts as a file read, not hashed: it is no input of the project.
- `query report` takes an invariant or a gate and the item `--id` names. Its rows are those that make the entry's outcome for the item: an invariant's rows about the item, the outcome `failed` when there is one and `passed` otherwise; a gate's rows that `query gate` lists for the item, with the item's outcome there. Its one run is in provenance mode ([Evaluation limits and errors](evaluation.mara.md#evaluation-limits-and-errors)): its outputs give the outcome and the rows, and the explanations never change them. A fault leaves the report `unavailable` with no rows and its problems in `diagnostics`, as a gate's. It exits with 0 only when each of its rows is explained.
- A `proof` is a tree of steps: a derived row, `relation`, `atom` (the row as Soufflé prints it), `rule` (the rule that derived it, on one line) and `children`; a fact, `relation`, `values`, `path` and `line`, of a document or of a program that states it; a row of a supplied input, `input` and `values`; or a negated literal, `absent`. The human form prints one step per line, each indented under the step it serves.

## Fact bridge

Mara ships a versioned declarations file, `mara.dl`, that starts with `.once`; programs include it with `.include "mara.dl"`. It declares only relations that every vocabulary has. Version 2 adds `content_revision`, `unread_document`, `test_declaration` and `test_module`, after 0.4.1-rc.1 also `unread_document_reason` and `test_occurrence`, and after 0.4.1-rc.2 `scan_hash` and `scan_input`:

```souffle
.once
// mara.dl format version 2 (docs/rules/index.mara.md#fact-bridge). Mara supplies these relations' facts.

.type Mid <: symbol
.type Id <: symbol
.type Type <: symbol
.type Status <: symbol
.type Rel <: symbol
.type Path <: symbol

.decl item(mid: Mid, type: Type, id: Id, status: Status, path: Path, line: number)
.decl title(mid: Mid, text: symbol)
.decl revision(mid: Mid, hash: symbol)
.decl content_revision(mid: Mid, hash: symbol)
.decl field(mid: Mid, key: symbol, value: symbol)
.decl folded(text: symbol, folded: symbol)
.decl edge(rel: Rel, src: Mid, dst: Mid, path: Path, line: number)
.decl unread_document(path: Path, line: number)
.decl unread_document_reason(path: Path, line: number, reason: symbol)
.decl code_link(rel: Rel, dst: Mid, path: Path, line: number, marker_line: number, declaration: symbol)
.decl test_declaration(path: Path, line: number, last_line: number, suite: symbol, name: symbol, case_names: symbol)
.decl test_occurrence(path: Path, line: number, last_line: number, suite: symbol, name: symbol, case_names: symbol, occurrence: number)
.decl test_module(path: Path, line: number, name: symbol, file: Path)
.decl source_complete(source: symbol)
.decl scan_hash(hash: symbol)
.decl scan_input(kind: symbol, name: symbol, path: Path, value: symbol)
```

- `mara.dl` only declares the relations. Mara generates the directives that read the facts ([Evaluation limits and errors](evaluation.mara.md#evaluation-limits-and-errors)).
- Types, statuses, field keys, enum values and relation names are schema names (`requirement`, `derives_from`), never labels.
- The distinct subtypes `Mid`, `Id` and `Path` make Soufflé reject rules that mix identities.
- `revision` is the hash of the item's region. `get` returns the same value, so whoever records a result can record the definition it belongs to.
- `content_revision` is the hash of the same region without the paths of links to a MID, and with every other relative link written from the project root. Moving the item or a target changes `revision` and keeps `content_revision`.
- `unread_document` holds the path and line of each [inventory problem](../engine.mara.md#project-inputs) that leaves out a document or could hide one, and of each document that is refused as a whole, with `invalid-utf8` or `document-too-large` ([Documents and regions](../format.mara.md#documents-and-regions)). Without a row, every document was read. Other errors inside a document give no row: `project validate` reports them. `unread_document_reason` holds the same places with the diagnostic code.
- `folded` gives the NFC, case-folded form of every title and field value, as search normalizes text. Soufflé has no case folding.
- `item` holds an item's first `Type`, `ID` and `Status` values, an absent one as an empty symbol, and its anchor's line.
- `field` holds each row whose key the schema declares as a field of the item's type: an enum value as its schema name, a text value as written.
- `edge` holds the relation rows whose value links to a MID, at the line of that metadata row. Mentions are no edges.
- `folded` lowercases as search does, then applies NFC.
- The engine derives rows once per snapshot and [renders JSON on demand](decisions.mara.md#01M7CT60PG5Q68ZNJ9125TZKXH). The host writes one `<relation>.json` per declared input in each run's private directory.
- `source_complete` names a source whose records are all present ([Inputs a request supplies](#inputs-a-request-supplies)).
- `code_link` holds a row for each link from a [file scanned at its configured level](../code.mara.md#operations-that-read-code) and each item whose ID its marker names: the marker's relation, the item's MID, the code location's path and line, the marker's line, and the owning declaration's name. At the basic level the location's line is the marker's and the name is empty, so the grammar level changes values, never columns.
- A fallback scan supplies no rows, even for markers visible in `relation list`. In a successful scan, an invalid or unresolved marker gives no row. A disallowed target still gives one. `code_link` is empty in a run of a request that reads no code ([Operations that read code](../code.mara.md#operations-that-read-code)).
- `test_declaration` holds a row for each [test in source](../results.mara.md#test-declarations): its path, first and last line, the modules or suites around it, its name, and `own` when its cases have that name or `derived` when they can have others. `test_module` holds a row for each module that names its file: the path and line of its declaration, its name and the file's path. `test_occurrence` holds the columns of `test_declaration` and a number, 1 for the first test of a line, suite and name and one more for each later one. Facts are sets, so two identical tests on one line are one row of `test_declaration` and two of `test_occurrence`. Only a program that names one of the three gets rows of them. A program that declares a relation of one of these names itself is refused.
- `scan_hash` holds one row, the hash of [what decides which items, links and tests Mara finds](../comparison.mara.md#what-the-scan-hash-covers). An edit of a document or code file keeps it. `scan_input` holds a row for each input that this hash covers: `version`, `setting` or `file`, its name, the path of the file that holds it, and its value as TOML, or a hash of what counts of the file. Only a program that names one of the two gets their rows, and a program that declares a relation of one of these names itself is refused.
- The file's format version starts at 1 and changes only with a released contract change, never for internal iterations.

## Admitted program profile

Before every run the host copies `mara.dl` and the declared program files into a private directory, parses each copy with Mara's own parser for the language below, resolves its types, and runs Soufflé only on copies that pass. What the parser does not know is refused.

| Part | Admitted |
| --- | --- |
| Types | `symbol`; `number`, a signed 32-bit integer; subtypes, unions and records of them |
| Relations | `.decl` with the qualifiers `inline`, `no_inline`, `brie`, `btree`, `eqrel`, `overridable` |
| Structure | `.type`, `.comp`, `.init`, `.override`, `.plan`, `.once`; `.include` of `mara.dl` and the declared programs |
| Rules | Facts, rules, negation, recursion, comparison, `+`, `-`, `*`, the bitwise and logical operators, `range` |
| Text | `cat`, `strlen`, `substr`, `contains`, `to_string`, `to_number` |
| Aggregates | `count`, `sum`, `min`, `max` |

- A refusal is reported like a compile error, at the place the parser stopped ([REQ-PROGRAM-FAULTS-REPORTED](evaluation.mara.md#01M7BF6HCZ88PSSQTFKXE8KJ81)).
- Left out because it reaches outside: every input and output directive and qualifier, which Mara generates; `.functor`, `.pragma`, `.lattice`, `@` functors, `#` directives, `__FILE__`, `__INCL__`.
- Left out because its value depends on evaluation order: `autoinc()`, a bare `$`, `ord`, `choice-domain`, `recursive_iteration_cnt`, `.limitsize`.
- Left out because the native and the browser build differ, or Soufflé gets it wrong: `float` and `unsigned` types and literals, `mean`, `to_float`, `to_unsigned`, `as` casts, `match`, `/`, `%`, `^`, `magic`, subsumption, ADTs.
- A relation that crosses the boundary (a fact relation, a supplied input, a consumed output) has only `symbol` and `number` columns, or subtypes of them, and is not `inline`. The parser checks this on the resolved types.

The parser reads text as Soufflé 2.5 does with `--no-preprocessor` and refuses text that the two could read differently:

| Part | Admitted |
| --- | --- |
| Text | UTF-8; outside strings and comments only ASCII; no control character but tab, line feed and carriage return |
| Comments | `//` up to the line feed, `/* */` without nesting; `#` only in comments and strings |
| Doc comments | `///` and `/** */` only right before a declaration, a fact or a rule; no `//!` or `/*!` |
| Strings | On one line; the escapes `\"`, `\\`, `\'`, `\n`, `\t`, `\r` |
| Integers | Decimal, `0x` and `0b`, from −2^31 to 2^31−1; 2^31 only right after a unary `-` |
| Names | No Soufflé keyword or built-in type name, no `?`, no leading `__` |
| Directives | Each but `.once` followed by a space or a tab |
| `.include` | Only between items outside components, its quoted path after spaces or tabs: relative, without `.` or `..` parts, resolved against the including file's directory to a declared program, else `mara.dl` to Mara's declarations. A file included twice starts with `.once`; `.once` comes first in a file. A declared program at the project path `mara.dl` is refused |
| Aggregates | `count :`, or `sum`, `min` or `max` of one value; no `;` at any depth of the body; `min` and `max` only of values that the aggregate's own atoms or comparisons show to be numbers, also through groups without `;` and through record fields |
| Comparisons | `<`, `<=`, `>` and `>=` not on records |
| `.plan` | Only after a recursive rule with one head, no `;` and no parentheses around terms; versions below its number of recursive atoms, each order a permutation of its atoms |
| Components | A relation or type name resolves in its instance, then the enclosing instances, then the program; a type parameter only in its own component's body; a type argument is one name, without `.` |
| Size | The parser descends at most 100 levels, each term, value, operator, group, record, call, aggregate, negation and component definition taking one or more; component instances and inheritance together nest at most 100 deep; at most 100,000 declarations, clauses, instances and inherited bodies once components are expanded. A program past a limit is refused, naming it |
- Time is bounded ([REQ-EVALUATION-TIME-LIMIT](evaluation.mara.md#01M7CMW70G711Z67QEWW5Z0MK0)).
- Soufflé runs with library loading off and never in the project's directory ([Evaluation limits and errors](evaluation.mara.md#evaluation-limits-and-errors)).

## Requirements

---

<a id="01M7BF6HDMR4G13G7VFDA770ZN"></a>

### Projects write their own logic

| Type | Requirement |
| --- | --- |
| ID | REQ-PROJECT-AUTHORED-LOGIC |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](../product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

A project defines invariants, named queries, gates and views as Soufflé Datalog programs, in the admitted language ([Admitted program profile](#admitted-program-profile)), over the facts Mara supplies. Adding or changing a program needs no compiler and no change to Mara.

---

<a id="01M7BF6HDVZSZM8E9BAEF7NNQ0"></a>

### External records are evaluated as supplied

| Type | Requirement |
| --- | --- |
| ID | REQ-EXTERNAL-RECORDS-AS-SUPPLIED |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](../product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

Mara evaluates external records as supplied, without running tests or vouching for their truth. A record counts as missing only when its own source is complete. Otherwise the outcome is unavailable.

The code scan and external inputs have independent completeness claims. [Migrate an input named `code`](decisions.mara.md#01M9YW8FPGJZDGA4NKSASCAAGP) before running its consumer.

---

<a id="01M7CMW6ZTAJHSF5BR9SF9KR86"></a>

### Programs only compute

| Type | Requirement |
| --- | --- |
| ID | REQ-PROGRAMS-ONLY-COMPUTE |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](../product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |
| Mitigates | [RISK-SOUFFLE-REACHES-OUTSIDE](#01M7CYC90BZBBXGC0CZ66W8ZEV) |

Evaluating a program reads only the facts Mara supplies, writes only the outputs Mara collects and loads no native code. A program that could do otherwise is refused before it runs, and its outcome is unavailable.

---

## Risks

---

<a id="01M7CYC90BZBBXGC0CZ66W8ZEV"></a>

### A program reaches outside its evaluation

| Type | Risk |
| --- | --- |
| ID | RISK-SOUFFLE-REACHES-OUTSIDE |
| Status | Accepted |
| Kind | Operational |
| Threatens | [REQ-PROGRAMS-ONLY-COMPUTE](#01M7CMW6ZTAJHSF5BR9SF9KR86) |

An untrusted program or a fault in Soufflé could expose files or run code with the caller’s privileges. Linux confines the evaluator in a [sandbox](evaluation.mara.md#linux-sandbox). macOS has no equivalent confinement.
