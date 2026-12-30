---
title: Inherit global Delegation rules in AGENTS.md
status: done
type: task
created_at: 2026-12-30T21:32:30Z
closed_at: 2026-12-30T21:32:46Z
---

Replace the duplicated 5-row Delegation table in root `AGENTS.md` with ``Delegation inherits global `AGENTS.md`.``.

Mara items: none (no contract covers the Delegation table in `AGENTS.md`).

- [x] Replace the `## Delegation` section in `AGENTS.md` with the inheritance line
- [x] Run repository validation checks (`mara schema validate`, `mara project validate`, `zban check`, and line-count check)
- [x] Submit for independent review on the pushed head and CI validation on the PR

## Summary of Changes

Replaced the duplicated 5-row table and intro paragraph under `## Delegation` in `AGENTS.md` with ``Delegation inherits global `AGENTS.md`.``, bringing the file from 109 lines to 101 lines (within the 120-line limit).

Proof commands and verdict:
- `dev checks`: passed in 1m51s (`format`, `lint-js`, `souffle: native`, `souffle: wasm`, `assumptions`, `crates: lint/types/addon/wasm/browser`, `crates: test` with 1,110 passed and 26 skipped plus doctests ok, `packages/mara-npm: types`, `packages/mara-npm: test` with 266 passed across 18 files).
- `mara --no-daemon schema validate`: passed (`valid: 0 errors, 0 warnings`).
- `mara --no-daemon project validate`: passed (`valid: 0 errors, 0 warnings`).
- `zban check`: passed (`No problems found.`).
- `wc -l AGENTS.md`: `101 AGENTS.md`.
- `pnpm exec oxfmt --check AGENTS.md`: exited with no target files because `AGENTS.md` is excluded by ignore rules.
- PR CI runs project validation and `zban check` for `AGENTS.md` and `.zban/` changes (`.github/scripts/integration-scope.sh:52`).

Ruled out:
- Leaving a copy of the table in `AGENTS.md`: duplicates the global `AGENTS.md` defaults and drifts from them.
- Modifying `docs/`: no Mara contract or doc references the Delegation table.
