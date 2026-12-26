---
title: Index Blood declarations, tests and comment markers
status: done
type: feature
tags:
  - languages
  - blood
  - indexing
related:
  - mara-yp4pek
created_at: 2026-12-26T21:59:35Z
closed_at: 2026-12-26T23:35:19Z
---

The maintainer is writing a new tool in [Blood](https://github.com/anomalyco/blood). Its `.blood` files are indexed at the [basic level](../docs/code.mara.md#index-code-comments) with `comment_prefixes = ["//", "///"]`. Mara finds and validates their markers, but knows no declaration or test there.

**Outcome.** `mara code add blood` pins a grammar, a tags query and a test query. A marker in a `.blood` file belongs to its declaration, and `test-execution` lists the Blood tests in source.

**The grammar.** [tree-sitter-blood](https://github.com/anomalyco/tree-sitter-blood) (MIT) is the generated mirror of `editors/tree-sitter` in the Blood repository. On 2026-12-26 its head was `5386830`, and it had no release, tag or `.wasm`. Mara would build the module, as it does for [Lean 4](../docs/code.mara.md#build-the-lean-grammar-from-tree-sitter-lean-lazy) with `scripts/build-lean-grammar.sh`. `src/scanner.c` is an external scanner. `src/parser.c` has ABI version 15.

**The queries.** The grammar has no `tags.scm`, so Mara needs its own (ADR-OWN-TAGS-QUERIES). `queries/outline.scm` is a start for `queries/blood/tags.scm`. It captures functions, structs, enums, traits, types, constants, services, layers, bundles, impls, namespaces and tests. A `test_item` node, whose `name` is a string, is the start for `queries/blood/tests.scm`.

What reading the grammar and Mara's code showed:

- `///` comments are `doc_comment` nodes. Mara takes only `comment`, `line_comment` and `block_comment` nodes for comments (`COMMENTS` in `crates/mara/src/grammar.rs`). Without a change, a `/// @mara` marker that the basic level finds is lost at grammar level, and a `///` line between a `//` marker and its declaration can keep the marker from that declaration.
- `test_item` also covers `prop "…"`, a property test.
- A `namespace` is a statement that encloses nothing, so a query cannot capture it as the suite around a test. Blood reports a test as `<namespace>.<title>`.
- `fn_item` and `namespace_item` can have dotted names, as `fn Type.method`. The outline query captures single identifiers, so check that such a declaration gets one full name.

**Risks.**

- Blood is pre-alpha and its syntax changes between releases. The mirror also lags: `grammar.js` and `src/scanner.c` at `5386830` equal those of Blood v0.0.19, while v0.0.24 has another version of both. The Blood repository does not commit `parser.c`. Record which Blood release the pinned grammar matches.
- Not verified: nobody has built the WebAssembly module or run these queries yet.

Follow [Add a built-in language](../docs/code.mara.md#add-a-built-in-language), [Grammar assets](../docs/code.mara.md#grammar-assets) and [Test declarations](../docs/results.mara.md#test-declarations). The catalog names the queries, and the module that Mara builds, at a commit of `main`. Merge them before the catalog entry.

- [x] Choose the grammar source and the Blood release that it matches, and record both in a decision, as ADR-LEAN-LAZY-GRAMMAR does. Build the module with a script that gives the same bytes each time.
- [x] Parse the `.blood` files of that Blood release and record how many have no syntax error.
- [x] Merge the module, its license, `tags.scm` and `tests.scm`. Then add the catalog entry with both pins.
- [x] Decide what a `///` marker does at grammar level, and document it. A `//` marker above a documented declaration belongs to that declaration.
- [x] Show each marker's owner through `get` and `relation list` in a disposable project. Check attributes, dotted names, marker-like text in plain and raw strings, `test` and `prop`.
- [x] Check the fallback with a missing grammar, and document the supported forms in [code links](../docs/code.mara.md) and the test rule in [test declarations](../docs/results.mara.md#test-declarations).

Implements REQ-ONLY-CODE-COMMANDS-DOWNLOAD, REQ-CODE-MARKER-LINKS and REQ-TEST-DECLARATIONS.

## Results of the first pull request

- ADR-BLOOD-GRAMMAR takes the grammar from `editors/tree-sitter` of Blood at v0.0.24. It fails on 12 of the 6,248 `.blood` files of that tag. The mirror at `5386830` fails on 22 of them, and on 7 of the 5,764 files of its own release v0.0.19.
- `scripts/build-grammar.sh blood` gives the same bytes from separate fetches. The script replaces `build-lean-grammar.sh`, and gives the committed Lean module again. A module holds the name of its output file, so a build under another name differs.
- Over the 6,248 files, the tags query finds every item node of the parse but one, and the test query finds all 40,379 tests.
- A `///` line can hold a marker and does not separate a `//` marker from its declaration. `doc_comment` was not added to `COMMENTS`, because it would also give links to the documentation blocks of Lean 4. A `doc_comment` counts only where it starts with `//`.
- The review found that a comment between a name and the next token lost the declaration. The tags query now allows it. Over the 6,248 files it finds the same 188,229 declarations as before, and one more in a file with syntax errors. Ruled out: a repeated comment node in place of each anchor, which took 12.8 s instead of 1.2 s on the five largest files.
- `SCANNER_VERSION` stays 4, because 0.4.0 holds 3 (ADR-SCANNER-VERSION).


## Summary of Changes

- `mara code add blood` pins the grammar of Blood 0.0.24, Mara's tags query and its test query at `8ac9f3d0`, the merge of #435, and indexes `**/*.blood`.
- A `//` or `///` marker belongs to its declaration, also through documentation, attributes and comments inside the declaration's header. `test_declaration` holds each `test` and `prop` by its title.
- Proof: `pnpm run checks:fast`. In a fresh lean project, `mara code add blood` fetched the module and both queries from GitHub, and `get` and `relation list` gave the owners of the markers.
- Four reviews of #435 found comments that made the tags query lose or shorten a name. The query has no adjacency anchors now. Ruled out: a comment list at each anchor, which made the query ten times slower on the largest files.

Mara items: REQ-ONLY-CODE-COMMANDS-DOWNLOAD, REQ-CODE-MARKER-LINKS, REQ-TEST-DECLARATIONS, ADR-BLOOD-GRAMMAR, ADR-OWN-TAGS-QUERIES.
