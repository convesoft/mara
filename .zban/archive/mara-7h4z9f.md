---
title: "Engineering template: the four views left out of the first release"
status: cancelled
type: feature
priority: deferred
tags:
  - deferred
  - backlog
discovered_from: mara-b60px3
created_at: 2026-11-16T10:42:32Z
closed_at: 2026-12-25T12:36:18Z
---

Goal: decide for each of the four views that the first `engineering` template leaves out whether it ships in a later release, and build those that do.

The explicit `--template engineering` option ships three of the seven designed views: delivery readiness, requirement verification and risk treatment (see `docs/template/readiness.mara.md#views`). The other four were mara-b60px3, which the orchestrator decided provisionally on 2026-11-16: all four are deferred to after 0.4.0 (see that issue). Their design is in `sources/2026-10-08-space-export/Engineering process/Approach/Draft views and traceability matrices.md` under `~/Work/local/workspace/projects/mara-rewrite-design/engineering-template-inputs/` on the maintainer's machine. Nothing here starts without the maintainer.

- [ ] Outcome coverage and validation
- [ ] Engineering basis and rationale
- [ ] Knowledge validity
- [ ] Change impact; it needs a traversal from the named items that nothing else uses

See REQ-PROJECT-INIT, ADR-CONSUMERS-IN-CONFIGURATION.

## Reasons for Cancelling

The maintainer agreed on 2026-12-25. Lean is now the default template, and nothing has asked for the four views since they were deferred on 2026-11-16. The design folder named above was not found at that path on the maintainer's machine. The explicit `engineering` template keeps its three views. Reopen if a project that uses it needs one of the four.
