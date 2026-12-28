---
title: Decide how the port should recover inverse relations after an interrupted conversion
status: done
type: task
priority: high
tags:
  - blood
  - maintainer
parent: mara-2h3wx1
discovered_from: mara-h4d8y8
created_at: 2026-12-28T16:54:24Z
closed_at: 2026-12-28T17:01:48Z
---

The pinned Rust build loses a relation on a successful rerun. Following that result would violate ADR-CONVERSION-RERUN, REQ-CONVERT-DIRECTIVE-CORPUS and REQ-INTERRUPTED-EDIT-LOSES-NOTHING. A different persisted recovery record or changed refusal would need a maintainer decision under ADR-CONVERSION-REPORT-FILE and ADR-PORT-PARITY.

Reproduced on c63a054709494004ba9bb2103f51ac964e3f06cd with the two documents of mara-h4d8y8. Run the test build with MARA_TEST_PAUSE, continue until the file says b.mara.md and stop that child before its second document rename. An uninterrupted conversion writes the Depends on row from REQ-B to REQ-A. The rerun exited 0 without that row. Both a required_by metadata assertion and a body reference lost the relation. The test stopped a real writer in disposable projects.

**Recommendation** Resolve mara-h4d8y8 in Rust first, then carry that correction and the same stop cases into Blood. Keep enough information to replay every pending relation before replacing the document that holds its only assertion. Preserve the final files of an uninterrupted conversion. If recovery needs a new persisted record, decide its format, durability, cleanup and old-project behavior before implementing it. Do not copy silent data loss or treat it as a wording difference.

- [x] Decide how to treat the Rust defect in Blood and whether to change the persisted format.
Carry the 24 reruns and exact file comparisons into the conversion implementation under the epic.
Keep the unchanged Rust run as a separate observation of the failure.

The full matrix stopped the actual writer at each of six pauses in both document orders for both assertion forms. The 24 reruns exited 0. Only the two stops after the assertion document had been replaced and before the relation target was renamed lost the row. The other 22 reproduced every expected file byte.

**Maintainer decision** Leave the Rust bug untouched and implement Blood without the loss. This supersedes the earlier recommendation to fix Rust first. No new persisted format or weaker durability was approved. Preserve the final files of an uninterrupted run and all existing checks. If no compatible implementation can do this, raise a specific new maintainer question with the failed experiments.

This completes the decision. It does not claim that the port passes. The two observed losses require a Blood regression and the remaining 22 cases are controls. The original Rust issue remains separate.
