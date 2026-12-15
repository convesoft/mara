---
title: Limit stable 0.4.0 notes to the rewrite and explain upgrades
status: in-progress
type: task
parent: mara-qzp1gd
blocked_by:
  - mara-wca0jn
discovered_from: mara-t71trn
created_at: 2026-12-15T12:54:42Z
---

Nx starts stable notes at `v0.3.0`. That range includes changes through `d7f0e73` that 0.4.0 does not ship. Use Git ancestry, since the historical entry counts differ. Keep author lookups off per mara-wca0jn.

- [ ] Record the stable boundary in ADR-DISPATCHED-RELEASE and resolve the notes question in `docs/distribution.mara.md`. Exclude `d7f0e73` and its ancestors. Retain eligible rewrite changes across both release candidates. Preserve other versions' ranges.
- [ ] Link the migration steps. Tell 0.3.0 users to back up first, stop old clients, convert and validate before cleanup. State the Node 26.1.0 and Linux x64 and arm64 glibc 2.35 minimums. Tell macOS arm64 users to pin `@convesoft/mara@0.3.0` exactly and keep their projects unconverted until native support returns.
- [ ] In a disposable repository with stubbed remotes, compare the proposed notes, first publication and recovery with the correct tag but no release. Assert identical notes, including upgrade guidance and credits. Include changes on both sides of the boundary. Verify that a retry preserves an existing release and its notes. Leave historical tags and releases untouched.
