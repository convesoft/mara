# Feature map of `mara`

Read this first, then the file of the feature that you changed.

## Preconditions of every recipe

- `SESSION=.agents/skills/verify-mara/scripts/session`, `D=$($SESSION new)`, and `r() { $SESSION run "$D" "$@"; }`.
- The seed, which every recipe but `validate` starts from:

```sh
r project init
r item create goal docs/a.mara.md --title Fast --field status=accepted --body "Users never wait."
r item create requirement docs/a.mara.md --title Login --field status=draft --body "Users sign in."
r relation add REQ-LOGIN contributes_to GOAL-FAST
```

## Conventions

- Name items by ID. MIDs are new in every session.
- Exit status 0 is success, 1 is a refusal or a finding, and 2 is a wrong command line.
- Add `--format json` for the form that programs read, and `--no-daemon` for direct mode.
- The docs hold the requirements. A file here holds only how to drive them.
- Report an entry point that you did not drive. One entry point does not prove another.

## Features

- [Validate and repair](validate.md)
- [Edit items and relations](edit.md)
- [Search and read](read.md)
- [Rules, gates and code links](rules.md)
- [MCP server and daemon](hosts.md)
