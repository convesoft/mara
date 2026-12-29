---
title: Index code links and test declarations from grammar events
status: done
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-dnjcjs
  - mara-bgtvwt
created_at: 2026-12-28T16:34:12Z
closed_at: 2026-12-28T22:18:50Z
---

Build the pure marker and declaration indexes from supplied comment, syntax, attribute, test and namespace captures. Preserve spelling, basic scanning, line ownership and diagnostic order. Avoid loading grammars for unrelated operations.

Mara items: REQ-CODE-MARKER-LINKS, REQ-TEST-DECLARATIONS, ADR-OWN-TEST-QUERIES, ADR-OWN-TAGS-QUERIES, ADR-COMMENT-MARKERS-NOT-SCIP.

Check in disposable projects. Compare declaration and marker inventories for all languages, comment prefixes, attribute and line boundaries, malformed markers and unparsed source. Exercise ambiguity and lazy grammar cases. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

## Digests (from mara-4q8znw)

The streams use `KeyHasher` of `blood/engine/digest.blood`: `new(kind, version)`, then `bytes` (an eight-byte length, the lowest byte first, and the bytes), `digest` (32 raw bytes), `optional` (a byte 1 and the digest, or a byte 0), `u32` (four raw bytes) and `u64` (a part of eight bytes after its length).

- `language_key` and `marker_key` exist. Pass `Language.grammar_key()` only when the grammar scans the file, and `.None` at the basic level. A file whose parse failed keeps the key of the grammar level. When a grammar is dropped, all files of its language get the key of the basic level. In both cases the file fell back.
- Code layer key: `new("mara code layer", 2)`, then for each code file in the byte order of the paths `bytes` path, `digest` marker key and `u32` 1 when it fell back, otherwise 0. No number of files.
- Code links key: `new("mara code links", 2)`, `digest` snapshot key, `digest` layer key.
- `dev verify digest` compares both rules with Rust. When the Blood code exists, make the probe call it. `SCANNER_VERSION` is in `digest.blood`.

## Summary of Changes

`engine.code` (`blood/engine/{code,outline,captures,code_links}.blood`) reads markers, owners, declarations, tests and modules from a file's bytes and from the nodes and captures that a host copies out of a grammar. It links the markers of a project, reports their problems and renames an ID in them. The headers of `code.blood` and `captures.blood` say what the host must give and in what order. The host adapter is mara-fqebca.

Proof, all in a disposable copy:

- `dev verify code`: 138 of 138 checks on 68,686 records (a default run has about 47,000), in about 45 s, native and as a WebAssembly module without imports. Seeds 2 and 3 with 60,000 records and seed 4 with the default count also pass. No answer differs from Rust. All 13 pinned grammars read the files of this repository in their language, the examples of the code tests and edited ones. Each of 18 planted faults changes an answer, and each of 2 planted slowdowns fails the growth test.
- `dev blood test`: 165 pass, among them the 14 tests of `code/tests.rs`, except the assertions on keys. `dev blood check` passes, and lint gives no advice on the new files.
- `dev verify blood`: 99 of 99. `dev verify engine`: 70 of 70.
- `dev checks`: passes, with 1,110 nextest cases.

The keys came later, with the digests of mara-4q8znw: see "Keys" below.

Not proven: combinations of captures that no pinned grammar and query gives, because Rust reads captures only from a real tree. Nested suites with tests at each level still take work in proportion to the length of their joined names.

Ruled out:

- Looking through all ranges for each comment, as Rust does in places: overlapping ranges make it quadratic. Ancestors are found by jumps, and blank text and marker lines are read once.
- Handing the engine a grammar or a callback: a browser host can supply only values.

Rust, by reading and not by a run: `rename` in `code.rs` would panic when overlapping comments list one marker twice. No pinned grammar gives such comments. Blood renames the marker once.

## Keys

`CodeFile.key` holds the marker key, `CodeLayer.key` gives the code layer key and `CodeLinks.key` the code links key. `CodeLinks.new` takes the key of the snapshot whose items the targets are. `code_tests.blood` has every key assertion of `keys_markers_by_prefixes_and_contents`.

- `dev verify code`: 140 of 140 checks on 46,802 records. The generated projects, whose files come in any order and can fall back, give the layer keys of Rust, native and as WebAssembly. A layer key without the paths is found.
- `dev verify digest`: 104 of 104 checks on 19,804 records. The probe now calls the engine for both keys in place of the rules it held, with real snapshot keys. Three more planted faults are found: a layer key without what fell back, and a links key without the snapshot or without the layer.
- The layer key has a growth case, which stays within 2.3 times the steps for each doubling.

Ruled out: comparing the links key in `dev verify code`. Its Rust program builds a snapshot from a document that the Blood probe does not get.
