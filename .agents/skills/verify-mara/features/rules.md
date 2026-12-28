# Rules, gates and code links

The project's rules decide which findings and results `validate` and `query` show, also about comments in code. REQ-PROJECT-AUTHORED-LOGIC, REQ-PROGRAMS-ONLY-COMPUTE.

## Sub-features

- `rules-invariant`, `rules-view`, `rules-marker`, `rules-gate`

## How to get to it (user POV)

- `mara query list|execute|view|gate|report`, and the invariants in `mara project validate`
- `@mara <relation> <ID>` in a comment of an indexed file
- The MCP tools `query_list`, `query_execute`, `query_view`, `query_gate` and `query_report`

## Driving it with session

Preconditions: the seed.

- **Break an invariant.** `r item update REQ-LOGIN --field status=accepted`, then `r project validate` prints `error[requirement-enforced]` and exits with 1.
- **Index code.** `printf '\n[code]\nformat_version = 1\n\n[code.languages.shell]\ninclude = ["src/*.sh"]\ncomment_prefixes = ["#"]\n' >> "$D/project/.mara/config.toml"`.
- **Add the marker.** `mkdir "$D/project/src"`, then `printf '# @mara verifies REQ-LOGIN\ntrue\n' > "$D/project/src/login.sh"`.
- **Confirm.** `r project validate` exits with 0. `r query view enforcement-map` shows `behavioral`, and `r query view affected-tests --input path=src/login.sh` shows the file.
- **Gate.** In a second session, `r project init --template engineering` and a draft requirement. `r query gate implementation-ready --id REQ-LOGIN` prints `failed` with `not_accepted` and exits with 1.

## Gotchas

- `[code]` needs `format_version = 1`. Without it every command fails with `invalid-project`.
- The only gate of the lean template is `tests-passed`, which needs the [rows of a test run](../../../../docs/results.mara.md). `query list` prints 20 rows, so pass `--limit 100`.
- The rules run in the `souffle` beside the executable. Where it is missing, only the commands that need rules fail.
