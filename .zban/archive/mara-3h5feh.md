---
title: Recreate AGENTS.md from the increment template
status: done
type: task
created_at: 2026-12-24T23:39:49Z
closed_at: 2026-12-24T23:46:43Z
---

Goal: AGENTS.md has the sections the current increment skills read, so that they find the commands, the verification paths, the review rule and the default models where they look.

Context: increment's starter `templates/AGENTS.md` now has a Verification section, a Review line with sensitive paths, and a Delegation table of default models per kind of child. AGENTS.md predates them and keeps its rules under other headings. The maintainer chose the models, the sensitive paths and the hand-in in the session. No rule of the repository changes otherwise.

- [x] AGENTS.md has the template's sections in its order: Project, Commands, Verification, Work & intent tracking, Git & hand-in, Delegation, Repo invariants & sharp edges. The managed Nx block stays
- [x] The Commands table has the template's columns, with each report in the row of the command that writes it
- [x] Verification names the checks this repository uses for a change
- [x] Git & hand-in states the review rule, what it exempts and the sensitive paths
- [x] Delegation names the five default models
- [x] The link from `docs/distribution.mara.md` to the review rule points at the renamed section
- [x] `pnpm run checks:fast` exits 0

## Summary of Changes

- AGENTS.md has the template's seven sections in its order, in 96 lines before the managed Nx block, which is byte-identical. Every rule of the old file is kept: Workflow and Mara documents are under Work & intent tracking, Commits and Pull requests under Git & hand-in, Engineering and Writing under Repo invariants & sharp edges.
- The Commands table has the template's columns. Each report is in the row of the command that writes it. The build command is `pnpm nx run mara:build`.
- New from the template: a Verification section (`affected-tests` for changed paths, `pnpm run checks` for performance-sensitive code, `test:evidence`), a Review line with its exemption and sensitive paths, a Delegation table, and lines on grounding before an edit, writing an item before its production code, closing an issue and temporary files.
- `docs/distribution.mara.md` links to the review rule at `AGENTS.md#git--hand-in`. mara-wf8ty3 names Repo invariants & sharp edges where it named Engineering.

## Decisions made

All by the maintainer in the session.

- Default models: worker Claude `claude-opus-5-6` at `medium`, reviewer Codex `gpt-6.3-astra` at `high`, explorer Claude `claude-sonnet-5-6` at `low`, second opinion or judge Antigravity `gemini-4-neon` at `high`, fallback Claude `claude-fable-5-2` at `medium`.
- Sensitive paths: `.github/workflows/`, `.github/scripts/`, `packages/mara-npm/{bin,lib,scripts}/`, `crates/mara/src/write.rs`, `crates/mara/src/rules/sandbox*` and `crates/mara/src/grammar*`. Ruled out: `.mara/` and `crates/mara/templates/`, which 32 of the last 150 commits touch and which `check:assumptions` and maintainer approval already guard.
- AGENTS.md stays silent on `Co-Authored-By` trailers, where the template bans them.
- Hand-in through this issue, a pull request and squash auto-merge.

## Checks

- `pnpm run checks:fast`: exit 0 in 146 s, with `mara project validate` valid at 0 errors and `zban check` clean.
- `pnpm nx run mara:build`: exit 0, wrote `target/debug/mara`.
- `mara query view affected-tests`, `file-grounding` and `grounding` return rows for `crates/mara/src/write.rs` and REQ-MINIMAL-REWRITE, in the forms the file names.
- Each of the 20 link targets in the file exists, with its anchor.

## Review

The first review of pull request 286, by Codex `gpt-6.3-astra` at `high`, found two defects in AGENTS.md. Both are fixed.

- The line on writing an item before its production code told the author to keep a changed item Draft, which lowers the acceptance of an Accepted item and breaks `links-to-accepted`. It now covers new items, keeps Draft only for a requirement and a decision with `Enforcement`, and says a changed Accepted item stays Accepted.
- "Such a pull request" tied the `zban check` substitution to pull requests exempt from review. Every pull request that changes only `.zban/` runs `zban check` in place of the local checks, as before.
