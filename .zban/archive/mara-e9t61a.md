---
title: Hold each repeated rule and helper of the mara crate once
status: done
type: task
tags:
  - slop-audit
related:
  - mara-dxc5wm
created_at: 2026-12-25T20:37:29Z
closed_at: 2026-12-25T21:00:32Z
---

## Goal

The sources of the `mara` crate hold each repeated rule and helper once. Every command behaves and prints exactly as before.

## Context

Unit `merge:mara-src` of the slop audit lists 32 duplicates in 21 files of `crates/mara/src`. One is left out: `mara-src-17/f2` would change what `--id --debug-stats` prints, which `mara-dxc5wm` tracks.

## Tasks

- [x] Merge the confirmed duplicates
- [x] Show that every output stays the same
- [x] Break each shared function and see a named test fail
- [x] Pass `pnpm run checks:fast`, both `wasm32` checks and the performance test

## Summary of Changes

31 of the 32 findings are merged. No pair of copies differed on any input, so no behavior had to win.

- `Args::required` replaces the two helpers that refuse a missing option. `Failure::rejected` and `read::respond` replace the copies in `cli/relink.rs`.
- `respond_keeping` takes the diagnostics it always shows as a list of their own, so `query gate` and `query report` no longer join two lists. `query` takes its `--id` option from `read`.
- `Source::pin` makes every grammar pin of `code add`. The client parses each frame of the daemon once. The daemon's idle wait has one stop rule.
- The conversion uses `project_path`, `inputs::join` and one check of 0.3.0 names. `report::merge` alone sorts its entries.
- `session::lock` also serves `grammar.rs` and `watch.rs`. `owned`, `Walk::check`, `Reads::insert` and `Tree::create` replace inline copies.
- Tests use `code_project`, `view` and `evaluate_planted`. The sandbox test keeps its planted text and its three assertions.

Proof:

- A script ran the same requests with the debug builds of the base and of this change, and compared exit status, stdout, stderr, the project's files and the grammar cache. It made 704 comparisons and none differs. They cover the CLI in both formats, the MCP tools and the daemon, with several rows, one, none and failures. The script refuses identical binaries.
- The WebAssembly modules before and after gave the same 639 answers to the same calls. The calls include each way a run of Soufflé can end, in each round of an explanation.
- Each shared function was broken in turn, and a named test failed each time.
- `pnpm run checks:fast`, both `wasm32` checks, `mara:test:performance` and the daemon suite pass. The same 1,070 nextest cases run as at the base.

Left out:

- `mara-src-17/f2` changes behavior, which `mara-dxc5wm` tracks.
- `inputs.rs`, `cli/mcp.rs` and `cli/daemon/server.rs` still recover a poisoned lock on their own. No finding of this unit covers them, and `session.rs` depends on `inputs.rs`.

Reported bugs in the code that moved keep their behavior: the client's wait for a partial frame, the second idle period of an expired session, a 0.3.0 metadata value without a leading space, names that are not UTF-8 in the conversion, a later browser round that fails on memory, and overlapping syncs of the watcher.
