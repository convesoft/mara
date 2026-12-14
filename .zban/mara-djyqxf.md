---
title: Run the rename's conflict, interruption and retry cases through the daemon
status: todo
type: task
priority: deferred
tags:
  - deferred
  - backlog
related:
  - mara-j6vpbt
  - mara-71nbb6
discovered_from: mara-9fphtg
created_at: 2026-11-21T20:15:29Z
---

Run marker rename conflicts, interruptions and retries through a daemon started by the test. The review of mara-9fphtg at `282f9ae` found direct writes followed by daemon reads. `crates/mara/tests/code/edits.rs` starts the paused writes outside `Project::json`. Use the daemon write cases in `crates/mara/tests/daemon/writes.rs` as a reference.

- [ ] The conflict, interruption and retry cases of the rename run with the write served by the test's daemon (`served` rises), with the same files and results as direct mode
- [ ] The two grammar fallback tests of `crates/mara/tests/code/grammar.rs` (near 260) also run the other code readers after the grammar was removed or damaged, where applicable under `docs/code.mara.md#operations-that-read-code`

See REQ-MINIMAL-REWRITE, REQ-RENAME-ID, REQ-CODE-MARKER-LINKS, REQ-ONLY-CODE-ADD-DOWNLOADS.
