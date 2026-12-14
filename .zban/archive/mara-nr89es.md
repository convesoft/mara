---
title: Make lean the default and migrate Mara to four document types
status: done
type: epic
created_at: 2026-12-13T16:52:47Z
closed_at: 2026-12-13T20:13:29Z
---

Make `mara project init` default to lean, keep explicit engineering and empty projects working, and use the same four types in this repository. Require approval for every proposed change to the original backlog.

## Landing order

```text
origin/main + plan
  A  Isolate docs-checks        ─┐
  B  Pin engineering fixtures   ─┴─ C  Default to lean
                                    │
                                    D  Migrate the repository
                                    │
                                    Read-only triage → approval → E  Apply approved rows
```

- Freeze the 129 original open IDs with `git ls-tree -r --name-only fdcc2f1 -- .zban | grep -E '^\.zban/mara-[a-z0-9]+\.md$'`. Exclude this plan. Reconcile later changes before acting.
- Wait for explicit `go` before activation. Commit the plan before creating isolated worktrees. Start A and B on the same committed base. Start each successor only on a base containing its verified predecessors. Sync with `origin/main` before submission. No push, PR or merge without authorization.
- Give each of A through D one Codex `gpt-6.3-astra` High worktree and one fresh, independent Claude `claude-fable-5-2` High review of its exact diff, contracts and evidence. Resolve findings and recheck changed heads. The parent owns E with the same independent review. Review C's onboarding and D's workflow and waivers with the operator before merge.
- Follow AGENTS.md. Claim only the worker's new issue in its first commit. Use unscoped Conventional Commits and a `Refs: mara-xxxxxx` footer with the actual issue ID. Keep tracker-only work separate.
- Run Mara from the worktree with `cargo run --quiet --bin mara -- --no-daemon`. Use `prime` first when needed. Use the current schema until D. Keep old requirements and their checks accurate at each landing.
- In every fresh checkout run `pnpm install --frozen-lockfile` and export `NX_DAEMON=false NX_USE_LOCAL=true`. Establish a clean trunk baseline first. Run `pnpm run checks:fast` during each unit and `pnpm run checks` on its integrated head. Require exit 0 for both. Use Berth hooks or `berth --exclusive pnpm run checks` without hooks. Never overlap measurements.
- On this machine Flex 2.7.9 conflicts with the pinned Soufflé scanner. Use `CXXFLAGS=-DYY_C_BUFFER_STATE_TAG=yy_buffer_state pnpm nx run cargo-workspace:souffle` in a fresh checkout. Verify the WebAssembly build separately.
- For each Perf box record the baseline SHA, head SHA and verdict for `pnpm nx run mara:test:performance --skip-nx-cache` as run by full checks. Use the existing release CPU probe at 1×, 4× and 16×. Fail above 2.3× per doubling or on any counter violation. Do not waive a failed baseline.
- Require all three proof boxes in each child. Record the test names, commands, relevant output and review disposition in zban.

## Approval boundary

After D, run the swarm in read-only mode on the pinned migration head and original issue set. Split by release dependencies, follow-up audits, deferred product work and remaining issues. Assign each ID once, including tagged issues for inspection only. Codex `gpt-6.3-astra` Medium workers return evidence by slice. The parent reconciles cross-slice merges and checks every ID against live code, history and the surviving Mara IDs. Report blockers and retry missing coverage before claiming completion.

Present 129 rows with ID, action, code path and commit evidence, replacement IDs or merge destination, and blocker impact. Distinguish obsolete work from work still needed by explicit engineering users. Keep E in draft until the operator approves the table. Leave disputed and changed rows untouched.

## Summary of Changes

All five children closed locally. The built-in lean template is the default for CLI and MCP. Engineering and empty remain explicit choices. Parser and template checks own their fixtures. The repository retains 120 items and checks all 61 accepted obligations requiring proof with no waiver. See mara-wxzmrg for the migration and mara-pnpabb for all 129 backlog dispositions and readiness changes.

## Decisions made

- Keep the pinned Rust coverage and index the JavaScript install verifier for package checks.
- Keep the draft timing budget unmeasured pending the reference machine. The extra local package verification still reports the three baseline glibc symbol failures. Keep the 2.35 ceiling.
- Keep operator review of onboarding and project usage before submission. No push, pull request, merge, tag or publication occurred.
