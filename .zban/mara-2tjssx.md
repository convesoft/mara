---
title: Set the workspace version to 0.4.0
status: in-progress
type: task
parent: mara-qzp1gd
related:
  - mara-a4m588
created_at: 2026-12-16T09:33:43Z
---

Prepare the stable version for the package rehearsal in mara-a4m588. Follow ADR-DISPATCHED-RELEASE and the release workflow in docs/distribution.mara.md. The CLI version contract appears in docs/hosts.mara.md under Operations alongside REQ-CLI-MCP-PARITY.

- [ ] Set the workspace version to `0.4.0` and update only the six member versions in Cargo.lock in the same commit.
- [ ] Verify locked Cargo metadata, the CLI version and the package names and versions from the release helper.
- [ ] Run the local checks. Leave the hosted dry run and grammar verification on the merged commit to mara-a4m588.
