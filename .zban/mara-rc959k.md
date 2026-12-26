---
title: Use the shared test helpers where suites still repeat them
status: todo
type: task
priority: low
tags:
  - slop-audit
created_at: 2026-12-26T11:29:32Z
---

Three pieces of the Rust tests are still written out where a shared helper does the same. A fix to one copy can miss the others. No defect is known to come from it.

At `ac3da879`:

- **Runtime directory of a daemon test.** `crates/mara/tests/performance/warm.rs:49-60` and `code_add.rs` build a private runtime directory. `Runtime::new` in `performance/daemon.rs` does it for four other files.
- **File size limit of a child process.** `no_file_size` in `crates/mara/tests/daemon/main.rs:931` does what `limit_file_size(command, 0, true)` in `crates/mara/tests/support/file_limit.rs` does. The shared helper also tries to set the child's soft core limit to one byte when the hard limit permits it. The daemon test ignores `SIGXFSZ`, so its child gets a write error and is not killed by that signal.
- **Refusal to run as a user who may read every file.** `needs_file_permissions` in `crates/mara/tests/code/main.rs:557` holds it for one suite. `init.rs:551`, `fix.rs:1335`, `convert/stops.rs:215`, `relink/interrupted.rs:98`, `template/code.rs:124` and `template/changes.rs:762` repeat it.

See ADR-TEST-SUPPORT-MODULES in [decisions](../docs/decisions.mara.md): a file in `support/` is included by path, and CI selects suites from those includes.

Checked: read at `ac3da879`.

- [ ] Each of the three exists once
- [ ] The core limit of the daemon's child stays as it is, or this issue says why the change does not matter
- [ ] A test that needs another mode, prefix or message keeps it, and the reason is stated here
- [ ] The names of the tests that run are the same before and after
