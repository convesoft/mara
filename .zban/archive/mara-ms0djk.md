---
title: Generate the shipped texts from Mara's existing sources
status: done
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-xxp8ea
created_at: 2026-12-28T16:33:02Z
closed_at: 2026-12-28T19:45:52Z
---

Generate resources for Blood directly from the same templates, guide, catalog and queries that Rust consumes. Include updated lean results rules from a507931e. Avoid maintaining a second catalog, license or set of pinned grammar metadata.

Mara items: ADR-GUIDE-IN-BINARY, ADR-CATALOG-LISTS-REPLACED-PINS, REQ-AGENT-GUIDE, ADR-PORT-BASELINE.

Check in disposable projects. Compare every byte, including final newlines and escaping. Exercise a clean regeneration, identify stale output after changing a single input and run the existing replaced-pin history check. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

**Proof** In a disposable copy at 0f90c49c with this change, `dev checks` passed 1,110 nextest and 220 Vitest cases, including the replaced-pin history check. Both comparison views were complete, with 1,282 tests retained and only ADR-PORT-WORKSPACE changed. Project, schema, tracker and enforcement checks passed. `dev blood check` passed and `scripts/blood --json test` ran 12 cases cold and cached all 12 on the next run. The three mapping rows name real test results for two Rust contracts.

**Controls** `dev verify blood` passed all 85 checks. It compared all 13 files of the three templates, catalog, 18 queries, reporter profiles and the guide with the pinned sources or Rust output. A stale copy, malformed UTF-8, an incomplete template list, an unknown Rust declaration and changed inputs gave the expected results. A separate list in every checker would miss new inputs. Share one copy routine and leave generated files out of the copy. Never copy a linked input or overwrite a destination.

**Remaining proof** The in-memory catalog parser and refusals belong to mara-jpg7cn. The five repository or fixture tests still need executable companions in mara-3w54es before executable acceptance. The original cases and all 415 identities stay in place.

**Review repair** Both reviewers of 39b9cd5a found that a stray or hidden file beside the queries entered the generated source but not the disposable copy, and that a removed query still built. The generator now takes its queries from the catalog, leaves out hidden and unnamed files, and stops when a named query is missing or an input is a link.

**Proof of the repair** In a disposable copy of 39b9cd5a with this change, `dev checks` passed 1,110 nextest and 220 Vitest cases, and `dev verify blood` passed 99 of 99 checks. All 12 Blood tests ran cold and all 12 came from the cache on the next run. Removing a named query failed both the build and the verification. Both comparison views were complete with 1,282 tests retained.
