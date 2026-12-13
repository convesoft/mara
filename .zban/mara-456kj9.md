---
title: Reuse session inputs across reads, scans and writes without stale or unbounded records
status: todo
type: task
priority: deferred
tags:
  - deferred
  - backlog
  - audit
related:
  - mara-yv42pq
  - mara-2ndg14
  - mara-cytrb4
  - mara-enc837
  - mara-dskbzq
  - mara-dv7ad1
  - mara-k9hywy
  - mara-es7j9r
  - mara-e9va9c
discovered_from: mara-779tms
created_at: 2026-11-21T21:32:26Z
---

Goal: a session keeps one record per path of each kind (directory listing, `.gitignore`, document, program, code file), with one rule for when a record is reused, given back and forgotten, instead of four stores with a rule each.

Context: found by the architecture audit after 0.4.0-alpha.5 (Gemini, at `368fad1`, 2026-11-21); wave: seam. Locations are as of that commit. `State` in `crates/mara/src/inputs.rs` (near 78–96) holds what a session knows of paths in four places: `inventory`; `ancestors`, a second `Inventory` whose document and program maps are always empty; `code`; and `code_contents` with `code_scans`, written only by `get`. The reviews of alpha.5 found most of their defects here (mara-h4z424, mara-9fphtg), and the follow-ups now live here and in the watch policy of mara-es7j9r. None of the effects below gives a stale answer: every answer checks the stat. What the split costs today, by the auditor's reading (the orchestrator confirmed the first by reading):
- `read_code` (near 316–346) checks the file without the session lock and inserts into `code_contents` without checking that the file is still as read or that a newer check landed, unlike `give_back` (near 900): an overtaken `get` can replace a newer one's contents or put back a path that was forgotten, which costs a read later.
- `scan_listed` (near 549–569, 841–883) reads only `state.code`: after a `get` read, hashed and parsed a code file, the next `relation list`, `project validate` or `query execute` reads, hashes and parses it again.
- `scan_code` (near 377–382) finds an earlier scan by path only, where `Code.scanned` (near 1066) finds it by `MarkerKey`: a `get` of a renamed or copied file parses it again.
- A file edited in place after a `get` kept its contents leaves the old contents and scan in `code_contents` and `code_scans` until the file is deleted (memory).
- Every listing of the code files copies all directory and `.gitignore` records into `ancestors`, every other walk goes over `ancestors` to refresh it, and the walk reconciles the two maps (`held`, `Walk::kept`, `keep_ancestors`, `refresh_ancestors`).

The auditor's suggestion: one cache with a map per kind, valid while its record holds for the file's metadata, and a code record `{ contents, scan }` shared by `read_code`, `scan_code` and `scan_listed`, with the lookup by `MarkerKey` shared too; membership (which directories a session watches, which files a request's view holds) kept apart from the cache; one rule for merging an unlocked read back under the session's lock (only while the file is still as read); full walks evict what they did not visit. Items: `docs/engine.mara.md#project-inputs`, `docs/daemon.mara.md#sessions-watching-and-concurrency`, `docs/code.mara.md#operations-that-read-code`, REQ-NEVER-STALE, REQ-WORK-FOLLOWS-CHANGE, the decision of mara-agdnwh on how a session forgets code files (mara-7ztypp). High-risk: it is the session's freshness code.

- [ ] One record per path and kind; `ancestors`, `code_contents` and `code_scans` are gone, with `held`, `keep_ancestors`, `refresh_ancestors` and `Walk::kept`
- [ ] One rule gives an unlocked read back to the session, and one rule forgets; `docs/daemon.mara.md#sessions-watching-and-concurrency` states them
- [ ] The warm rows of the work-counter tests and the code work-counter tests hold as before, and gain the rows for `get` then a listing of the code files (no second read, hash or parse) and for a `get` of a file whose contents the session already scanned under another path
- [ ] Report which reuse cases below the implementation covers and coordinate the remaining watch policy with mara-es7j9r

## mara-dv7ad1

Read and hash a path used as both document and program only once per request.

- [ ] `Walk::check` shares the read when the file has both roles; a work-counter test

## mara-2ndg14

After project validate, the first get of an unchanged, unmarked code file must record zero file reads. Cover this direction as well as get followed by a scan. Keep the memory bound and freshness checks.

- [ ] Retain the contents of every tracked code file in the shared scan record within the session’s memory limit.
- [ ] A warm test: `project validate`, then `get` of an unmarked code file's line counts 0 file reads
- [ ] Update `docs/daemon.mara.md#sessions-watching-and-concurrency` (the bullet on code files)

## mara-k9hywy

Retain the warm counter checks for delayed derivation, moves, schema reloads and unchanged code.

- [ ] Resolve each of the seven cases in mara-k9hywy or explain each exclusion. Check move and schema hashes, late settlement, charged watcher reads, untimed work, report timing, cross-project queries, repeat rules and fallback reuse.

## mara-cytrb4

Show that a session write and a code get do not copy unchanged inventory maps.

- [ ] A write served in a session does not copy the inventory
- [ ] `get` of a code location lists without cloning the inventory's maps

## mara-yv42pq

Bound retained records and check overlapping gets, unsettled ignores and paths matching both code and ignore files.

- [ ] Avoid recompiling identical ignore rules during the 2 s settling period. Current failure for a `.gitignore` edited and read by a `get` while unsettled: the next `get` in the 2 s after the edit compares its reread with the inventory's older record, not with the record the `get` kept, and compiles the same rules again (`held` falls back to the first record when neither holds; prefer the record whose stat is the file's). No counter shows it
- [ ] Bound retention by current paths. Today a session that only runs `get` keeps the listings and compiled ignores of directories it no longer reaches until a listing of the code files or the idle period
- [ ] When two `get` calls overlap a `.gitignore` edit, prevent the older call from removing the record the newer one kept, which costs one more read later
- [ ] Read and hash a `.gitignore` matched by a code include pattern only once during a cold `get` (predates mara-h4z424).

See REQ-NEAR-LINEAR-SCALING, ADR-DEBUG-PAUSE-POINT, ADR-CONTENT-KEYED-VALUES.
