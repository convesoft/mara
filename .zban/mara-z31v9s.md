---
title: Distinguish empty queries from failed evaluations in CLI and rules guidance
status: in-progress
type: task
discovered_from: mara-46j65e
created_at: 2026-12-15T14:24:29Z
---

The phrase "gives no rows" in docs/rules/index.mara.md, docs/hosts.mara.md and crates/mara/src/cli/query.rs suggests that successful empty relations fail. At 1326cb1 a file-grounding view on nx.json had zero data rows and exited 0. Only an evaluation failure gives program-failed.

- [ ] Distinguish an empty successful result from an evaluation failure in the docs and the CLI diagnostic.
- [ ] Exercise query execute and query view returning rows: [] and exit 0, and compare with a program fault. Preserve the existing API.

See REQ-PROGRAM-FAULTS-REPORTED and REQ-CLI-MCP-PARITY.
