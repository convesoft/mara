---
title: Split the session's outcome store and the CLI's argument parsing into modules of their own
status: cancelled
type: task
priority: deferred
tags:
  - deferred
  - backlog
  - audit
blocked_by:
  - mara-fwy8zs
  - mara-sb5d25
discovered_from: mara-0mxw21
created_at: 2026-11-21T16:35:21Z
closed_at: 2026-12-13T20:05:30Z
---

Goal: `session.rs` holds sessions and their derivation; `cli.rs` holds the operations and their dispatch.

Context: Found by the architecture audit after 0.4.0-alpha.4 (Gemini, at `2fa2c1b`, 2026-11-21); locations are as of that commit. Wave: split. More than two thirds of `crates/mara/src/session.rs` (about 870 lines) is the bounded store of evaluation and report outcomes (`Evaluated`, `Kept`, `Outcome`, `Build`, the size estimates and their tests), independent of `Sessions`, `Session` and `Deriving`: move it to `session/evaluated.rs`. `crates/mara/src/cli.rs` (about 850 lines) mixes the operation table and `run` with argument parsing: move `parse`, `requested_json`, `describe_arguments`, `usage` and their tests to `cli/arguments.rs`.

- [ ] Both moves made; no behaviour changes

Note from the orchestrator, 2026-11-21 (architecture audit after alpha.5): move `Evaluated` and its tests (about 510 lines) to `session/evaluated.rs`; `Deriving` stays with `Session::derive_in_background`.

Note from the audit after rc.1 (2026-11-23): mara-e8921x grew `crates/mara/src/cli.rs` to 890 lines; its `--version` parsing and tests move with `parse` and `usage`. `cli::run` reads the caller and scans for the JSON format before it handles the standalone `--version` and the bare usage, which use neither: return early for both.

## Reasons for Cancelling

Moving the session store and argument parser is organizational. Revisit early returns for bare usage and version output if caller setup causes an observable failure or measured cost.
