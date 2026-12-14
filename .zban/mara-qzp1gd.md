---
title: "0.4.0: packages and release"
status: todo
type: epic
blocked_by:
  - mara-xzfeyj
  - mara-haczya
created_at: 2026-11-13T22:10:06Z
---

Publish v0.4.0 and verify installation without a toolchain under REQ-RUN-WITHOUT-TOOLCHAIN. Publication still needs maintainer approval in mara-chjvk9.

- [ ] After publication, verify the registry result. On each supported platform, run `npx --yes --ignore-scripts @convesoft/mara@0.4.0` in a clean environment without an external toolchain. Exercise the CLI, MCP and daemon, including rule evaluation with the bundled Soufflé. Checking only `--version` or calling a local install does not cover this path. Track package coverage in mara-a4m588 and macOS support in mara-ag4ees.

See ADR-SCRIPT-FREE-NPM-PACKAGES.
