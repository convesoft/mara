---
title: Give the code tests one helper for each step of a grammar fixture
status: done
type: task
tags:
  - indexing
  - audit
parent: mara-yp4pek
created_at: 2026-12-24T08:30:25Z
closed_at: 2026-12-25T09:51:21Z
---

Goal: a test that needs a grammar takes its file, version, tags query and comment prefixes from one table, and each step of setting it up exists once.

Context: found by the audit of mara-yp4pek at `6721d25`, from a survey of `crates/mara/tests/`. Locations are as of that commit; verify each before changing it. The survey did not read `daemon/`, `hosts/`, `edits.rs`, `facts.rs` or `markers.rs` in full.
- A fixture grammar is cached and pinned by `install_grammar` and `install_tests` (`code/main.rs` near 167 and 194), and again by `project_in` (`template/results.rs` near 24), `pin_rust` (`performance/lean.rs` near 55), `install_rust_grammar` (`performance/work_counters.rs` near 196), `daemon/grammar.rs` near 21, `daemon/client.rs` near 611, `hosts/fixtures.rs` near 85 and 143, and `cache_dir` (`code/add.rs` near 21).
- `GRAMMARS` (`support/grammar_server.rs` near 14) is the table of fixtures. The file names, as `bash` for shell and `lean-lazy` for Lean, the versions and the use of `queries/<language>/tags.scm` for a grammar without a tags query are typed again in `template/results.rs` near 26 to 40 and its ten callers, in `hosts/fixtures.rs` near 85 and in `daemon/grammar.rs` near 27.
- Serving a fixture and running `code add --repository --version` is written out in `shell.rs`, `yaml.rs`, `apex.rs`, `postgres.rs`, `go.rs`, five places of `add.rs` and `performance/warm_code.rs`. Only `performance/code_add.rs` has a helper, for Rust.
- `[code.languages.<name>]` is appended by hand in 13 places. `CODE` (`code/main.rs` near 43) declares Rust, Python and TypeScript in every project, and `install_grammar` panics without the block. `javascript()` cuts the TypeScript table out of the text (`declarations.rs` near 263).
- Code links are read from `relation list` by `links` (`grammar.rs` near 68), `code_links` (`main.rs` near 312), `endpoints` (`add.rs` near 51), `sources` (`edits.rs` near 168), `owners` (`shell.rs` near 73) and `links` (`postgres.rs` near 154). One `owner` closure is in `declarations.rs` three times (near 420, 524, 1078).
- A test catalog is written by `add.rs` near 280, which fixes `extensions = ["rs"]`, by `update.rs` near 46 and by `css.rs` near 238.
- `html.rs` says that it runs through `mara mcp` and makes no MCP call. `update.rs` near 28 puts a stand-in query in place of "Python, which has none", and `queries/python/tests.scm` exists.

- [x] One table gives each fixture grammar's file, version, tags query and comment prefixes, and every suite reads it
- [x] One helper each caches and pins a grammar with its test query, serves it and runs `code add`, declares a language, reads code links, and writes a test catalog
- [x] A project declares only the languages that its test names
- [x] Each test asserts what it asserted before, and every `@mara` marker stays on its test
- [x] The two comments say what the code does
- [x] `.github/scripts/integration-scope.sh` selects the suites that share a helper

Plain helpers in `crates/mara/tests/support/`, no test framework. Changes no proof of REQ-CODE-MARKER-LINKS, REQ-ONLY-CODE-COMMANDS-DOWNLOAD or REQ-TEST-DECLARATIONS.

## Summary of Changes

`support/grammars.rs` holds the table of fixture grammars (language, version, module, tags query, comment prefixes) and the one helper for each step: declare a language, cache a grammar, pin it, install its test query. `code`, `daemon`, `hosts`, `performance` and `template` use it. `support/grammar_server.rs` serves a row and gives its `code add` arguments. In the `code` suite, `catalog.rs` writes every test catalog from the shipped entries (`Catalog::shipped` replaces only their hosts, `Catalog::new` also drops the test queries and replaced checksums), `grammar::code_links` is the one reader of code links, and `Project::new` takes the languages that the test names. `integration-scope.sh` selects those five suites for the new helper file.

Proof: each of the four commands of `pnpm run checks`, run on its own, exit 0 (790 nextest cases of `mara`, 51 performance cases). Every test name from before is kept, `adds_a_missing_language_beside_declared_ones` is new, and each `@mara` marker is on the same test.

Two checks that the first version of this change lost are back, each proven with a temporary source edit:
- `code_add_declares_css_from_the_shipped_catalog` reads the whole shipped entry. A duplicated tags URL in `catalog.toml` fails it with `checksum-mismatch`.
- `adds_a_missing_language_beside_declared_ones` compares the whole configuration after `code add yaml` beside Rust and Python. A second `[code]` table written by `pin.rs` fails it, and no other test of the `code` suite. The ignored tests, among them the one that downloads from other machines, were not run.

Inputs that differ, with the same assertions:
- Rust fixtures that declared only `//`, or `//` and `///`, now have the table's `//`, `///` and `*`, the corpus of `support/corpus.rs` included. The cases in `template/changes/scan.rs` and `performance/warm_code.rs` that change the prefixes therefore remove two in place of adding one. No expected work count or limit changed.
- The corpus declares Rust at the end of its configuration, not before the template's programs.
- `update.rs` uses Mara's Python test query in place of a stand-in.
- Test catalogs have the shipped URL paths, extensions and prefixes.
- The tests of `code add` for YAML, Apex and PostgreSQL start without a declared language.

Left as they are: `daemon/fresh.rs`, `daemon/parity.rs`, `reads/relations.rs` and `programs/inputs.rs` declare Rust at the basic level and use no fixture grammar.

Ruled out: comment prefixes per suite, which would keep a second place to edit; an `extensions` column, because the shipped catalog has them; the link reader and the catalog writer in `support/`, because only the `code` suite uses them.
