---
title: Keep legacy project conversion in Rust alone
status: in-progress
type: task
tags:
  - blood
parent: mara-2h3wx1
discovered_from: mara-ayc6xg
created_at: 2026-12-28T19:00:23Z
---

The maintainer removed project convert from the Blood rewrite. Keep the existing Rust converter, its report, legacy safeguards, test suite and CLI reference cases intact. No port of conversion code or conversion-only libraries. No fallback from Blood into a Rust process. Keep every other operation on the Blood proof list.

Mara items: ADR-PORT-BASELINE, ADR-PORT-PARITY, ADR-PORT-PROOF, ADR-PORT-CHECKS, ADR-PORT-REFERENCE-DEFECTS, ADR-CONVERSION-RERUN, REQ-CONVERT-DIRECTIVE-CORPUS, REQ-CLI-MCP-PARITY.

- [ ] Record the decision, end the conversion work and close the superseded report questions.
- [ ] Separate Rust conversion evidence from Blood claims. Preserve the full contract inventory and track the checks needed for the split.
