---
title: Choose the licence generator for native and browser packages
status: in-progress
type: task
tags:
  - maintainer
  - question
related:
  - mara-t71trn
discovered_from: mara-svq540
created_at: 2026-11-22T21:47:54Z
---

Choose how to generate Rust licence notices for native Mara, the Node addon and browser WebAssembly (`docs/distribution.mara.md#packages`). The current `packages/mara-npm/scripts/third-party-licenses.mjs` uses locked metadata for each target. Check vendored napi-rs coverage as well. The original decision in mara-svq540 avoided installing a new tool without maintainer approval.

Options:

1. Keep the in-repo generator (recommended by the worker and the orchestrator; provisional until answered). No new tool; the table needs an entry when a dependency without a licence file appears, and packaging fails until it has one.
2. cargo-about, installed in the release workflow and on developer machines at a pinned version. The established tool with licence policy checks; one more tool to install and pin, and a configuration file.

This choice does not block publication. Keep any implementation work deferred until the maintainer decides.

- [ ] The maintainer has answered

## mara-2hz18f

If the generator stays, track locale-independent ordering and reject unused covering entries across applicable targets. Keep implementation deferred pending the maintainer’s choice.

- [ ] If the generator stays, record the deferred implementation work for code-point ordering and failure on unused covering entries. Do not start it as part of this decision.

See ADR-ONE-MAIN-PACKAGE.
