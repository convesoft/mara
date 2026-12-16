---
title: Verify native and browser packages for the stable release
status: in-progress
type: feature
parent: mara-qzp1gd
blocked_by:
  - mara-k053zx
  - mara-jgtxk5
  - mara-865a2e
created_at: 2026-11-13T22:10:06Z
---

Follow `docs/distribution.mara.md#packages`, REQ-RUN-WITHOUT-TOOLCHAIN and ADR-SCRIPT-FREE-NPM-PACKAGES.

- [ ] The Node addon in both Linux native packages that mara-svq540 introduced in rc.1
- [ ] Browser package with the engine and Soufflé WASM modules
- [ ] The install verification of mara-svq540 also loads the Node addon and the browser package, without lifecycle scripts

Verify the three items from mara-865a2e in rc.2 (mara-xzfeyj) for stable 0.4.0.

- [ ] Prepare the versioned registry check before publication and test it against staged Linux packages using an isolated registry. The check must cover the following scenario. On Linux x64 and arm64 with glibc, run `npx --yes --ignore-scripts @convesoft/mara@0.4.0` in a clean environment without an external toolchain. Exercise the CLI, MCP and daemon, including rule evaluation with the bundled Soufflé. Checking only `--version` or calling a local install does not cover this path. Leave the published registry result to mara-qzp1gd. This task can finish before publication.

See REQ-NODE-LIBRARY, REQ-BROWSER-LOCAL-WORKSPACE.

- [ ] On the prepared 0.4.0 commit, run the ignored `adds_each_catalog_language_from_its_real_repository` test in the code suite. Confirm the shipped Rust and Python grammars both download and resolve the sample markers to their declarations. Record the commit and result. See REQ-ONLY-CODE-ADD-DOWNLOADS and mara-7ztypp.
