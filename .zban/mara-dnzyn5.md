---
title: Choose a Blood executable entry point that contains request failures
status: in-progress
type: task
tags:
  - blood
parent: mara-2h3wx1
discovered_from: mara-ypzcp8
created_at: 2026-12-28T20:09:33Z
---

The daemon and MCP need an inner Blood call that can stop without taking the server down. A normal executable could not link the exported step. Test the static library approach before combining either server with the real executable.

Mara items: ADR-PORT-CALLS, ADR-PORT-HOOKS, ADR-PORT-TARGETS, ADR-PORT-WORKSPACE, ADR-PORT-MCP, ADR-PORT-BASELINE, REQ-CLI-MCP-PARITY.

- [x] Verify ordinary linking and a generated header on the same Blood source. Exercise a failed request and a following success in a disposable project.
- [x] Record the decision in ADR-PORT-CALLS and ADR-PORT-WORKSPACE.
- [ ] Build both programs that way and keep `dev blood build`, `dev blood release` and `scripts/blood test`. Check containment, argument bytes, exit status and the absence of hooks on the built programs.
