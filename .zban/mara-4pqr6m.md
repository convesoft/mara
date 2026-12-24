---
title: Hold every catalog language to the same indexing cases in one table
status: todo
type: task
tags:
  - indexing
  - audit
parent: mara-yp4pek
blocked_by:
  - mara-z412bw
created_at: 2026-12-24T08:31:01Z
---

Goal: each language of the catalog is checked for the same indexing cases from one table, and what only one language has stays in its own file.

Context: found by the audit of mara-yp4pek at `6721d25`, from a survey of `crates/mara/tests/code/`. Locations are as of that commit; verify each before changing it. Each language's file was written by its own issue.
- The files repeat four cases with their own sources: the declaration that owns a marker, with lookalikes in strings; `get <path>:<line>` of the declaration's lines; one `unavailable-grammar` that names `mara code add <language>` and then basic links; and the block that `code add <language>` declares.
- `falls_back` (`grammar.rs` near 265) fixes Rust and `src/login.rs`, so eight languages wrote the case again, about 185 lines around a core of 7.
- `add.rs` near 888 holds a path, a sample and a declaration for all twelve languages. Only the ignored test that uses the network reads it.
- Not tested: the owner of a marker and `get` for JavaScript, and for TypeScript outside `add.rs` near 765; the fallback for Python, JavaScript and TypeScript; the block that `code add` declares for shell, which checks a block that the test wrote (`shell.rs` near 64 and 99), and for Go, HTML, Lean, Python, JavaScript and TypeScript; the refusal of an edit without the grammar for any language but HTML, CSS and Rust.
- The fallback tests of Lean and CSS do not check the line of the pin, and that of Postgres checks only the code (`lean.rs` near 181, `css.rs` near 220, `postgres.rs` near 258).
- The test declarations of each framework are in `declarations.rs`, but those of Apex in `apex.rs` near 182 and those of pgTAP in `postgres.rs` near 477, which builds the program and `[queries.found]` again in place of `declarations::project`. That `found` is empty before the test query is checked for Rust, Go, Python and Apex only.

- [ ] The table of `add.rs` drives the four cases for each language of the catalog
- [ ] The suite takes the languages from the catalog, and fails for a language without a row
- [ ] `falls_back` takes the language and the file
- [ ] Each case that is not tested above has a test, or the table says why the language cannot have it
- [ ] The test declarations of Apex and pgTAP use the helpers of `declarations.rs`
- [ ] Postgres still loads its grammar of 15 MB once for its cases
- [ ] `docs/code.mara.md` says what a new language adds: its catalog entry and queries, its row in the table of fixture grammars and its row in the table of cases. AGENTS.md links to it
- [ ] Every `@mara` marker stays on a test that proves what it proved before

Plain helpers and tables in the existing suite, no test framework. Verifies REQ-CODE-MARKER-LINKS, REQ-ONLY-CODE-COMMANDS-DOWNLOAD and REQ-TEST-DECLARATIONS.
