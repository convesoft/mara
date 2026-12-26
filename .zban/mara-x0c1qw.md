---
title: Drop the parameter of shown_diagnostics that its public caller always sets to 0
status: todo
type: task
priority: low
tags:
  - slop-audit
created_at: 2026-12-26T11:29:32Z
---

`mara_engine::read::shown_diagnostics` takes a number `kept`, and its only caller outside the engine passes 0 (`crates/mara/src/cli/read.rs:409`). The parameter asks a reader of the public function to understand a case that never happens there. Nothing is wrong for a user.

`grep -rn shown_diagnostics crates --include='*.rs'` shows the caller. The function is at `crates/mara-engine/src/read/page.rs:16`. The rest of `page.rs` still needs the number, so the public function and the internal one would differ.

Checked: read at `ac3da879`. The file implements REQ-BOUNDED-PAGES in [retrieval](../docs/retrieval.mara.md), which stays as it is.

- [ ] The public function has no `kept`, and the pages of `page.rs` hold the same diagnostics as before
