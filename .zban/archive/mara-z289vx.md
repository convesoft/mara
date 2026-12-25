---
title: Build each reply of the mara command in one place
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T18:47:24Z
closed_at: 2026-12-25T19:14:31Z
---

## Goal

The `mara` command builds each reply in one place. Every command prints the same bytes and exits with the same status as before.

## Context

Unit `X11` of the slop audit merges nine duplicates in eight files of `crates/mara/src` and in `crates/mara-engine/src/fix.rs`. Each pair computes the same rule twice or repeats a block with small edits.

- The JSON of an operation's answer: `cli/client.rs` and `cli/daemon/server/http.rs`.
- The refusal of an origin that the daemon does not allow: twice in `http.rs`.
- The result of `get` for an item and for a code file: `cli/read.rs`.
- The repairs that `project fix` shows: serialized twice, in `cli/fix.rs` and the engine's `fix.rs`.
- The rows of `results read`: joined twice in `cli/results.rs`.
- The owner and mode check of the daemon's directory and socket: `daemon.rs`.
- The code include patterns and comment prefixes of a walk: compiled and copied twice in `inputs.rs`.
- The trailing slashes of a grammar repository: trimmed twice, in `cli/code.rs` and the engine's `config.rs`.

Mara items: REQ-BROWSER-ACCESS-AUTHORIZED, REQ-ONE-FIX-OPERATION, REQ-READ-TEST-REPORT, ADR-ON-DEMAND-DAEMON. None changes.

## Tasks

- [x] Merge the nine duplicates
- [x] Show that output, JSON, errors and exit statuses stay the same
- [x] Pass the checks of `pnpm run checks`

## Summary of Changes

All nine findings are merged. No pair differed in what it prints, so no behavior had to win.

- `client::reply_json` builds the JSON of an operation's answer for the native socket and the browser listener. Each sender adds its own version and process.
- `respond` in `http.rs` refuses an origin once, before it looks at the method. The token check stays after `OPTIONS`, because a preflight carries no token.
- `respond_portion` in `cli/read.rs` renders `get` for items and code files and no longer copies the JSON.
- The engine's `fix::to_json` also returns how many repairs it shows. `fix::shown` is gone.
- `results read` puts the list it already joined into its JSON.
- `private` in `daemon.rs` checks owner and mode for the directory and the socket.
- `Inputs::code_file` matches the path against the patterns of the walk. `Code` no longer copies the comment prefixes.
- `Source::repository` relies on the trimmed URL that `config::repository` returns.

Proof:

- A script ran the same commands with the debug builds of the base and of this change in a disposable project and compared status, stdout and stderr. All 341 outputs are equal, except that 8 name the build in a runtime path. They cover `get` with pages, errors and problems, `project fix` with 0 to 400 repairs, `results read` with 0 to 500 cases, `code add` with trailing slashes, the modes of the runtime directory and socket, and 135 raw HTTP answers. It masks MIDs, the content length and the work counts of answers that ran an operation, since those depend on what the daemon did before. A directory of another user is covered, a socket of another user is not.
- `pnpm run checks:fast` passes: 1,066 nextest cases, as many as at the base. Both `wasm32` checks and `mara:test:performance` pass. They ran as separate commands because the machine was busy.
- `verification-changes` and `test-changes` return only their `complete` rows. No marker moved.

At the base, before any edit, `warm::a_write_reads_no_other_input_again_after_its_renames` (mara-gddmkt) and `warm::no_derivation_runs_between_a_writes_first_rename_and_its_hand_over` failed once on the busy machine, both on a count of file reads. Both pass in the full run of this change.

Ruled out: setting the version and process inside `reply_json`, because the two protocols have different versions.
