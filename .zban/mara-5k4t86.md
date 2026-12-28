---
title: Read all supported test runner formats in Blood
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-bgtvwt
  - mara-31djh2
created_at: 2026-12-28T16:33:02Z
---

Port all report readers and source matching using the current report columns and rows. Keep distinct attempts and every supplied source location. Preserve incomplete report, skipped, filtered and refused outcomes.

Mara items: REQ-READ-TEST-REPORT, ADR-BLOOD-JSON-REPORT, ADR-REPORTER-PROFILES, ADR-TEST-EVIDENCE, REQ-LEAN-TEST-RESULTS.

Check in disposable projects. Compare each real runner fixture and every rejection. Exercise Blood 0.0.24 and 0.0.25, escaped titles, ambiguous and missing tests, cached verdicts, unindexed sources and the gate with the rules from a507931e. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Keep the Rust check_inputs assertion. Supply the actual rows from every RUNNERS entry to the Blood test_case input checker. Verify that every runner has a matching REAL_REPORTS round trip through hold in template/results.rs and that the assertions about partial and stale results hold.
