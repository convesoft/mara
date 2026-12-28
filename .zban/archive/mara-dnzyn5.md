---
title: Choose a Blood executable entry point that contains request failures
status: done
type: task
tags:
  - blood
parent: mara-2h3wx1
discovered_from: mara-ypzcp8
created_at: 2026-12-28T20:09:33Z
closed_at: 2026-12-28T21:11:21Z
---

The daemon and MCP need an inner Blood call that can stop without taking the server down. A normal executable could not link the exported step. Test the static library approach before combining either server with the real executable.

Mara items: ADR-PORT-CALLS, ADR-PORT-HOOKS, ADR-PORT-TARGETS, ADR-PORT-WORKSPACE, ADR-PORT-MCP, ADR-PORT-BASELINE, REQ-CLI-MCP-PARITY.

- [x] Verify ordinary linking and a generated header on the same Blood source. Exercise a failed request and a following success in a disposable project.
- [x] Record the decision in ADR-PORT-CALLS and ADR-PORT-WORKSPACE.
- [x] Build both programs that way and keep `dev blood build`, `dev blood release` and `scripts/blood test`. Check containment, argument bytes, exit status and the absence of hooks on the built programs.

## Summary of Changes

`scripts/blood program debug|release` builds `mara.debug` or `mara.release` as a static library and links it with Clang below `blood/mara/host.c`. `dev blood build` and `dev blood release` use it. A trap in an exported step ends that step alone. A trap outside one ends the program with status 101 and its reason.

A build that fails or is stopped leaves the last program, without partial files. Builds of one checkout take turns. Options that the link would have to know about are refused.

Proof, on disposable copies:

- `dev verify blood`: 136 of 136 checks pass. The new rows are `calls/*`, `program/*` and `options/*`.
- `dev checks`: passes, with 1,110 nextest and 220 Vitest cases.
- `dev blood test`: 13 of 13, cold and warm. `dev blood check` passes.
- Failing controls: an ordinary executable ends at the trap, a link with packed relocations is found, and `scripts/blood` without its group kill, stop flag or cleanup fails the `program/*` rows.
- Release builds for x64 and arm64 through `BLOOD_CC` against glibc 2.35 pass the ELF check and answer `--version`, arm64 in QEMU user mode.

Ruled out:

- An executable that calls its own export. It does not link, or ends at the first trap.
- Two images, or the C `main` inside the library. Both contain a trap but add a second runtime or an unchecked declaration.
- A random name for the partial directory. After SIGKILL nothing would remove it.
