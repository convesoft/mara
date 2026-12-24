---
title: Exercise the live grammar catalog in the release dry run
status: todo
type: task
tags:
  - verification
created_at: 2026-12-24T21:13:06Z
---

A catalog URL or pin can break even while local fixtures pass. The ignored test adds_each_catalog_language_from_its_real_repository in crates/mara/tests/code/add.rs checks real downloads and marker ownership. Earlier releases ran it by hand. See mara-a4m588.

Mara items are ADR-DISPATCHED-RELEASE, REQ-CODE-MARKER-LINKS and REQ-ONLY-CODE-COMMANDS-DOWNLOAD.

- [ ] Run the existing check on the release candidate during the dry run in .github/workflows/release.yml. Keep these network fetches out of ordinary local and pull request tests.
- [ ] Verify the check actually runs, downloads each catalog entry with its pins, and resolves its sample marker. Make a missing check or failed fetch visible and prevent a successful dry run.
- [ ] Extend the release workflow tests to catch omission or bypass. Preserve the existing publication and approval rules. Do not publish, tag or dispatch a live release.
