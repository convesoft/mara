---
title: Generate the shipped texts from Mara's existing sources
status: in-progress
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-xxp8ea
created_at: 2026-12-28T16:33:02Z
---

Generate resources for Blood directly from the same templates, guide, catalog and queries that Rust consumes. Include updated lean results rules from a507931e. Avoid maintaining a second catalog, license or set of pinned grammar metadata.

Mara items: ADR-GUIDE-IN-BINARY, ADR-CATALOG-LISTS-REPLACED-PINS, REQ-AGENT-GUIDE, ADR-PORT-BASELINE.

Check in disposable projects. Compare every byte, including final newlines and escaping. Exercise a clean regeneration, identify stale output after changing a single input and run the existing replaced-pin history check. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.
