---
title: Preserve Markdown links containing 0.3.0 mentions during project convert
status: in-progress
type: bug
priority: high
parent: mara-qzp1gd
discovered_from: mara-gsdycs
created_at: 2026-12-16T05:45:06Z
---

Preserve the author's Markdown link when `project convert` encounters a 0.3.0 mention in its label. Only this case from mara-gsdycs blocks 0.4.0. Its other seven cases stay deferred.

Adding `[details of [[REQ-CODE-TRACEABILITY]]](https://example.com/guide "Guide")` to the v0.3.0 corpus in `docs/format.mara.md` reproduces the loss. After conversion only the inner item link renders. The guide URL and title appear as text. Validation passes and the JSON result is byte-identical to the unmodified corpus run. The old parser explicitly allows a mention at the start of a label (`d7f0e73:crates/mara-engine/src/corpus/markdown.rs:290`).

## Decisions made

The orchestrator and Neon High approved this release blocker. Keep the outer destination, title and literal token. Markdown cannot nest a second link there. Report the omitted mention link and advise moving the mention outside the label. An expressible typed assertion in an item body still contributes its directed relation once on the source item. Narrative contributes no row.

## Acceptance for 0.4.0

- [ ] Document this exception in [Conversion mapping](../docs/migration.mara.md#conversion-mapping) and implement it under REQ-CONVERT-DIRECTIVE-CORPUS and REQ-MINIMAL-REWRITE. Preserve surrounding bytes and the existing public formats.
- [ ] Run the real CLI on disposable 0.3.0 projects, reload and validate. Parse or render the converted Markdown and assert the outer destination, title and literal label for inline and reference links in narrative and item bodies. Cover ID and MID mentions, including a token first in the label.
- [ ] Check typed tokens in both contexts after reload. Verify the source row and direction for a body assertion and no row for narrative. Keep code spans, fenced code, images and ordinary mentions outside link labels as controls for existing behavior.
- [ ] Check the original path, line and actionable message in both the v1 `.mara/conversion-report.json` and the CLI result. Compare an interrupted conversion followed by a retry with an uninterrupted run. Require identical converted files and report entries without duplicates (ADR-CONVERSION-RERUN, ADR-CONVERSION-REPORT-FILE).
- [ ] Keep all 136 ID/MID pairs in the unmodified v0.3.0 corpus and the exact fixed-project work counts in `crates/mara/tests/performance/convert.rs` (ADR-NO-CONVERTER-SCALING).
