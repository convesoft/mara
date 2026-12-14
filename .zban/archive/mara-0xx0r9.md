---
title: The sandbox bounds what it reads from an ELF header; search and word indexing allocate less
status: done
type: task
parent: mara-qzp1gd
created_at: 2026-11-20T20:22:51Z
closed_at: 2026-12-14T11:25:33Z
---

Goal: finding the Soufflé binary's interpreter cannot ask for gigabytes of memory, and two small engine defects are gone.

Context: Found by the maintainer's code audit of 2026-11-20 (at `a5f8ec0`, then `a5f8ec0..c6a9706`), filed at the maintainer's request. Locations were checked at `c6a9706`. Items: `docs/rules/evaluation.mara.md#linux-sandbox`.

- [x] `crates/mara/src/rules/sandbox.rs:302`, `interpreter`: `vec![0u8; size * count]` takes both factors from 16-bit fields of the ELF header with no upper bound (up to about 4.29 GiB for a damaged file), while the `PT_INTERP` length is already limited to 4096. Bound the product, with a checked multiplication, before allocating; a unit test gives it a header with the largest values
- [x] `crates/mara-engine/src/read/search.rs:325-372`: `found: HashMap<Node, Vec<WordMatch>>` allocates a `Vec` for every candidate node, although what is computed from it (`exact`, `exact_high`, `high`, `exact_at`, `near_at`) is a fold that fits a small `Copy` struct. Keep the fold, not the list
- [x] The same function, an empty query (`mara search "" --type ...`): every item and narrative unit of the corpus is put into that map before `matcher.matches` is applied. Stream the nodes that match
- [x] `crates/mara-engine/src/read/search.rs:319`: a query of several words intersects its posting lists in alphabetical order (`texts.sort_unstable()`). Start with the rarest word, the shortest list
- [x] `crates/mara-engine/src/document/region.rs`, `align`: it runs for every text event and every one-line code span and allocates two vectors also in the common case where the slice equals the rendered text and is no code. Give that case a path without allocation (one run on the stack, a vector only for several)
- [x] `crates/mara-engine/src/document/region.rs:1095-1104`, `add_words`: `word.to_lowercase()` allocates for every occurrence of every word, and a new word is looked up twice (`get_mut`, then `entry`). Lowercase without allocating when the word already is lowercase, and look up once

Done when the allocation is bounded with its test, the engine items are done with search results, their order and every other result unchanged, and the local checks pass. The engine items are efficiency work under the release scaling tests: work counts that count parses and reads stay as they are.

See REQ-NEAR-LINEAR-SCALING, REQ-SEARCH-RANKING, REQ-WORK-FOLLOWS-CHANGE.

## Decisions made

- Cap the ELF program-header table at 64 KiB before allocation. The shipped ARM64 table uses 560 bytes. A separate diagnostic distinguishes an oversized table from a short read.
- Use exact posting counts to choose the intersection order. A word with no exact postings can still match by spelling. Keep lexical order for cursor keys and separate first offsets for exact and approximate matches.
- Borrow unchanged lowercase words from the source document. Own words that Markdown splits or decodes and use whole-word Unicode lowercasing when case changes.

## Summary of Changes

Bound interpreter lookup and test both 16-bit fields at their maximum. Search folds matches per node, filters empty queries directly and starts with the shortest list. The index stores one alignment run inline and looks up each word once.

Compared the worktree CLI with 96c7c3d on the same corpus. All 27 JSON pages with 358 hits matched byte for byte, including excerpts and cursors. Regressions cover mixed exact and typo ranks, empty searches with filters, Unicode casing and source offsets.

Passed pnpm run checks:fast and berth --exclusive pnpm run checks with NX_DAEMON=false and NX_USE_LOCAL=true. All 32 release performance tests ran successfully with unchanged counter expectations. Mara project fix found nothing to change, schema and project validation reported zero errors and warnings, and zban check passed.

Enforcement links confirmed behavioral proof for ADR-SOUFFLE-SANDBOX, REQ-PROGRAMS-ONLY-COMPUTE, REQ-SEARCH-ITEMS-AND-NARRATIVE, REQ-SEARCH-RANKING, REQ-TYPO-TOLERANT-SEARCH, REQ-WORK-FOLLOWS-CHANGE and REQ-NEAR-LINEAR-SCALING.
