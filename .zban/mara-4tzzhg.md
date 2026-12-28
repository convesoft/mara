---
title: Collect a fresh project input generation on Linux
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-bgtvwt
  - mara-njpyah
created_at: 2026-12-28T16:33:02Z
---

Port project discovery, raw path support, directory and bounded file reads, ignore and symlink handling, precise per-file identity and native stamp settlement. Reuse compatible std.sys facilities. Preserve unreadable input diagnostics.

Mara items: ADR-PORT-IGNORE, REQ-ONE-PROJECT-PER-OPERATION, REQ-NEVER-STALE, REQ-READS-NEVER-WRITE, ADR-GITIGNORE-FILTERS-INPUTS, REQ-WORK-FOLLOWS-CHANGE.

Check in disposable projects. Compare nested projects, bad encodings, symlinks, permissions, oversized files, disappearing inputs, ignore changes and the native two-second window. Check no mutation from reads and stable work counts. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Use ADR-PORT-IGNORE and retain the original library diagnostics in the comparison. Test a single bad group, two groups in both orders, mixed valid and invalid groups and the file with groups .e0 through .e7. Check the code, path, line, status, refusals and every file byte. Only the extension quoted inside the library message may differ when more than one such group fails.
