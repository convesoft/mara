---
title: Hold every catalog language to the same indexing cases in one table
status: done
type: task
tags:
  - indexing
  - audit
parent: mara-yp4pek
blocked_by:
  - mara-z412bw
created_at: 2026-12-24T08:31:01Z
closed_at: 2026-12-25T10:31:54Z
---

Goal: each language of the catalog is checked for the same indexing cases from one table, and what only one language has stays in its own file.

Context: found by the audit of mara-yp4pek at `6721d25`, from a survey of `crates/mara/tests/code/`. Locations are as of that commit; verify each before changing it. Each language's file was written by its own issue.
- The files repeat four cases with their own sources: the declaration that owns a marker, with lookalikes in strings; `get <path>:<line>` of the declaration's lines; one `unavailable-grammar` that names `mara code add <language>` and then basic links; and the block that `code add <language>` declares.
- `falls_back` (`grammar.rs` near 265) fixes Rust and `src/login.rs`, so eight languages wrote the case again, about 185 lines around a core of 7.
- `add.rs` near 888 holds a path, a sample and a declaration for all twelve languages. Only the ignored test that uses the network reads it.
- Not tested: the owner of a marker and `get` for JavaScript, and for TypeScript outside `add.rs` near 765; the fallback for Python, JavaScript and TypeScript; the block that `code add` declares for shell, which checks a block that the test wrote (`shell.rs` near 64 and 99), and for Go, HTML, Lean, Python, JavaScript and TypeScript; the refusal of an edit without the grammar for any language but HTML, CSS and Rust.
- The fallback tests of Lean and CSS do not check the line of the pin, and that of Postgres checks only the code (`lean.rs` near 181, `css.rs` near 220, `postgres.rs` near 258).
- The test declarations of each framework are in `declarations.rs`, but those of Apex in `apex.rs` near 182 and those of pgTAP in `postgres.rs` near 477, which builds the program and `[queries.found]` again in place of `declarations::project`. That `found` is empty before the test query is checked for Rust, Go, Python and Apex only.

- [x] The table of `add.rs` drives the four cases for each language of the catalog
- [x] The suite takes the languages from the catalog, and fails for a language without a row
- [x] `falls_back` takes the language and the file
- [x] Each case that is not tested above has a test, or the table says why the language cannot have it
- [x] The test declarations of Apex and pgTAP use the helpers of `declarations.rs`
- [x] Postgres still loads its grammar of 15 MB once for its cases
- [x] `docs/code.mara.md` says what a new language adds: its catalog entry and queries, its row in the table of fixture grammars and its row in the table of cases. AGENTS.md links to it
- [x] Every `@mara` marker stays on a test that proves what it proved before

Plain helpers and tables in the existing suite, no test framework. Verifies REQ-CODE-MARKER-LINKS, REQ-ONLY-CODE-COMMANDS-DOWNLOAD and REQ-TEST-DECLARATIONS.

## Summary of Changes

- `crates/mara/tests/code/languages.rs` has the table `CASES`, one row for each language of the catalog, with the include patterns, comment prefixes, lines and owners written out. One test runs the four cases for each language, on a thread each: the block that `code add` writes from the shipped entry, the owner of each marker, `get`, and the fallback with the refused rename. Each language's process loads its grammar once, that of Postgres too.
- The languages come from `catalog.toml`. A catalog language without a row, or a row without a catalog language, fails the suite. The ignored test in `add.rs` that uses the network reads the same rows.
- `falls_back` and `refused` in `grammar.rs` take the language, and `falls_back` the file and the expected links. They replace the fallback tests of Apex, CSS, Go, HTML, Lean, Postgres, shell and YAML.
- The tests of Apex and pgTAP use the helpers of `declarations.rs`. Its new `tested` checks that the grammar alone finds no test for Go, Python, Apex, JavaScript, TypeScript, shell and Lean.
- `docs/code.mara.md` has "Add a built-in language", and AGENTS.md links to it.

Proof:

- `pnpm run checks:fast` exits 0. `cargo nextest run -p mara --test code`: 99 passed. The ignored network test passes against the real repositories.
- With temporary source edits, since reverted, each case failed: a dropped include pattern (JavaScript), an owner without its name (CSS), a last line one too low in `get` (Postgres), the pin's line one too high (Go), template strings read as comments (JavaScript and TypeScript), and no refusal of the rename (the other ten languages). An entry for `ruby` in the catalog failed both tests of `languages.rs`.
- Names and `@mara` markers of the tests before and after: the only `verifies` markers that moved are those of the replaced tests and the fallback part of the Postgres test. They are on the table's test.

Ruled out:

- One test per case. Each would load the Postgres grammar of 15 MB again.
- A check that Postgres finds no pgTAP test before the test query is pinned. It needs a second load of the grammar.
- Expected values from `grammars::declaration`. The rows write them out, because the fixture table has another prefix for Rust.

## Review of the first head

The review found no defect. Two points were added: `shell_functions_own_their_markers` checks again that a `.sh`, a `.bash` and an extensionless file keep their links without the grammar, and the row of PostgreSQL says why no test checks that its grammar alone finds no test.
