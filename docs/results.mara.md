# Test results

## Match nextest cases to linked tests

Use this in a [lean project](project.mara.md#ground-a-change-in-a-lean-project). Run `mara code add rust` to pin the Rust grammar and [test query](#test-declarations). Turn on nextest's JUnit report in `.config/nextest.toml`:

```toml
[profile.default.junit]
path = "junit.xml"
```

Run the tests, describe the crates and convert the report. Then ask for the results of the same candidate.

```sh
rm -f target/nextest/default/junit.xml
cargo nextest run --workspace --no-fail-fast
cargo metadata --format-version 1 --no-deps > target/metadata.json
mara results read target/nextest/default/junit.xml --reporter nextest \
  --cargo-metadata target/metadata.json --candidate "$(git rev-parse HEAD)" \
  --output target/cases.json
mara query view test-results --input test_case=@target/cases.json \
  --input candidate="$(git rev-parse HEAD)" --complete test_case
```

For an existing project, merge `.mara/rules/results.dl` and the entries that name it from a new lean project.

Remove the old report first. If the build fails, nextest writes none, and the old one would count for the new candidate.

The candidate is any name for the exact source you tested. A commit does not describe uncommitted changes. Query the rows before you edit the source, because Mara compares them with the files as they are now.

Continue with [the states](#read-the-states). See also [what Mara reads from each runner](#what-mara-reads-from-each-runner).

- `cargo metadata` gives the crate root of each test binary, so the package name can differ from its directory. A test in modules can be declared in several places. For `math::tests::works` in the library of a crate below `app/`, they are module `math::tests` in `app/src/lib.rs`, module `tests` in `app/src/math.rs` and `app/src/math/mod.rs`, and `app/src/math/tests.rs` and `app/src/math/tests/mod.rs`.
- A name that no Rust function can have, as a custom harness can give its cases, is a test of the crate root.
- With `flaky-result = "fail"`, a case that passed on a retry is reported as `fail`, as nextest reports it.
- The cases that `rstest` and `test-case` generate from a function count for that function. A case can be `no_declaration` when a macro or a function of another file generates a test that Mara does not recognize, or when a custom harness gives it a name that matches no declaration. It is `unknown_file` when `cargo metadata` describes no such binary, as for a setup script.

## Match Vitest cases to linked tests

Run `mara code add typescript`, or `javascript`, to pin the grammar and Mara's test query. Vitest's JSON report needs the location of each test. Its JUnit report does not work here ([ADR-VITEST-JSON-REPORT](#01MAFH525G4P32NC704763CMC6)).

```sh
rm -f target/vitest.json
pnpm exec vitest run --includeTaskLocation --reporter=default \
  --reporter=json --outputFile.json=target/vitest.json
mara results read target/vitest.json --reporter vitest \
  --candidate "$(git rev-parse HEAD)" \
  --output target/cases.json
```

Query the rows as for nextest. To give both reports in one request, join the two lists. See [what Mara reads from each runner](#what-mara-reads-from-each-runner).

`mara results read` refuses a report that has tests when none of them has a location. A test that a function of another file declares has the line of that function's call, so its case is `no_declaration`.

Vitest prints an error that no test caught, exits with a failure and leaves it out of the JSON report. Check its exit status too.

## Match pytest cases to linked tests

Run `mara code add python` to pin the grammar and Mara's [test query](#test-declarations). Then run these commands in the project root:

```sh
rm -f target/pytest.xml
pytest --rootdir=. -o junit_family=xunit1 --junit-xml=target/pytest.xml
mara results read target/pytest.xml --reporter pytest \
  --candidate "$(git rev-parse HEAD)" \
  --output target/cases.json
```

Query the rows as for nextest. See [what Mara reads from each runner](#what-mara-reads-from-each-runner).

- pytest writes files relative to its root directory, and the report does not name that directory. Always pass Mara's project root as `--rootdir`, also for tests of a subdirectory. With another directory, a case could count for a test of the same name in another file.
- Do not ask pytest to run a test twice under one name. Mara takes the repeated case for a retry, so the first run becomes `fail` even when both passed.
- `xunit1` is the only form of the report with files and lines. `mara results read` refuses a report that has cases when none of them has a file, also when pytest itself failed before it ran a test ([ADR-PYTEST-XUNIT1-REPORT](#01MAH8S2F1TARR8MN78FC1WRPE)).
- When a module cannot be imported, pytest runs no test at all. With `--continue-on-collection-errors` it runs those of the other modules.

| pytest | [State](#read-the-states) |
| --- | --- |
| Each set of values of `parametrize` | A case of the marked function, with its own state |
| Skipped, or `xfail` that failed | `skipped` |
| `xfail` that passed | `pass`, or `fail` when it is strict |
| A fixture failed before or after the test | `error` |
| Passed when `pytest-rerunfailures` ran it again | `flaky` |
| In a module that could not be imported | `not_run`. The module is a case in `unmatched-cases` |

A test that several classes inherit has a case for each of them.

Mara cannot place these cases, and they never count as a pass:

- A test whose decorator returns another function without `functools.wraps`. pytest reports the line of that function, so the case is `no_declaration` and the test `not_run`.
- A test that Mara does not [recognize](#test-declarations), as one with a name that `python_functions` allows, and a doctest.

A plugin that runs a failed test again without reporting it hides the failure. The case is then `pass`.

## Match Bats cases to linked tests

[Bats](https://bats-core.readthedocs.io/en/stable/) tests scripts of Bash and of POSIX sh. Bats itself runs in Bash, so start each script with its own shell, as `run sh greet.sh`.

Run `mara code add shell` to pin the [grammar](code.mara.md#shell-scripts) and Mara's [test query](#test-declarations). An existing `[code.languages.shell]` also needs a pattern for the tests, such as `test/**/*.bats`. Then run the tests and convert the report:

```sh
mkdir -p target && rm -f target/report.xml
bats --report-formatter junit --output target -r test
mara results read target/report.xml --reporter bats --base-path test \
  --candidate "$(git rev-parse HEAD)" \
  --output target/cases.json
```

Query the rows as for nextest. See [what Mara reads from each runner](#what-mara-reads-from-each-runner).

- Give `--base-path` the first file or directory that you gave Bats. The report names files from there and does not say where that is. With another path, a case could count for a test of the same title in another file.
- A case counts for the test with its file and title. Bats refuses two equal titles in one file.
- Check the exit status of Bats too. After a syntax error in one file, the report has no case at all.

| Bats | [State](#read-the-states) |
| --- | --- |
| `skip` | `skipped` |
| `setup_file` or `setup_suite` failed | `not_run` for each test after it. The failure is a case in `unmatched-cases`, with `unknown_file` |
| `teardown_file` failed | `fail` for the last test of the file |
| Passed on a retry with `BATS_TEST_RETRIES` | `pass`, because the report does not show the retry |

Mara cannot place these cases, and the test is `not_run` or `not_a_test`:

- A title that Bash expands or changes, with `$`, a backquote, a backslash or a double quote inside it. Bats reports the result, as `costs 5` for `"costs $price"`. Use a plain title for a linked test, also because an expanded title can be equal to the plain one of another test in the file.
- A title of several words without quotes, and a test whose body starts without a space, as `{:;}`.
- A test in code that the grammar cannot parse. Of 2,908 tests in public suites, this left out one.

Put the marker on the line above the test. A marker inside a body belongs to the test only when the lines of the body are indented deeper than `@test`, its `}` is not, and no line of it holds the text `@test`. After a here-document without indentation, for example, it is `not_a_test`.

## Match Apex cases to linked tests

Run `mara code add apex` to pin the [grammar](code.mara.md#apex-files) and Mara's [test query](#test-declarations). Then deploy the source to a scratch org or sandbox, run its tests and convert the report of the [Salesforce CLI](https://developer.salesforce.com/docs/platform/salesforce-cli-reference/guide/cli_reference_apex_run_test.html):

```sh
sf project deploy start
rm -rf target/apex
sf apex run test --test-level RunLocalTests --wait 60 \
  --result-format json --output-dir target/apex
mara results read target/apex/test-result-*.json --reporter apex \
  --sfdx-project sfdx-project.json --candidate "$(git rev-parse HEAD)" \
  --output target/cases.json
```

Query the rows as for nextest. See [what Mara reads from each runner](#what-mara-reads-from-each-runner).

- The org tests the classes that it holds, whatever the candidate says. Deploy exactly the source that you name, and stop when the deployment fails.
- The report names no file, so Mara looks for `<class>.cls` in the package directories of `sfdx-project.json`. It refuses that file when it cannot read one of them ([ADR-SALESFORCE-JSON-REPORT](#01MAJ26N7JW22BSD2TS8G4DC62)).
- `sf apex run test` exits with 100 when a test failed, and still writes the report. When `--wait` runs out it exits with 0 and writes only the ID of the run. Fetch the report with `sf apex get test` and the same two output options.
- `mara results read` refuses a report with another outcome than `Pass`, `Fail`, `CompileFail` and `Skip`.
- Keep the report out of Git. It holds the user name and the address of the org.
- Put the marker above the method. On the class or a `@TestSetup` method it is `not_a_test`.

| Apex | [State](#read-the-states) |
| --- | --- |
| The `@TestSetup` method failed | `fail` for each test of the class |
| The class does not compile in the org, as after a change to a class that it calls | `not_run` for each of its tests. The class is a case in `unmatched-cases` |

Mara cannot place these cases, and they never count as a pass:

- A test of a class whose name is in two package directories. The org holds only one of them, so a test in both is `ambiguous`.
- A test of a namespace other than the one in `sfdx-project.json`, as of a managed package, or of a class that is only in the org. It is `unknown_file`.

## Match go test cases to linked tests

Run `mara code add go` to pin the [grammar](code.mara.md#go-files) and Mara's [test query](#test-declarations). Then run the tests, list the packages and convert the report:

```sh
mkdir -p target
go test -json -count=1 ./... > target/go-test.json
go list -json=Dir,ImportPath,TestGoFiles,XTestGoFiles ./... > target/go-list.json
mara results read target/go-test.json --reporter go-test --go-list target/go-list.json \
  --candidate "$(git rev-parse HEAD)" \
  --output target/cases.json
```

Query the rows as for nextest. See [what Mara reads from each runner](#what-mara-reads-from-each-runner).

- Give `go list` the packages, build tags and platform that you gave `go test`. For several modules or builds, append the output of each run to the two files.
- Go reports no file, so Mara looks for the function in the test files that `go list` gives for the case's package. Without one, the case is `unknown_file` ([ADR-GO-TEST-JSON](#01MAHR20Z65VPV0WQ88Q93MCT4)).
- `mara results read` refuses a report with a line that is no JSON event.
- `-count=1` runs every test. Go can otherwise repeat a cached result.
- Check the exit status of `go test` too. A test that passed stays `pass` when its package fails afterwards, as in `TestMain`.

| `go test` | [State](#read-the-states) |
| --- | --- |
| A subtest of `t.Run` at any depth, or a seed of a fuzz test | A case of the test function, with its own state. A marker above `t.Run` links the function |
| `t.Skip` | `skipped`. One skipped subtest is enough to fail the [gate](#gate-contracts-on-their-tests) |
| Different results with `-count=2` | `flaky` |
| The process timed out or crashed during the test | `error` |
| In a file that build tags leave out | `not_run` |
| In a package that does not compile, or whose `TestMain` ran no test | `not_run`. When the package failed, it is a case in `unmatched-cases` |

Mara cannot place these cases, and they never count as a pass:

- A test of one name in both a package and its `_test` package, in files for different builds, or in two modules with one path. Go reports each under one name, so they are `ambiguous` when `go-list.json` names both files. Rename one.
- A benchmark and an example without an output comment. Go does not report that they passed, and a marker on one is `not_a_test`.
- A method of a testify suite is `not_a_test`. Its cases belong to the function that runs the suite, so put the marker there.

## Match pgTAP cases to linked tests

[pgTAP](https://pgtap.org/) tests a PostgreSQL database, and [`pg_prove`](https://pgtap.org/pg_prove.html) runs its scripts. Run `mara code add postgres` to pin the [grammar](code.mara.md#sql-and-postgresql) and Mara's [test query](#test-declarations). Then run these commands in one directory:

```sh
rm -rf target/tap
PERL_TEST_HARNESS_DUMP_TAP=target/tap pg_prove --recurse --ext .sql tests
mara results read target/tap --reporter pg_prove \
  --candidate "$(git rev-parse HEAD)" \
  --output target/cases.json
```

Query the rows as for nextest. See [what Mara reads from each runner](#what-mara-reads-from-each-runner). Put the marker above the assertion, or above the function that `runtests()` runs:

```sql
-- @mara verifies REQ-INVOICE-TOTAL
SELECT is(billing.total(7), 12.50, 'adds the lines of an invoice');

-- @mara verifies REQ-INVOICE-TAX
CREATE FUNCTION billing.test_tax() RETURNS SETOF text LANGUAGE sql AS $$ … $$;
```

- `pg_prove` keeps the output of each script at the script's path below `target/tap`. Give it relative paths, and run `mara results read` where you ran `pg_prove`. From another directory, a case could count for a script of the same path there. Mara refuses a directory that holds no file.
- Keep the directory ignored by Git. Its files end in `.sql` too, and Mara would index them.
- A case counts for the assertion with its script and description, or for the function with its name and schema, as `billing.test_tax`, in any file. Declare the function with the name that `runtests()` reports.
- In the [rows](#report-rows), the case of such a function has an empty path and the suite `runtests()`. It is `unknown_file` when no file declares the function.
- Check the exit status of `pg_prove` too. An error after the last planned assertion is not in this output.

| pgTAP | [State](#read-the-states) |
| --- | --- |
| Failed after `todo()` | `fail` |
| `skip()` | `not_run` for the assertion it replaces, because pgTAP reports no description. The skip is a case in `unmatched-cases` |
| The script stopped, or ran another number of assertions than it planned | The assertions that ran keep their results, and the others are `not_run`. The script is a case in `unmatched-cases` |
| A `SELECT` with several rows | A case for each row. Every one must pass |
| Several assertions of a script with one description | `ambiguous` |
| An assertion inside a function that `runtests()` runs | Part of the result of that function. When one failed after `todo()` or was skipped, the function is `fail` or `skipped`, although pgTAP passes it |

Mara cannot place these cases, and the test is `not_run` or `ambiguous`:

- An assertion without a plain description, `'…'`. It has none, as `is(total, 'paid')`, pgTAP writes it, as for `has_table('invoice')` and `isa_ok(…)`, it is computed, as with `format(…)`, `E'…'` or `$$…$$`, or it has a line break, and pgTAP then reports only its first line. What pgTAP reports for it can be equal to the plain description of another assertion in the script, and then counts for that one.
- An assertion with a description whose argument before it is an array or a cast, where pgTAP could take the last string for a value. These are `col_type_is`, `domain_type_is`, `domain_type_isnt`, `function_lang_is`, `function_returns`, `volatility_is`, `policy_cmd_is` and `rule_is_on`. Write that argument as a plain string, or give the schema and every argument. The same goes for `is_indexed` with three arguments, and for `function_owner_is`, `is_ancestor_of`, `isnt_ancestor_of`, `is_descendent_of` and `isnt_descendent_of` with four.
- An assertion whose description starts with `{`, or with `[` and a number. pgTAP can take such a string for an array, as in `tables_are('public'::name, '{invoice}')`.
- An assertion whose description has `# TODO` or `# SKIP` in it, as `'rounds # TODO later'`, when the script also has one with the text before that. pgTAP writes the same line for `'rounds'` under `todo('later')`.
- An assertion that a script includes with `\i`, because its case has the name of the including script. Give it a description that the including script does not use.
- A function that several files declare, as after `CREATE OR REPLACE FUNCTION` in a later migration.

## Match LSpec cases to linked tests

[LSpec](https://github.com/argumentcomputer/LSpec) 3 runs tests of Lean 4. A proof is no test: Lean checks it when it builds the file.

Run `mara code add lean` to pin the [grammar](code.mara.md#lean-4-files) and Mara's [test query](#test-declarations). Then build the test executable, run it with `--color` and convert its output. This example has the executable `tests` with tests in two files:

```sh
rm -f target/lspec.txt
mkdir -p target
lake build tests
.lake/build/bin/tests --color > target/lspec.txt
mara results read target/lspec.txt --reporter lspec \
  --source Tests/Login.lean --source Tests/Notes.lean \
  --candidate "$(git rev-parse HEAD)" \
  --output target/cases.json
```

Query the rows as for nextest. See [what Mara reads from each runner](#what-mara-reads-from-each-runner).

- LSpec prints a test's groups and title, but no file. Name every file that holds tests of the executable with `--source`. A test in a file that you leave out can give its result to a test of the same name in another one.
- Use `--color`. Without colors, Mara cannot tell a title from the text after it, and refuses the report.
- Two tests with equal groups and titles are `ambiguous`, also in two files. A test that runs several times under one name, as in a loop, is `pass` only when every run passed.
- `mara results read` refuses a report that lacks its last line, holds other tests than that line counts, or has a line in a run that LSpec does not write there.
- Keep terminal colors out of titles, messages and skip reasons. Mara cannot tell them from those of LSpec, and refuses the report. It cannot see one case: when the title of a passed test ends in dim text, that end looks like the result of a property and is missing from the title. The output of a test and the details of a failure can have colors.
- Give each executable its own report and its own `mara results read`, with its own sources. To query them in one request, join the lists.

| LSpec | [State](#read-the-states) |
| --- | --- |
| A property that LSpec could falsify, or for which it found too few inputs | `fail` |
| `xit`, `xprop`, `pending`, or not run because of `--fail-fast` | `skipped` |
| A resource of `beforeAll` that failed | `not_run` for the tests that need it. The resource is a case in `unmatched-cases` |
| Left out by a filter or by its tag | `not_run` |

Mara cannot place these cases, and the test is `not_run`:

- A test with a computed title, as `it s!"adds {n}"`, or a title with an escape. A computed title can be equal to the plain title of another test in the group, so give such tests a group of their own.
- A test in a group that Lean adds elsewhere, as `describe "Notes" notesSpec` around tests of another definition. Write the group in the definition that holds the tests.
- A test in a group whose name is computed, has an escape, holds `::` or starts with a colon. In the last two forms, the case has an empty path.

## Match Blood cases to linked tests

[Blood](https://github.com/anomalyco/blood) is pre-alpha, and its report can change between releases. Mara reads the report of Blood 0.0.24. It finds the [tests in source](#test-declarations) only at grammar level, so run [`mara code add blood`](code.mara.md#blood-files) first.

Run the tests with `--json` and convert the output. Name each file that holds tests:

```sh
rm -f target/blood.json
mkdir -p target
blood test --json > target/blood.json
mara results read target/blood.json --reporter blood \
  --source src/store_tests.blood --source src/notes_tests.blood \
  --candidate "$(git rev-parse HEAD)" \
  --output target/cases.json
```

`blood test` ends with an error when a test fails, and the report is complete all the same.

Query the rows as for nextest. See [what Mara reads from each runner](#what-mara-reads-from-each-runner).

- Blood does not run a test again when nothing that it reaches has changed. It reports the last pass as `cached`, which is `pass` here. In CI, set `BLOOD_NO_VERDICT_CACHE=1`, so that every test runs there.
- Blood names a test by its namespace and title, as `notes.store.keeps v1.2 names`, but no file. Mara finds the test of that namespace and title in the `--source` files, and reads the escapes of a title as Blood does: the case of `"costs $$5"` is `costs $5`. A test above the first `namespace` line of a file has only its title as a name, or `std.` before it in Blood's own standard library. Mara cannot tell the two apart, so it takes either name for such a test. A test `"t"` and a test `"std.t"` above that line are therefore `ambiguous` for the case `std.t`. Give the file a namespace, or one of them another title.
- Name every file with tests that ran. A test in a file you leave out can give its result to a test of the same name in another file. If you name both files, the [lean rules](#01MAYPBBVMSK3XHZ7VAJ6YPHE6) keep the case ambiguous even when Mara [indexes](code.mara.md#index-code-comments) only one file or the grammar misses one test.
- Two tests with one namespace and title are `ambiguous`, as in two packages that ran on their own. In one run, also of a workspace, Blood refuses them and runs nothing, as it does when a file has a syntax error. `mara results read` then refuses the report and gives Blood's reason. It also refuses the output of `--list`, a report whose counts are not those of its tests, and one with a pass that did not run all its cases. With a time to search, as in `--fuzz 30s`, a pass has to use up that time instead.
- `--replay` and `--seeds` run a test with inputs of your choice. Leave them out of a run that is to prove a contract.

| Blood | [State](#read-the-states) |
| --- | --- |
| A failed assertion, a timeout or a crash. Also a `prop` that rejected too many inputs | `fail` |
| A test that does not compile, or that Blood ended without a verdict, as when its interpreter reached a limit | `error` |
| `@skip`, `std.test.skip`, another `@target`, or not run because of `--fail-fast` | `skipped` |
| Left out by a filter | `not_run` |

Write each title as an ordinary string, with one `"` at each end:

- Blood's grammar does not know a raw string as a title, as `r#"says "hello""#`. Mara cannot place the case of such a test, nor that of another test of the same name. The case has an empty path, and the test is `not_run`, so it proves nothing.
- Mara refuses a source with a block string (`"""`) as a title, or with an escape in a title that Blood does not know.

## Read the states

`test-results` has a row for each case of each test that a `verifies` marker names, and one row for a marked test without a case.

| State | Meaning |
| --- | --- |
| `pass` | Every attempt of the case passed |
| `flaky` | Some attempts passed and others did not |
| `fail`, `error`, `skipped` | No attempt passed. The worst result is shown, in this order |
| `ambiguous` | The case fits [several tests](#when-a-case-fits-several-tests), so it proves none of them |
| `stale` | Only results of another candidate name this test |
| `not_run` | The complete results hold no case for this test |
| `unavailable` | No case was found and the results are not marked complete, or the request names no single candidate |
| `not_a_test` | The marker is on something that Mara does not recognize as a test |

Only `pass` is evidence that a test passed. The view does not say whether the linked tests cover the whole contract.

Pass `--complete test_case` only when the rows hold every shard of a run without a filter. nextest leaves ignored and filtered tests out of its report by default, so they show as `not_run`.

`mara query execute unmatched-cases` with the same inputs lists each case that proves no test:

| State | Meaning |
| --- | --- |
| `ambiguous` | The case fits several tests |
| `no_declaration` | The file is known, but source declares no such test there. The test can be generated, or the case can be a [failure outside tests](#what-mara-reads-from-each-runner) |
| `unknown_file` | No declaration fits the case, and none of its rows has a path. The case can also be a [failure outside tests](#what-mara-reads-from-each-runner) |

### When a case fits several tests

- Mara compares a plain title with the case. It cannot compare a [computed title](#test-declarations), so only the line tells such a test apart. After `test(first, …); test(second, …)` on one line, a case of that line is `ambiguous`. Put each test on a line of its own.
- A test with a plain title and one with a computed title on one line both fit a case with the plain title.
- Nothing tells tests of the same line, suite and name apart. A case that fits them is `ambiguous`, also when only one of them ran.

A case of a module with a conditional path, `#[cfg_attr(…, path = "…")]`, counts for a test of the same name in the module's default file.

## See the results of every test

`test-execution` takes the same inputs as `test-results` and covers every [test in source](#test-declarations), with or without a contract.

```sh
mara query view test-execution --input test_case=@target/cases.json \
  --input candidate="$(git rev-parse HEAD)" --complete test_case
```

| Column | Holds |
| --- | --- |
| `path`, `line`, `suite`, `declaration` | The test |
| `occurrences` | The number of tests with the same line, suite and name |
| `contracts` | The number of contracts, not retired, that a `verifies` marker on the test names. Tests of one line and name in different suites share it |
| `case`, `state` | A case of the test and [its state](#read-the-states), or an empty case and `stale`, `not_run` or `unavailable` |
| `missing` | Empty, except in a row without a path |

- A row without a path has the state `unavailable` and names in `missing` what the request lacks: one `candidate`, `test_case` marked complete, `code` that could all be scanned, or `documents` that could all be read. With such a row, the other rows may not show every test, result or contract.
- `not_run` shows a test that the runner did not find, as after its file was renamed to a name that the runner ignores. A complete report without a case makes every test `not_run`.
- Only tests that Mara recognizes have a row. [`unmatched-cases`](#read-the-states) lists the cases that belong to none of them. A project without a [test query](#test-declarations) has no row at all.
- The view judges nothing and takes no `--id`. An unlinked test that failed fails no contract. The project decides what to do about it.

## Gate contracts on their tests

The gate `tests-passed` takes the same inputs and the contracts to judge.

```sh
mara query gate tests-passed --id REQ-LOGIN --input test_case=@target/cases.json \
  --input candidate="$(git rev-parse HEAD)" --complete test_case
```

| Outcome | When |
| --- | --- |
| Passed | The contract has a linked test, and every linked test is `pass` |
| Failed | No `verifies` marker names the contract, or a linked test has any state but `pass` and `unavailable`, `flaky`, `skipped` and `not_a_test` included |
| Unavailable | Otherwise, when the results are not marked complete, the request names no single candidate, the code scan is incomplete, or an unmatched case that did not pass has the name of a linked test |

- A pass says that the linked tests passed. It does not say that they cover the contract: a contract that also requires safe deletion passes with a linked test that only reads.
- A test that one build skips needs the report of a build that runs it. Copy each report before the next run replaces it, and give all of them to one `mara results read`.
- When `unplaced_failure` names a linked test, find the case with `unmatched-cases`. It could be that test in a module, crate or file that Mara does not know.
- The gate judges only the contracts you name. [Select them](project.mara.md#select-checks-for-changed-paths) from the changed paths.

## Test declarations

When a language has a `tests` entry in the [built-in catalog](../crates/mara/src/cli/code/catalog.toml), `mara code add <language>` pins Mara's test query beside the grammar, also in a project that pins only the grammar. Without a test query, no marked test is recognized and each is `not_a_test`.

```toml
[code.languages.rust]
include = ["src/**/*.rs"]
comment_prefixes = ["//", "///"]
grammar = { version = "0.24.2", checksum = "blake3:f03b54d5fcef88042d4645c2820c4a4bedbd4edaed2e01ad85e67b325c2d7149" }
tests = { commit = "3238eb12e14ee90dadc5549333728cc2b1ec1558", checksum = "blake3:a46bee31d5c205104d46b25e3629d2611afa554e496b21d7f033453e049ed51e" }
```

- The query is `queries/<language>/tests.scm` in Mara's repository at the pinned commit. A pin takes a whole commit hash, no branch, tag or short hash, because those can come to name another file.
- `mara code add <language>` takes the pinned commit, else the catalog's when the grammar comes from the catalog. `--tests <commit>` replaces the pin. A commit that neither the pin nor the catalog holds is trusted on first use, then held to its checksum. If the grammar is pinned in a form that cannot be edited in place, the command fetches it and says that it pinned no test query.
- To publish a fix, merge it to `main` first. Then name that commit in `crates/mara/src/cli/code/catalog.toml` and move the replaced checksum to `superseded` there. New pins take it, and existing ones become [outdated](code.mara.md#update-pins) with the next Mara. A project can take it at once with `--tests`.
- A Rust test is a function with an attribute whose path ends in `test`, such as `#[test]` or `#[tokio::test]`, or in `rstest`, `test_case` or `test_matrix`. The last three generate cases in a module with the function's name.
- A JavaScript or TypeScript test is a call of `test` or `it` with a title, also with Vitest's modifiers, such as `test.skip`, `it.skipIf(…)` and `test.each(…)`. `describe` and `suite` give the suites. A marker above the call belongs to it.
- A Bats test is a block `@test "title" { … }` whose `@test` starts a line, or a function, with `()` or `function`, that has `# @test` after its opening brace. A marker above it belongs to it, and [most markers in its body](#match-bats-cases-to-linked-tests). `setup`, `teardown` and helper functions are no tests.
- A Go test is a function without results or type parameters: `Test…` whose only parameter is a `*testing.T`, `Fuzz…` with a `*testing.F`, or `Example…` without parameters and with a comment that starts with `Output:` or `Unordered output:`. No lowercase letter follows the prefix. `TestMain`, benchmarks, helpers and methods are no tests. Mara also shows such a function outside a `_test.go` file, as `not_run`.
- A pgTAP test is a statement `SELECT`, also after `WITH`, whose only column is one assertion, such as `ok(…)`, `is(…)` or `has_table(…)`, or a function without parameters whose name starts with `test`, as `runtests()` finds it. The name of an assertion is its plain description, where a quote stays doubled, or the whole call. An assertion inside another statement, as in `UNION` or `PREPARE`, is no test. `plan`, `finish`, `skip`, `todo`, setup functions and your own assertion functions are no tests.
- A Lean test is a call of LSpec's `it`, `itBool`, `itCheck`, `itThunk`, `test`, `prop`, `propWith` or `propThunk`, or of one with an `x` before it, such as `xit`, with a title. The call starts a term or follows `<|`, `$` or `=>`. `describe`, `context` and `group` give the suites. A title that is computed or has an escape gives the call as the name, as `it s!"adds {n}"`. A marker above or inside the call belongs to it. Theorems and `#eval` are no tests.
- A Blood test is a `test "title" { … }` or a property test, `prop "title" (n: u64) { … }`, also with attributes, parameters or `provide`. The name is the title without its quotes, as source writes it: an escape such as `\"` or `$$` stays, and `$name` is plain text in a title. It has no suite, because a `namespace` encloses nothing. A marker above or inside the test belongs to it. Other functions are no tests.
- A call of another function, such as one that `test.extend` returns, is `not_a_test`. Put the marker on a call of `test` or `it`. Mara cannot see that such a call shares the line of a test with a [computed title](#when-a-case-fits-several-tests), and would give its case to that test. Keep them on separate lines.
- A JavaScript or TypeScript query pinned at commit `3238eb1` misses a title in parentheses or with a type, `await`, `new`, an assignment or a unary operator, as `test(name as string, …)`. On a shared line, the case of such a test can count for another one. Run [`mara code update`](code.mara.md#update-pins).
- An Apex test is a method with the annotation `@IsTest`, in any case and with any parameters, or with the older modifier `testMethod`. Its class is the suite. `@TestSetup` methods and helpers are no tests.
- A Python test is a function or method whose name starts with `test`. It starts with its first decorator, and a marker above or below a decorator belongs to it. Fixtures, everything inside a function, and the methods of a class that is no test class are no tests. A test class has a name that starts with `Test`, or a base class, as `unittest.TestCase` tests have. The classes give the suites.
- Mara does not read pytest's configuration, and shows a function as a test also when pytest does not collect its file or class. To mark tests of a class that others only inherit, give it a name that starts with `Test` and `__test__ = False`, and set `__test__ = True` in each subclass.
- A JavaScript or TypeScript test's name is the text of a plain title. A title with an escape, a substitution or an expression keeps its source form, as `` `adds ${n}` ``.
- The query uses the capture names of [Neotest](https://github.com/nvim-neotest/neotest): `@test.definition` and `@test.name` for a test, `@namespace.definition` and `@namespace.name` for a module or suite around it. A name captured in several nodes is the text from the first to the last. Mara adds `@test.derived` for a test whose cases can have other names, and `@test.excluded` for a node whose functions the runner does not collect. Where a grammar does not know the runner's syntax and reads a test's first line, body and end side by side, `@test.open` in the test and `@test.close` at the end extend it over the body: the lines that are indented deeper than the test and do not hold the text of `@test.definition`, and the end at the indentation of the test. `(#set! test.name.quoted)` leaves out the quotes that `@test.name` captured, and `(#set! namespace.name.quoted)` those of `@namespace.name`. A pattern with `(#set! line.start)` counts only where its first capture is the first text of its line. Tests, modules and suites own markers as the declarations of `tags.scm` do. A [given repository](code.mara.md#grammar-assets) can add the same captures to its `tags.scm` for another language.
- `@test.module.definition`, `@test.module.name` and `@test.module.path` capture a module that names its file. The Rust query finds `#[path = "…"] mod name;`. Mara follows it when the module is outside every inline module and the file is in the project. Below such a file, it follows inline modules and further modules with a `#[path]`.
- A pattern with these captures and a predicate that Mara does not evaluate makes the grammar `unavailable-grammar`.
- A pinned query that is not in the cache, does not match its pin or is no query of the pinned grammar makes the grammar `unavailable-grammar`.

## Report rows

`mara results read <report>...` prints a JSON list of `test_case` rows, which `--input test_case=@<file>` takes. It reads only the named reports and the file of `--cargo-metadata`, `--go-list` or `--sfdx-project`. For `blood` it also reads each file of `--source`. `--base-path` only has to exist, and each `--source` has to be a file in the project. With `--output <file>` it writes the list to that file instead and leaves an existing one as it was when it fails ([REQ-OUTPUT-FILE](hosts.mara.md#01MAMZPKHZAHYTPSPR4G41QKMH)); without the option it writes none. The file holds the list also with `--format json`, whose stdout has the rows in an object.

| Column | Holds |
| --- | --- |
| `run` | The [run that the report names](#what-mara-reads-from-each-runner), or an empty text |
| `candidate` | The value of `--candidate` |
| `case` | The case [as the runner names it](#what-mara-reads-from-each-runner) |
| `attempt` | 1 for the first [attempt](#what-mara-reads-from-each-runner) of the case, then one more for each later one |
| `result` | `pass`, `fail`, `error` or `skipped` |
| `path`, `line`, `suite`, `test` | One place where the case's test could be declared. The path is empty when the file is unknown. The line is 0 when the report gives none |

- A case has a row for each attempt and each place.
- Mara refuses a report or the file of `--cargo-metadata`, `--go-list` or `--sfdx-project`, or a Blood source, over 64 MiB, and an XML report with a DTD.

### What Mara reads from each runner

The runner is the value of `--reporter`. An attempt is one result that Mara takes from the report for a case. Most are one execution each. The last column names the case that a failure outside the tests gives, and its result.

| Runner | Report | Option | `run` | `case` | Line | Attempts | Failure outside tests |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`nextest`](#match-nextest-cases-to-linked-tests) | JUnit XML | `--cargo-metadata`, the output of `cargo metadata` | nextest's UUID | `<binary> <test>` | None | The first execution and each retry | A setup script: `@setup-script:<name> <name>`, with nextest's result. One that passed is a case too |
| [`pytest`](#match-pytest-cases-to-linked-tests) | JUnit XML in the `xunit1` form | None | The start time | pytest's node ID, as `tests/test_a.py::TestA::test_b[1]`, or `<classname>::<test>` when the reported class name does not match the module of the file, as `web.test_notes::test_retries` or `web.test_notes.TestLocal::test_opens` for a function of another file | The first line of the function, with its decorators | Each time that the report repeats the case, for another run or for a cleanup that failed after the test did. A `pass` before another attempt becomes `fail`, because the report leaves out that failure | A module that could not be imported: `<file>`, `error`. A failure of pytest itself: `pytest::internal`, `error` |
| [`vitest`](#match-vitest-cases-to-linked-tests) | JSON | None | The start time | `<file>:<line> <suites> > <test>` | The line of the test's call | One, or a `fail` and a `pass` for a test that passed after any number of retries. A test that never ended, because its worker crashed, is `error` | A file that did not load, or whose tests do not explain its failure, as when `afterAll` failed: `<file>`, `error` |
| [`go-test`](#match-go-test-cases-to-linked-tests) | The events of `go test -json` | `--go-list`, the output of `go list -json` | The time of the first event that has one | `<import path> <test>` | None | Each start of the test. One that never ended is `error` | A package that failed or never ended, when no test failed or was cut off: `<import path>`, `error` |
| [`bats`](#match-bats-cases-to-linked-tests) | JUnit XML | `--base-path`, the first path that Bats was given | The time that Bats gives the results of the file | `<file> <title>` | None | One. The report shows no retry | `setup_file` or `setup_suite`: `setup_suite <title>`, `fail` |
| [`pg_prove`](#match-pgtap-cases-to-linked-tests) | A directory with the TAP of each script. Mara reads every file below it | None | Empty | `<script> <number> <description>` | None | One | A script that stopped, ran another number of assertions than it planned or numbered them wrongly: `<script>`, `error`. A script whose plan skips everything, as `1..0 # SKIP`, is the same case with `skipped` |
| [`lspec`](#match-lspec-cases-to-linked-tests) | The console output in color | `--source`, once for each file with tests | LSpec's seed | `<groups>/<title>`, with `/` between groups | None | Each run of a test with these groups and this title | A resource of `beforeAll`: `<groups>/resource: <description>`, `fail` |
| [`apex`](#match-apex-cases-to-linked-tests) | The JSON of `sf apex run test` | `--sfdx-project`, the project's `sfdx-project.json` | The ID of the test run, or the start time of a synchronous run, which has none | `<class>.<method>`, with `<namespace>.` before it if there is one | None | One | A class that does not compile in the org: `<class>.<compile>`, `error` |
| [`blood`](#match-blood-cases-to-linked-tests) | The output of `blood test --json` | `--source`, once for each file with tests | Empty | `<namespace>.<title>`, or `<title>` without a namespace | None | One | None. Mara refuses the report of a run that Blood refused |

### Add a runner

A new runner adds these parts:

1. Its entry in `RUNNERS` in `crates/mara/src/cli/results/runners.rs`, with a decoder for its report and a placing for its cases. The entry has the runner's option, if it needs one. Use the shared stages in `cases.rs` ([ADR-REPORTER-PROFILES](#01MAF9GSPE8STDVGBSK8RXY3X8)).
2. For an XML report, a profile in `crates/mara/src/cli/results/reporters.toml`. It says where the report holds each value, as a path from its `testcase` element, and can extend another profile. The paths are a subset of XPath 1.0: `@attribute` and `ancestor::element[1]/@attribute`.
3. A real report in `crates/mara/tests/fixtures/results/`, with the source of its tests.
4. Its row in the table of reader cases, in the suite `crates/mara/tests/results/`. That table holds every reader to the same reports, options and refusals. Give the reason for a case that the runner cannot have.
5. Its row in the table of lean views, in the suite `crates/mara/tests/template/`. That table checks `test-results`, `unmatched-cases` and `tests-passed` with the real report.
6. Its row in the [table of runners](#what-mara-reads-from-each-runner), a guide on this page, and a decision that says why Mara reads this report.

## Requirements

---

<a id="01MAF9GSPEPVZKQPP9YXZ8Z090"></a>

## Find test declarations in source

| Type | Requirement |
| --- | --- |
| ID | REQ-TEST-DECLARATIONS |
| Status | Accepted |
| Derives from | [REQ-CODE-MARKER-LINKS](code.mara.md#01M7BF6GPD85NN3TCFJE7RCKWB) |

At the grammar level, `test_declaration` holds a row for each test that a [test query](#test-declarations) finds: its path, first and last line, the names of the modules or suites around it joined with `::`, its name, and whether its cases can have other names. `test_occurrence` numbers the tests that have the same first line, suite and name, so that identical tests stay apart. `test_module` holds one row for each module that names its file. A file that fell back to the basic level gives no row.

---

<a id="01MAF9GSPE1MZA087RS4QKC7E4"></a>

## Read a runner's report without losing a case

| Type | Requirement |
| --- | --- |
| ID | REQ-READ-TEST-REPORT |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

`results read` gives [rows](#report-rows) for every case and attempt in the named reports, including cases whose file is unknown. If a report, or a file that Mara reads for the runner's option, cannot be read, is malformed or lacks a required value, the operation fails and prints no rows.

---

<a id="01MAF9GSPEZ6HDXQZYXARKRX64"></a>

## Show the results of linked tests

| Type | Requirement |
| --- | --- |
| ID | REQ-LEAN-TEST-RESULTS |
| Status | Accepted |
| Derives from | [REQ-LEAN-CHANGE-IMPACT](project.mara.md#01MAF4NS5NNA0VVWFHBA4XG0FM) |

In a lean project, `test-results` shows for each non-retired contract the [state](#read-the-states) of every case of every test linked with `verifies`. A case counts for a test only when exactly one declaration [fits it](#01MAFH527C2BWJ88XK696QHSZR). Every linked test has a row, and a missing, stale, ambiguous or repeated result is never shown as `pass` unless all its attempts passed for the requested candidate.

---

<a id="01MAGVTTTQ7H0ME3EC8WZ913EK"></a>

## Show the results of every test

| Type | Requirement |
| --- | --- |
| ID | REQ-LEAN-TEST-EXECUTION |
| Status | Accepted |
| Derives from | [REQ-LEAN-TEST-RESULTS](#01MAF9GSPEZ6HDXQZYXARKRX64) |
| Derives from | [REQ-TEST-DECLARATIONS](#01MAF9GSPEPVZKQPP9YXZ8Z090) |

In a lean project, `test-execution` shows the [state](#read-the-states) of every case of every [test in source](#test-declarations) for the one requested candidate, and how many contracts link the test. It never shows a test without a case as `not_run` unless the results are complete. If the candidate, complete results, a complete code scan or a document is missing, a row says so.

---

<a id="01MAFBT2VR6YNH2PSG0GK0NKYS"></a>

## Gate contracts on the results of their linked tests

| Type | Requirement |
| --- | --- |
| ID | REQ-LEAN-TEST-GATE |
| Status | Accepted |
| Derives from | [REQ-LEAN-TEST-RESULTS](#01MAF9GSPEZ6HDXQZYXARKRX64) |

In a lean project, `tests-passed` passes a named contract only when it has a linked test and every linked test is `pass` in `test-results` for the one requested candidate. It fails a contract without a linked test or with one in any other known state. It is unavailable when unsupplied results, unread code, several candidates or a failure that fits no declaration could hide a failure of a linked test.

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

- **Decision** Write one test query per language, with Neotest's capture names. `mara code add` downloads it from Mara's repository and pins it apart from the grammar, so a fixed query needs no Mara release and a grammar pin stays valid without one.
- **Decision** Pin the query by commit. Git keeps the file of a commit unchanged, so a pin can be fetched again after any later fix.
- **Rejected** Numbered versions of the query. Each needs a copy of the file, and nothing stops an edit of a published one.
- **Rejected** Mara's release tags. A fix then waits for a release.
- **Rejected** A repository of its own. A query change is tested with the scanner that runs it.
- **Rejected** The queries inside the binary or the npm package. A fix then waits for a Mara release.
- **Rejected** One checksum for the grammar and the query. Each fix would then replace the pin of an unchanged grammar.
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

- **Decision** Read every runner's report in three stages. Decode its format, normalize it into cases with their attempts, then place each case with what the runner's option supplies. The stages share one implementation of what runners have in common, and one table in `crates/mara/src/cli/results/runners.rs` lists each runner with its option and its reader.
- **Decision** Decoders are written in Rust. For XML, that is one reader and a TOML profile per reporter. Mara evaluates only the XPath forms that a shipped profile uses. The JSON reports of [Vitest](#01MAFH525G4P32NC704763CMC6), [Go](#01MAHR20Z65VPV0WQ88Q93MCT4), [Salesforce](#01MAJ26N7JW22BSD2TS8G4DC62) and [Blood](#01MAT8N0R7FFFXJX81AAQNN79Q) have readers of their own.
- **Rejected** A full XPath engine. The pure Rust crates for XPath 1.0 had their last release in 2018 or 2019, and `libxml` needs a C library.
- **Rejected** Tree-sitter queries over reports. A capture is source text with its escapes and entities, and the parser recovers from a report that was cut short, which Mara must refuse. TAP and LSpec's console report have no grammar, and `results read` would need pinned grammars.
- **Rejected** `barnacle_core`, which drops the run, files, properties and the results of single attempts.

---

<a id="01MAFBT2ZB44DK6M198TFATJM8"></a>

## Let the lean gate judge results only

| Type | Decision |
| --- | --- |
| ID | ADR-GATE-LINKED-TESTS |
| Status | Accepted |
| Justifies | [REQ-LEAN-TEST-GATE](#01MAFBT2VR6YNH2PSG0GK0NKYS) |

- **Decision** `tests-passed` judges the contracts that a request names by the states of their linked tests. Flaky and skipped tests fail it, because neither shows that the behavior holds in this candidate.
- **Decision** Count a marker on something that is no recognized test as a failure. Ignoring it would pass a contract whose check Mara cannot see.
- **Rejected** An invariant. Validation has no results, and documentation stays valid when a test fails.
- **Rejected** Judging whether the tests cover the contract. A read-only check once passed for a claim that also required safe deletion, and no fact that Mara has can tell the two apart.
- **Rejected** Verification and evidence documents in lean. The engineering template has them.

---

<a id="01MAGVTVGRDHM5XBGE6J0XBBSZ"></a>

## Show unlinked tests in a view of their own

| Type | Decision |
| --- | --- |
| ID | ADR-ALL-TESTS-IN-A-VIEW |
| Status | Accepted |
| Justifies | [REQ-LEAN-TEST-EXECUTION](#01MAGVTTTQ7H0ME3EC8WZ913EK) |

- **Decision** `test-execution` and `test-results` read one relation of results, so a linked test has the same states in both.
- **Decision** Missing evidence is a row, not an empty result. Tests in a file that could not be scanned would otherwise be left out without a word.
- **Rejected** Rows for unlinked tests in `test-results`. They have no contract, and the gate reads the view.
- **Rejected** A gate over all tests. The runner already fails on a failed test, and which skipped or missing tests a project accepts is its own policy.

---

<a id="01MAFH525G4P32NC704763CMC6"></a>

## Read Vitest's JSON report

| Type | Decision |
| --- | --- |
| ID | ADR-VITEST-JSON-REPORT |
| Status | Accepted |
| Justifies | [REQ-READ-TEST-REPORT](#01MAF9GSPE1MZA087RS4QKC7E4) |

- **Decision** Read the report of Vitest's `json` reporter, with `--includeTaskLocation`. It gives the file, the line of each call, the suites apart from the title, and the tests that never ended.
- **Rejected** Its JUnit report. When a worker crashes, it shows the tests that never ran as passed. It has no line, and it joins suites and title with ` > `, which a title can hold too.
- **Rejected** A reporter of Mara's own. Each project would load another package.
- **Rejected** Profiles for JSON reports. Vitest writes one tree of results, and Go a list of events.

---

<a id="01MAFH527C2BWJ88XK696QHSZR"></a>

## Fit a case by its line, else by its name

| Type | Decision |
| --- | --- |
| ID | ADR-FIT-BY-LINE-OR-NAME |
| Status | Accepted |
| Justifies | [REQ-LEAN-TEST-RESULTS](#01MAF9GSPEZ6HDXQZYXARKRX64) |

- **Decision** A case with a line fits the test whose lines hold it. A plain title must also be equal, so that source edited after the run gives no result to another test. A [derived name](#test-declarations) cannot be compared.
- **Decision** A case that fits two tests of one line proves neither, whether their titles are computed or their line, suite and name are equal. The report rows have no column to tell them apart.
- **Decision** A case without a line fits the test with its path, modules and name. It also fits a Rust function whose macro generates cases, when it is in the module with that function's name.
- **Rejected** Preferring the plain title when a computed one on the same line also fits. The computed title can be equal to it, and its pass would then count for a test that did not run.
- **Rejected** Patterns from titles, as `adds .*` for `adds %i`. A case can fit the pattern of another test, and a wholly computed title fits everything.

---

<a id="01MAH8S2F1TARR8MN78FC1WRPE"></a>

## Read pytest's own JUnit report in its `xunit1` form

| Type | Decision |
| --- | --- |
| ID | ADR-PYTEST-XUNIT1-REPORT |
| Status | Accepted |
| Justifies | [REQ-READ-TEST-REPORT](#01MAF9GSPE1MZA087RS4QKC7E4) |

- **Decision** pytest is the runner for Python, also for `unittest` classes. Its own JUnit reporter needs no plugin, and the `xunit1` form gives the file, line, classes and values of each case.
- **Decision** Place a case by its file, line and name. pytest reports the line of the first decorator, so the declaration of a decorated test starts there too.
- **Rejected** Placing a case by its classes and name. A decorator or a second definition can put another function under that name, and its pass would count for a test that never ran.
- **Rejected** The default `xunit2` form. It has neither file nor line, and `a.b.C` can be a class `C` in `a/b.py` or `b.C` in `a.py`.
- **Rejected** The plugins `pytest-json-report` and `pytest-reportlog`. Each project would install another package for values that the built-in report has.
- **Rejected** The runner of `unittest`. It writes no report.
- **Rejected** Finding pytest's root directory from the project's files. pytest takes it from its arguments and configuration files, and a wrong guess gives a result to a test in another file.

---

<a id="01MAHBJ8G25VZ5JQXB9VKNR2SX"></a>

## Read Bats's JUnit report from the path that Bats was given

| Type | Decision |
| --- | --- |
| ID | ADR-BATS-JUNIT-REPORT |
| Status | Accepted |
| Justifies | [REQ-READ-TEST-REPORT](#01MAF9GSPE1MZA087RS4QKC7E4) |

- **Decision** Bats is the runner for Bash and POSIX sh. It tests a script from outside, so one suite covers both shells, and its own JUnit report needs no plugin.
- **Decision** Require `--base-path`. The report names files from the first path that Bats was given and never names that path.
- **Decision** Place a case by its file and title only. Mara does not compute a title that Bash expands, and shows such a test as `not_run`.
- **Rejected** Finding the file by the end of its path. `test/a.bats` and `test/unit/a.bats` can hold equal titles, and a pass would count for the wrong one.
- **Rejected** The TAP report. It has no file for a test that passed.

---

<a id="01MAJ26N7JW22BSD2TS8G4DC62"></a>

## Read Salesforce's JSON report and find classes in its package directories

| Type | Decision |
| --- | --- |
| ID | ADR-SALESFORCE-JSON-REPORT |
| Status | Accepted |
| Justifies | [REQ-READ-TEST-REPORT](#01MAF9GSPE1MZA087RS4QKC7E4) |

- **Decision** `sf apex run test` is the runner for Apex, which runs only in an org. Its JSON report needs no plugin and has the namespace, class and method of each case as separate values.
- **Decision** Require `--sfdx-project` and find `<class>.cls` in the package directories. An org holds one class of each name in a namespace, so class and method identify a test. Two files for one class leave its cases to neither.
- **Decision** Give a file only to a case without a namespace or with the project's own. A managed package can hold a class of the same name.
- **Rejected** Its JUnit report. It joins the namespace and the class in one value, and a skipped test looks like one that passed.
- **Rejected** `FullName`. It joins the namespace with `.` for a test that passed and with `__` for one that failed.
- **Rejected** The line in a stack trace. A test that passed has none.
- **Rejected** Finding the class among all indexed files. A copy outside the package directories is never deployed, and would make each case `ambiguous`.
- **Rejected** Reading the org from Mara. It would need a login, and the results of an earlier run could differ from the report.

---

<a id="01MAHR20Z65VPV0WQ88Q93MCT4"></a>

## Read the events of go test and find files with go list

| Type | Decision |
| --- | --- |
| ID | ADR-GO-TEST-JSON |
| Status | Accepted |
| Justifies | [REQ-READ-TEST-REPORT](#01MAF9GSPE1MZA087RS4QKC7E4) |

- **Decision** `go test` is the runner for Go. Its `-json` events need no other tool, and they show the tests that never ended, repeated runs and failures of a package outside its tests.
- **Decision** Require `go list -json`. The events name only an import path, and `go list` gives the directory and the test files of each package for the same build tags.
- **Decision** Give a case one place in each test file of its package, and require exactly one declaration there. A passed test then never counts for a function of the same name in another package or in a file that was not compiled.
- **Rejected** gotestsum and its JUnit report. Each project would install another tool for values that the events have.
- **Rejected** Finding packages from `go.mod` and directories. Mara would have to repeat Go's rules for workspaces and build tags, and a wrong guess gives a result to another test.
- **Rejected** The line in a test's output. A test that passes without a message has none.
- **Rejected** Declarations for subtests. Their names are values at run time, as in a table of cases.

---

<a id="01MAHQYPH6CGDT4MHHERYWQWBB"></a>

## Read the TAP that pg_prove keeps

| Type | Decision |
| --- | --- |
| ID | ADR-PGTAP-RAW-TAP |
| Status | Accepted |
| Justifies | [REQ-READ-TEST-REPORT](#01MAF9GSPE1MZA087RS4QKC7E4) |
| Justifies | [REQ-LEAN-TEST-RESULTS](#01MAF9GSPEZ6HDXQZYXARKRX64) |

- **Decision** pgTAP is the test framework for PostgreSQL and `pg_prove` its runner. Read the TAP that `pg_prove` keeps for each script with `PERL_TEST_HARNESS_DUMP_TAP`. It needs no plugin, and a file's path below the directory is that of the script.
- **Decision** Take a script's own assertions as cases. For a function that `runtests()` ran, take one case, because its body is only a string to the grammar. A skipped assertion or one that failed after `todo()` decides its result, because pgTAP passes such a function.
- **Decision** Take the last argument for the description only where every overload of pgTAP that the call can mean reads it so. The number of arguments is not enough. With four, `function_returns` ends with a description or, after an array, with the type. In a doubtful call the name is the whole call, which no case has. A wrong guess would let another assertion's pass count for a failed one.
- **Decision** Give a case with `# TODO` in its line a place for each description that pgTAP writes so, because it does not escape a `#` in one. When two of them are in the script, the case is `ambiguous`.
- **Decision** Place a function by its name with the schema, in any file. The TAP does not say where the database got it from.
- **Decision** Report a script that stopped as one more case and keep the results before it. Refusing it would hide the results of every other script.
- **Rejected** The JUnit report of `TAP::Formatter::JUnit`. It is a separate module, changes the names of files, and shows skipped and expected failures as plain cases.
- **Rejected** The output of `pg_prove --verbose`. It mixes the results with messages for people.

---

<a id="01MAHNACN4WRNQNYPM4EFQACS1"></a>

## Read LSpec's console report with its sources

| Type | Decision |
| --- | --- |
| ID | ADR-LSPEC-CONSOLE-REPORT |
| Status | Accepted |
| Justifies | [REQ-READ-TEST-REPORT](#01MAF9GSPE1MZA087RS4QKC7E4) |

- **Decision** LSpec is the runner for Lean 4. Read the output of its own console, because it writes no other report. Its last line counts the tests, and each line has a known form, so Mara refuses a report that ends early or that it reads differently.
- **Decision** Require the colors. They mark where a title ends. Without them, `adds: twice` can be a title or a title with a message. Refuse a title, message or reason with colors of its own, because it could look like the lines of other tests.
- **Decision** Require `--source`. The report names no file, so the caller says where the tests can be. Mara looks for each case in all of these files, and a name that two tests have proves neither.
- **Accepted limit** Mara reads dim text between the title of a passed test and its time as the result of a property. A title that itself ends in dim text has the same bytes, so Mara leaves that end out of the title.
- **Rejected** Accepting only LSpec's own `(<n> tests, seed <n>)` there. A project's `IsTest` instance can print any summary, and Mara would refuse its valid report.
- **Rejected** Looking for a case's name in every Lean file. A case could count for a test that another executable runs.
- **Rejected** A `TestProcessor` of Mara's own that writes JSON. Each project would load another package.
- **Rejected** The place that a failed test prints. It is that of the assertion, and a test that passed prints none.

---

<a id="01MAT8N0R7FFFXJX81AAQNN79Q"></a>

## Read Blood's JSON report with its sources

| Type | Decision |
| --- | --- |
| ID | ADR-BLOOD-JSON-REPORT |
| Status | Accepted |
| Justifies | [REQ-READ-TEST-REPORT](#01MAF9GSPE1MZA087RS4QKC7E4) |

- **Decision** Read the object that `blood test --json` prints, because Blood has no JUnit option and its other output is for people. The report has no format version, so Mara refuses an unknown `stop` value, a missing field and counts that differ from the tests. The reader was made for Blood 0.0.24.
- **Decision** A cached pass is `pass`. Blood reports the last pass of a test when nothing that the test reaches has changed. The maintainer accepted this as evidence on 2026-12-26. The [guide](#match-blood-cases-to-linked-tests) says how to have CI run every test.
- **Decision** `Failed`, `Timeout` and `Crash` are `fail`, as Blood counts them. `Gap`, `Drift` and a test that does not compile are `error`, because Blood gives no verdict on them.
- **Decision** Refuse a pass that Blood itself would not count, by the rule of its `k2_classify_choice`: with a time to search, the test used up that time, and otherwise it ran all its cases.
- **Decision** Refuse a report whose top-level `refusals` name something other than a test in it. Blood then ran no test or not those that it was asked for, as when one namespace has two tests of one name.
- **Decision** Require `--source` and scan each file for its `namespace` lines and the titles and lines of its tests. The report names no file, and a case is `<namespace>.<title>`, where both parts can hold dots. The line keeps tests of one title below two namespaces of a file apart.
- **Decision** Read each name as Blood's lexer does. The report has a title without its escapes and a namespace without comments, lines and the `r#` of `r#test`. So Mara decodes the title to find the case, and places it by the title as source writes it, which Mara's test query has. An escape that Blood does not know refuses the source. A test that Mara left out could give its result to another one of its name.
- **Decision** Give no place to a case of the name of a test with a raw string as its title. Mara's test query does not find that test, so another test of the name would look like the only one. Refuse a source with a block string as a title: no test of Blood's own repository has one at v0.0.24.
- **Rejected** Placing a case by the namespaces of the files alone, or by titles as source writes them. In a run of Blood 0.0.24, `"a\\n"` was reported as source writes the title of another test, `"a\n"`, which failed.
- **Rejected** Splitting a case's name at its last dot. The title `keeps v1.2 names` would lose its start.
- **Rejected** The namespace as the suite of a test. In Blood's grammar a `namespace` line encloses nothing, so the test query cannot capture it.
- **Rejected** The place that a failure prints. A test that passed has none.

---

<a id="01MAYPBBVMSK3XHZ7VAJ6YPHE6"></a>

## Keep distinct Blood test locations ambiguous

| Type | Decision |
| --- | --- |
| ID | ADR-BLOOD-CASE-LOCATIONS |
| Status | Accepted |

- **Decision** A Blood case with two distinct test locations in the named sources proves neither. Keep the case ambiguous if the scan misses one location. A missing declaration does not tell us which test ran.
- **Decision** Keep each [reported place](#01MAT8N0R7FFFXJX81AAQNN79Q) and attempt. Count the same place once. Keep the current report columns and the [matching rules](#01MAFH527C2BWJ88XK696QHSZR) for suites that name possible files without locating a declaration.
- **Rejected** Counting all candidate files as known tests. LSpec names every source file for each case. Only one of those files may contain the test.
