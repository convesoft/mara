# Test results

## Match nextest cases to linked tests

Use this in a [lean project](project.mara.md#ground-a-change-in-a-lean-project) with a [pinned Rust grammar](code.mara.md#grammar-assets). Turn on nextest's JUnit report in `.config/nextest.toml`:

```toml
[profile.default.junit]
path = "junit.xml"
```

Run the tests, describe the crates and convert the report. Then ask for the results of the same candidate.

```sh
cargo nextest run --workspace --no-fail-fast
cargo metadata --format-version 1 --no-deps > target/metadata.json
mara results read target/nextest/default/junit.xml --reporter nextest \
  --cargo-metadata target/metadata.json --candidate "$(git rev-parse HEAD)" > target/cases.json
mara query view test-results --input test_case=@target/cases.json \
  --input candidate="$(git rev-parse HEAD)" --complete test_case
```

The candidate is any name for the exact source you tested. A commit does not describe uncommitted changes. Read the report before you edit the source, because Mara compares it with the files as they are now.

`test-results` has a row for each case of each test that a `verifies` marker names, and one row for a marked test without a case.

| State | Meaning |
| --- | --- |
| `pass` | Every attempt of the case passed |
| `flaky` | Some attempts passed and others did not |
| `fail`, `error`, `skipped` | No attempt passed. The worst result is shown, in this order |
| `ambiguous` | The case fits several tests, so it proves none of them |
| `stale` | Only results of another candidate name this test |
| `not_run` | The complete results hold no case for this test |
| `unavailable` | No case was found and the results are not marked complete, or the request names no single candidate |
| `not_a_test` | The marker is on something that Mara does not recognize as a test |

Only `pass` is evidence that a test passed. The view does not say whether the linked tests cover the whole contract.

Pass `--complete test_case` only when the rows hold every shard of a run without a filter. nextest leaves ignored and filtered tests out of its report by default, so they show as `not_run`.

`mara query execute unmatched-cases` with the same inputs lists each case that names no test in source (`no_declaration`) or several (`ambiguous`). Tests that a macro generates and modules with a `#[path]` attribute have no declaration.

## Test declarations

`mara code add rust` is enough to find tests. Mara adds its own test query to the grammar's `tags.scm`.

- A Rust test is a function with an attribute whose path ends in `test`, such as `#[test]` or `#[tokio::test]`.
- The query uses the capture names of [Neotest](https://github.com/nvim-neotest/neotest): `@test.definition` and `@test.name` for a test, `@namespace.definition` and `@namespace.name` for a module or suite around it. A [given repository](code.mara.md#grammar-assets) can add the same captures to its `tags.scm` for another language.
- A pattern with these captures and a predicate that Mara does not evaluate makes the grammar `unavailable-grammar`.
- If the built-in query does not fit the pinned grammar's version, the grammar still finds declarations and markers, and a marked test is `not_a_test`.

## Report rows

`mara results read <report>...` prints a JSON list of `test_case` rows, which `--input test_case=@<file>` takes. It reads only the named files and writes none.

| Column | Holds |
| --- | --- |
| `run` | The run that the report names; nextest gives each run a UUID |
| `candidate` | The value of `--candidate` |
| `case` | The case as the runner names it, `<binary> <test>` for nextest |
| `attempt` | 1 for the first execution, then one more for each retry |
| `result` | `pass`, `fail`, `error` or `skipped` |
| `path`, `suite`, `test` | One place where the case's test could be declared, or three empty values when there is none |

- A report or crate description over 64 MiB, or a report with a DTD, is refused.
- With nextest's `flaky-result = "fail"`, a case that passed on a retry is reported as `fail`, as nextest reports it.
- A case has a row for each attempt and each place. For `math::tests::works` in the library of a crate below `app/`, the places are module `math::tests` in `app/src/lib.rs`, module `tests` in `app/src/math.rs` and `app/src/math/mod.rs`, and `app/src/math/tests.rs` and `app/src/math/tests/mod.rs`.
- The crate root comes from `cargo metadata`, so the package name can differ from its directory.
- Reporter profiles in `crates/mara/src/cli/results/reporters.toml` say where a report holds each value, as a path from its `testcase` element. A profile can extend another. The paths are a subset of XPath 1.0: `@attribute` and `ancestor::element[1]/@attribute`.

## Requirements

---

<a id="01MAF9GSPEPVZKQPP9YXZ8Z090"></a>

## Find test declarations in source

| Type | Requirement |
| --- | --- |
| ID | REQ-TEST-DECLARATIONS |
| Status | Accepted |
| Derives from | [REQ-CODE-MARKER-LINKS](code.mara.md#01M7BF6GPD85NN3TCFJE7RCKWB) |

At the grammar level, `test_declaration` holds one row for each test that a [test query](#test-declarations) finds: its path, first and last line, the names of the modules or suites around it joined with `::`, and its name. A file that fell back to the basic level gives no row.

---

<a id="01MAF9GSPE1MZA087RS4QKC7E4"></a>

## Read a runner's report without losing a case

| Type | Requirement |
| --- | --- |
| ID | REQ-READ-TEST-REPORT |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

`results read` gives [rows](#report-rows) for every case and attempt in the named reports, including cases that no known crate declares. If a report or the crate description cannot be read, is malformed or lacks a value that the profile requires, the operation fails and prints no rows.

---

<a id="01MAF9GSPEZ6HDXQZYXARKRX64"></a>

## Show the results of linked tests

| Type | Requirement |
| --- | --- |
| ID | REQ-LEAN-TEST-RESULTS |
| Status | Accepted |
| Derives from | [REQ-LEAN-CHANGE-IMPACT](project.mara.md#01MAF4NS5NNA0VVWFHBA4XG0FM) |

In a lean project, `test-results` shows for each non-retired contract the [state](#match-nextest-cases-to-linked-tests) of every case of every test linked with `verifies`. A case counts for a test only when exactly one declaration has the case's path, modules and name. Every linked test has a row, and a missing, stale, ambiguous or repeated result is never shown as `pass` unless all its attempts passed for the requested candidate.

---

## Decisions

---

<a id="01MAF9GSPE6X6XNB5CGWVE085S"></a>

## Write Mara's own test queries

| Type | Decision |
| --- | --- |
| ID | ADR-OWN-TEST-QUERIES |
| Status | Accepted |
| Justifies | [REQ-TEST-DECLARATIONS](#01MAF9GSPEPVZKQPP9YXZ8Z090) |

- **Decision** Ship one test query per language inside Mara, with Neotest's capture names. It changes only with a Mara release and needs no pin or download of its own.
- **Rejected** Neotest's queries as they are. Most live inside Lua code, and the Rust one reports a function that follows a test as a test.
- **Rejected** Zed's `runnables.scm`. Its directory has only a GPL license, and the Rust query accepts any attribute that contains `test`.

---

<a id="01MAF9GSPEBB1ES9P7V7VTTGCM"></a>

## Find a case's file through its crate root

| Type | Decision |
| --- | --- |
| ID | ADR-CASE-BY-CRATE-ROOT |
| Status | Accepted |
| Justifies | [REQ-LEAN-TEST-RESULTS](#01MAF9GSPEZ6HDXQZYXARKRX64) |

- **Decision** nextest reports no file or line. Combine the root file that `cargo metadata` gives for the case's binary with Rust's module file rules, and require an exact declaration there.
- **Rejected** Matching the end of the module path against all tests. A case of one crate could count for an unrelated test of another.
- **Rejected** Reading `Cargo.toml` or running Cargo from Mara. The project's own tools describe and run its tests.

---

<a id="01MAF9GSPE8STDVGBSK8RXY3X8"></a>

## Map report formats with profiles

| Type | Decision |
| --- | --- |
| ID | ADR-REPORTER-PROFILES |
| Status | Accepted |
| Justifies | [REQ-READ-TEST-REPORT](#01MAF9GSPE1MZA087RS4QKC7E4) |

- **Decision** One XML reader and a TOML profile per reporter. Mara evaluates only the XPath forms that a shipped profile uses.
- **Rejected** A full XPath engine. The pure Rust crates for XPath 1.0 had their last release in 2018 or 2019, and `libxml` needs a C library.
- **Rejected** `barnacle_core`, which drops the run, files, properties and the results of single attempts.
