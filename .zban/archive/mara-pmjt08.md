---
title: Decide whether rule programs can carry code markers
status: done
type: task
discovered_from: mara-cp1skx
created_at: 2026-11-21T21:19:51Z
closed_at: 2026-12-23T10:35:08Z
---

Goal: the maintainer decides whether a requirement that a project implements in its Datalog programs can be linked to them, and how.

In an explicit `engineering` project, a requirement implemented solely in a Datalog program can lack an implementation link for `verified` and `release-ready`. `docs/code.mara.md#operations-that-read-code` excludes program files from scanning. Mara’s own lean project checks direct proof separately. The original observation came from mara-cp1skx at `b561961`.

Options, with the orchestrator's recommendation first:
- Accept it for 0.4.0: such requirements stay unlinked, and the docs of the template say so (recommended: no change to `docs/code.mara.md#operations-that-read-code` before the first release).
- Let a program file be declared as a code language too (a `[code.languages.datalog]` whose patterns match `.dl` files), which changes `docs/code.mara.md#operations-that-read-code` and what a program's hash covers.
- In engineering, link such requirements through an Accepted design item and a marker elsewhere; it does not help when nothing but the program implements them.

- [x] The maintainer chooses; the choice is written into `docs/code.mara.md#operations-that-read-code` or the template's docs, and a follow-up issue is filed if it needs code

See REQ-CODE-MARKER-LINKS, REQ-TEMPLATE-GATES-PROVE-READINESS.

## Decisions made

The maintainer kept [declared programs outside code indexing](../../docs/code.mara.md#operations-that-read-code). ADR-COMMENT-MARKERS-NOT-SCIP records the risk of copying project-specific links into new projects.

## Summary of Changes

Cancelled mara-6wv5w4 and removed Soufflé from mara-yp4pek. No code change is needed for REQ-CODE-MARKER-LINKS or REQ-TEMPLATE-GATES-PROVE-READINESS.

In a disposable lean project, `project validate` ignored an unresolved marker in a declared rule program and reported the identical marker in an ordinary code file. Schema and project validation passed in the worktree.
