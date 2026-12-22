---
title: "0.4.0: packages and release"
status: done
type: epic
blocked_by:
  - mara-xzfeyj
  - mara-haczya
created_at: 2026-11-13T22:10:06Z
closed_at: 2026-12-22T20:01:32Z
---

Publish v0.4.0 and verify installation without a toolchain under REQ-RUN-WITHOUT-TOOLCHAIN. Publication still needs maintainer approval in mara-chjvk9.

- [x] After publication, verify the registry result. On Linux x64 and arm64 with glibc, run `npx --yes --ignore-scripts @convesoft/mara@0.4.0` in a clean environment without an external toolchain. Exercise the CLI, MCP and daemon, including rule evaluation with the bundled Soufflé. Checking only `--version` or calling a local install does not cover this path. Track package coverage in mara-a4m588.

See ADR-SCRIPT-FREE-NPM-PACKAGES.

## Summary of Changes

`@convesoft/mara@0.4.0` is on npm with the dist-tag `latest`. Checked on 2026-12-22 with one script that runs `npx --yes --ignore-scripts @convesoft/mara@0.4.0` against registry.npmjs.org, with an empty HOME and npm cache and only `node`, `npm`, `npx` and `sh` on `PATH`:

| Machine | System | Result |
| --- | --- | --- |
| omahawk | Linux x64, glibc 2.44, Node 26.15.1 | all passed |
| omair | Linux arm64, glibc 2.43, 16 KiB pages, Node 26.15.1 | all passed |

The script checks `--version`, `project init` and `item create`, a rule error found with the bundled Soufflé, an MCP session whose `project_validate` equals the CLI result, and a daemon that runs from the npx cache, serves the same validation and stops. The registry checks of the release run had passed on Ubuntu 22.04 x64 and arm64.
