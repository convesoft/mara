---
name: verify-mara
description: "Drive a real `mara` executable (the Rust build or a port) in a disposable project and record a transcript. Use it to prove that a change to a command, an edit, a rule, the MCP server or the daemon works as a user sees it."
---

# Drive `mara` as a user does

A test suite proves a requirement and [`dev verify cli`](../../../docs/distribution.mara.md#check-a-port) compares whole outputs with a release. This skill is for the change that you just made: run the command, look at the files, keep the transcript. The browser package and the Node library are outside it. Their tests are `dev test --project crates -- --test hosts`, and those of the npm package are `dev test --project packages/mara-npm`.

[scripts/session](scripts/session) does the setup. Each session has its own project, home, runtime directory and daemon, so sessions can run side by side. It never reaches your own projects or daemon.

## Launch

```sh
dev build                                         # writes target/debug/mara
SESSION=.agents/skills/verify-mara/scripts/session
D=$($SESSION new)                                 # prints the session's directory
$SESSION run "$D" project init                    # or --template engineering
```

To drive another executable, set `MARA_BIN=/absolute/path/to/mara` for `new`. The session keeps it. The project is ready when `project init` exits with 0. The first `run` in a project works in process, and a later one starts the daemon.

## Doctor

`$SESSION doctor "$D"` prints the executable with its version and SHA-256, the project, the transcript and the daemon. Run it first when an answer looks wrong. The version alone does not tell two builds apart, so compare the hash with `sha256sum target/debug/mara` after a rebuild. A rebuilt `mara` starts a daemon of its own.

## Drive

`$SESSION run "$D" ARG...` runs `mara ARG...` in the project, prints the output and exits with Mara's status. Write files by hand under `$D/project`, as a user's editor does. `$SESSION mcp "$D" FILE` sends the JSON-RPC lines of a file to `mara mcp`.

Choose the journeys from [the feature map](features/README.md). Drive every entry point that it lists for the feature you changed.

## Evidence

The transcript is `target/verify/sessions/<session>/transcript.txt`: each command, its output, its messages after `stderr:` and its exit status. It is outside Git.

- Record an edit together with the files that it wrote: `$SESSION files "$D"`. The line `updated REQ-LOGIN` alone proves nothing.
- After an edit, read the item with a second command, such as `get`, and run `project validate`.
- For a refusal, record the exit status and that the files did not change.
- Never set a `MARA_TEST_*` variable here. Those hooks belong to the suites.

## Cleanup

`$SESSION end "$D"` stops the session's daemon and removes its directory. The transcript stays. Do this after a failed run too. Never stop a daemon by its process name: the user's own daemon has the same one.

## Helpers

`scripts/session` is the only helper. Without arguments it prints its commands.

Keep the map true with `/maintain-verification-skill` when a command changes.
