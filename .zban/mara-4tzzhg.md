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

Use ADR-PORT-IGNORE and retain the original library diagnostics in the comparison. Test a single bad group, two groups in both orders, mixed valid and invalid groups and the file with groups .e0 through .e7. Also test /first* and /second*, each followed by 251 nested braces around a and ending in .e1 and .e0 respectively. Reverse the order too. With several failing groups, check that Blood quotes the complete failing pattern from the first such group in file order. Verify each quotation against the parser message for that actual group. Never ignore an arbitrary part of the diagnostic. Check the code, path, line, status, refusals and every file byte.
