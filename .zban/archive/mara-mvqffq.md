---
title: Hold the rules that several engine modules share once
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T21:15:30Z
closed_at: 2026-12-25T21:41:06Z
---

Goal: the rules and helpers that two or more modules of the engine each compute for themselves exist once, and the engine accepts, refuses, reads and writes exactly what it does today.

This is the third and last part of the engine's merge pass in the slop audit. The parts before it are pull requests 385, 386 and 387. The unit has 22 findings, which touch `authoring`, `validation`, `facts`, `schema`, `document`, `snapshot`, `read`, `write`, `fix`, `code` and `program`.

- [x] Merge the duplicates in product code: lists of names in messages, the body text and row value rules, the item summary, the type of an item, the path of an item, the offset after splices, the relative path walk, the form of an ID, the components of a graph and the path scope.
- [x] Merge the test helpers that build a schema and a snapshot.
- [x] Show with both builds that replies and written files are equal, for writes that succeed and writes that are refused.
- [x] Show that a named test fails when each shared function is broken.

Contracts: REQ-CREATE-ITEM, REQ-UPDATE-ITEM, REQ-EDIT-RELATIONS, REQ-CODE-MARKER-LINKS, REQ-SCHEMA-DEFINES-VOCABULARY, REQ-SEARCH-ITEMS-AND-NARRATIVE. None of them changes.

## Summary of Changes

Applied 21 of the 22 findings. `engine-src-01/f1`, the quoted paths of a written result, was already merged by pull request 379.

Where each shared rule is now, and the copies that are gone:

- `validation::names` and `validation::labels`: from `validation/checks.rs`, `code.rs` and six lists in `authoring`.
- `validation::resolve_below_root`: the walk of a relative path that refuses a `..` above the root. `validation::resolve` keeps the percent decoding, the empty path and its absolute-path check. `facts::beside` keeps its own absolute-path check.
- `validation::components`: the copy `tarjan` in `program/resolve.rs` is gone.
- `validation::within`: the copy in `read/search.rs` is gone.
- `schema::is_id_stem`: `validation::is_id` also requires a `-`, and `is_id_prefix` removes the last one first. `A-` stays a valid prefix and `REQ-` stays an invalid ID.
- `Item::kind`, `Snapshot::item_path` and `ItemSummary::parsed`: from `authoring`, `code`, `facts`, `snapshot`, `fix`, `read` and `validation`.
- `write::body_text`, `write::read_value` and `write::key`: from `authoring` and `write::item`.
- `authoring::moved`: from `authoring/relations.rs` and two places in `authoring/update.rs`.
- `snapshot::tests::schema` and `snapshot::tests::snapshot`: from the tests of `facts`, `read` and `validation`.

`relink.rs` still normalizes the type of an item itself in `rename`. It is outside the files of this unit.

Proof:

- Both engines linked into one program: 97,998,570 results compared on generated inputs, none different. A deliberately broken engine gives differences.
- Both `mara` builds in 12 disposable projects: 13,596 commands compared by exit status, stdout, stderr and every byte of every file afterwards, none different. 1,926 of them wrote files. The script refuses identical binaries.
- 41 breaks of the shared code and its callers each fail a named test. Many passed at first, so four tests are new and one is extended. Three of the new tests and the extended one pass on the old engine too. The fourth, the path table, needs the shared function, and the comparison covers both old copies of that walk.
- 15 breaks of test schemas and snapshots fail the same tests with the old and the merged test helpers.
- `pnpm run checks:fast`, both `wasm32` checks and `mara:test:performance` pass. 1,076 nextest cases run, 1,072 before. The comparison views return only their complete rows.

Ruled out: a separate test-support module, because `snapshot/tests.rs` already shares `input`.
