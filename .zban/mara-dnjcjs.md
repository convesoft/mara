---
title: Read project and schema TOML with source positions
status: in-progress
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-bgtvwt
created_at: 2026-12-28T16:33:02Z
---

Port the configuration and schema readers and inspections. Reuse pinned pkg/toml for proven spans. Preserve table forms, ordered diagnostics, explicit defaults and source ranges. Surface spans used by edits without reformatting.

Mara items: ADR-TOML-PROJECT-FILES, REQ-SCHEMA-DEFINES-VOCABULARY, REQ-SCHEMA-INSPECTION, REQ-INVALID-ROWS-REPORTED, ADR-CONSUMERS-IN-CONFIGURATION.

Check in disposable projects. Port all config and schema assertions. Compare valid and invalid TOML in both line endings, Unicode offsets, repeated keys, program consumers and schema get/list. Classify any library wording case separately. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.
