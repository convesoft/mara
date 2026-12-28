---
title: Supply the same facts, external records and output relations
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-ztr2b2
  - mara-k9aje2
  - mara-w3a0nv
created_at: 2026-12-28T16:34:12Z
---

Port typed row generation, bridge definitions, fact indexes, identity, record and output encoding, and input validation. Preserve zero-, one- and many-column distinctions, order, duplicate handling and bounds.

Mara items: ADR-GENERIC-FACT-BRIDGE, REQ-EXTERNAL-RECORDS-AS-SUPPLIED, REQ-PROJECT-AUTHORED-LOGIC, ADR-GENERATED-JSON-IO, ADR-HUB-ROW-KEYS.

Check in disposable projects. Compare every facts and input fixture, declared names and aliases, flat one-column rows, invalid values and high fan-out. Check work counters and memory scaling. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.
