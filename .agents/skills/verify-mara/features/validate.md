# Validate and repair

`mara project validate` reports each problem with its place, and `mara project fix` repairs those with one right answer. REQ-REPORT-EVERY-PROBLEM, REQ-VALIDITY-COVERS-WHOLE-PROJECT, REQ-ONE-FIX-OPERATION.

## Sub-features

- `validate-valid`, `validate-invalid`, `validate-path`
- `fix-anchor` gives a handwritten item its MID.

## How to get to it (user POV)

- `mara project validate`, `mara project validate --path <path>`, `mara item validate <id>`, `mara schema validate`
- `mara project fix`
- The MCP tools of the same names

## Driving it with session

Preconditions: only `r project init`.

- **Write by hand.** `mkdir -p "$D/project/docs"`, then `printf '## Raw\n\n| Type | Goal |\n| --- | --- |\n| ID | GOAL-RAW |\n| Status | Draft |\n\nx\n' > "$D/project/docs/c.mara.md"`.
- **See the problem.** `r project validate` prints `docs/c.mara.md:1: error[incomplete-item]` and exits with 1.
- **Repair.** `r project fix` prints `fixed[incomplete-item]` and exits with 0. `$SESSION files "$D"` shows an `<a id=…>` before the heading and no other change.
- **Confirm.** `r project validate` prints `valid: 0 errors, 0 warnings` and exits with 0. A second `r project fix` prints `nothing to fix`.

## Gotchas

- An error in `.mara/config.toml` or the schema hides all others: Mara then reads no document.
- `--path` limits what is printed, not what is checked.
