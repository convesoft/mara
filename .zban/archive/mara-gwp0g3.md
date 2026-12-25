---
title: Share the target directory check of the packaging scripts
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T18:19:26Z
closed_at: 2026-12-25T18:22:09Z
---

An audit of the repository at `11355cbd` found that `packages/mara-browser/copy-module.mjs` and `packages/mara-npm/scripts/pack.mjs` each hold a copy of the check that Cargo writes to `target/` of the workspace (mara-6z7bjs). It also found that `packages/mara-npm/scripts/verify-hosts.mjs` tracks sockets by hand where Node closes them itself.

Outcome: both scripts use one check in `packages/mara-npm/scripts/target-directory.mjs`, and they pack and verify the same files as before.

- [x] Share the check, and add its file to the Nx inputs of `mara-browser:build`
- [x] Close the package server with `closeAllConnections`
- [x] Compare both scripts before and after the change, over several target directories

How the copies differ:

- **Remedy and exit.** Each script keeps its own prefix, remedy and exit handling. The messages stay byte-identical.
- **Path that does not exist.** The packer normalized such a path and the browser copy compared it as written. With `CARGO_TARGET_DIR=missing/../target`, where `missing` does not exist, the packer went on and `mara-browser:build` refused. The packer's side wins, so `mara-browser:build` now goes on too. The path names `target/`, which is where the copy reads the module, so it takes the same file as without the variable. Only a contributor who sets such a path can reach this. The published packages do not contain either script.

## Summary of Changes

`targetDirectoryProblem` in `packages/mara-npm/scripts/target-directory.mjs` compares the directories and words the refusal. Both scripts call it. The package server closes its connections through Node. The change removes 1 line net. No Mara item changes.

Proof, on Linux x64 against the base `892fbe5f`:

- `pnpm run checks:fast` passed before and after, with the same 1,066 nextest and 236 Vitest cases.
- `verification-changes` and `test-changes` returned only their `complete` row, with 1,263 tests on both sides. No `@mara` marker was lost.
- Both scripts ran before and after with 10 target directories: unset, equal to `target/`, through a symbolic link, elsewhere, and through `..`. Exit status, output, copied files and the dispatcher's tarball are byte-identical, except for `mara-browser:build` with `missing/../target`, as described above.
- The dispatcher's tarball does not contain the new script.
- `mara-npm:verify-install` passed 19 of 22 cases, among them the browser workspace in Chromium, which uses the changed server. The 3 failures are the checks that the binaries need no glibc above 2.35. They fail because this machine builds against a newer glibc, and the release workflow builds on an older one.
- The old and the new shutdown both closed 4 open connections at once: one idle, one with an unfinished response, one silent and one with an unfinished request.

Ruled out:

- Putting the check in `packages.mjs`, which loads `bin/mara.cjs`.
- Changing `pack.test.ts`. Its disposable repository copies the whole `scripts` folder, so it already gets the new file.
