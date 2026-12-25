---
title: Reuse the request and daemon helpers in the performance suite
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-25T19:28:31Z
---

## Goal

The performance suite of `mara` sends MCP requests and starts daemons with the helpers that the other suites already share. It measures exactly what it measures today.

## Context

Unit `X08` of the cleanup, on top of `mara-k7ww8k`. The shared code follows ADR-TEST-SUPPORT-MODULES. The tests keep their links to REQ-ONLY-CODE-COMMANDS-DOWNLOAD, ADR-TEST-IDLE-PERIOD, REQ-WORK-FOLLOWS-CHANGE and REQ-NEAR-LINEAR-SCALING.

## Tasks

- [ ] `code_add.rs` splits the arguments of a case by the operations of the usage, not by a second table.
- [ ] `code_add.rs` builds its MCP requests with `mcp_request` of `support/requests.rs`.
- [ ] `idle_period.rs` and `code_get.rs` use `Runtime` of `performance/daemon.rs`.
- [ ] `warm.rs` checks a settled input in one place.
- [ ] `warm_scaling.rs` kills its daemon once.
- [ ] The work counts of every performance test are the same before and after.
