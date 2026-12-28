---
title: Keep legacy project conversion in Rust alone
status: done
type: task
tags:
  - blood
parent: mara-2h3wx1
discovered_from: mara-ayc6xg
created_at: 2026-12-28T19:00:23Z
closed_at: 2026-12-28T19:22:12Z
---

The maintainer removed project convert from the Blood rewrite. Keep the existing Rust converter, its report, legacy safeguards, test suite and CLI reference cases intact. No port of conversion code or conversion-only libraries. No fallback from Blood into a Rust process. Keep every other operation on the Blood proof list.

Mara items: ADR-PORT-BASELINE, ADR-PORT-PARITY, ADR-PORT-PROOF, ADR-PORT-CHECKS, ADR-PORT-REFERENCE-DEFECTS, ADR-CONVERSION-RERUN, REQ-CONVERT-DIRECTIVE-CORPUS, REQ-CLI-MCP-PARITY.

- [x] Record the decision, end the conversion work and close the superseded report questions.
- [x] Separate Rust conversion evidence from Blood claims. Preserve the full contract inventory and track the checks needed for the split.

**Proof** The maintainer removed conversion from Blood on 2026-12-28. ADR-PORT-CONVERSION and the three corresponding updates keep both Rust and the full reference inventory. PR 465 was closed unmerged. The proposed report change, replay design and converter port were cancelled. Retain the report and interrupted-input cases in Rust. No wrapper, replacement report fields, omitted test files or changes to Rust code.

The inventory still holds 415 distinct Rust identities. Exactly 22 name mara-ayc6xg. The remaining 393 include readback of current documents after conversion and shared writer behavior. The original CLI reference keeps 322 cases. mara-7j7vjx owns the separate evidence classification, including each shared assertion in a mixed case. The executable proof requires that issue.

`dev checks` in a disposable clone passed 1,110 nextest and 220 Vitest cases, plus project, schema and tracker checks. Both revision comparisons were complete. They retained 1,282 tests. The three changed decisions concern comparison, contract accounting and the Rust defect reproductions. All 205 enforcement rows were present. There were 96 behavioral and three structural results. No required check was missing. No policy waiver or unverified Blood pass was recorded.

**Review** The evidence partition initially required running the future Node and browser builds, but it blocks the executable gate that precedes both. Confirmed the dependency chain in zban. Kept implementation and fixture checks in mara-7j7vjx and assigned production acceptance to the respective executable, addon, browser and combined proof issues. No assertion moved out of the acceptance criteria.
