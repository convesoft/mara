---
title: Read the include patterns of project convert normalized, as 0.3.0 did
status: todo
type: bug
tags:
  - slop-audit
discovered_from: mara-3k07ma
created_at: 2026-12-26T09:23:38Z
---

`mara project convert` compiles each include pattern as written (`patterns` in `crates/mara/src/convert/discover.rs`). Mara 0.3.0 first removed its `.` parts and repeated separators (`normalize_project_relative_pattern` in `v0.3.0:src/lib.rs`).

A valid 0.3.0 project with `include = ["./docs/**/*.mara.md"]` shows it. The 0.3.0 binary reads its document. The conversion exits 0, converts no document and reports nothing. `project validate` then fails with `invalid-value` at `.mara/config.toml`, because the pattern is copied there as written.

A character class that holds `/./`, as in `v[1/./2]a.mara.md`, also matches other files than in 0.3.0, in every directory.

"Conversion mapping" says "Documents are found as 0.3.0 found them", and REQ-CONVERT-DIRECTIVE-CORPUS says that the converter "reports whatever it leaves out".

- [ ] Normalize the patterns before they are compiled.
- [ ] Decide what the converted configuration holds, since 0.4.0 refuses a pattern with a `.` part.
- [ ] Add a conversion test with `./docs/**/*.mara.md`.
