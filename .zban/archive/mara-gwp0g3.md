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
- **Path that does not exist.** The packer normalized such a path and the browser copy compared it as written. The browser copy's side wins, because normalizing drops a `..` before it follows a symbolic link. With `CARGO_TARGET_DIR=redirect/../target`, where `redirect` links into another folder, Cargo writes to that folder. The packer went on with the module in `target/`, which can be older. `mara-npm:pack-dispatcher` now refuses this path, and also `missing/../target` where `missing` does not exist. Without a `target/` folder, the packer also answers `./target` or `target/` with this refusal, where it used to report the missing build and name the Nx target to run. It exits with 1 and packs nothing in both cases. The browser copy behaves as before. Only a contributor who sets such a path can reach this. The published packages do not contain either script.

## Summary of Changes

`targetDirectoryProblem` in `packages/mara-npm/scripts/target-directory.mjs` compares the directories and words the refusal. Both scripts call it. The package server closes its connections through Node. The number of lines stays the same outside the new tests. No Mara item changes.

Proof, on Linux x64 against the base `892fbe5f`:

- `pnpm run checks:fast` passed before and after, with the same 1,066 nextest and 236 Vitest cases. The two tests below then raise Vitest to 238.
- `verification-changes` and `test-changes` returned only their `complete` row, with 1,263 tests on both sides before the two new tests. No `@mara` marker was lost.
- Both scripts ran before and after with 11 target directories: unset, equal to `target/`, through a symbolic link, elsewhere, and through `..`. Exit status, output, copied files and the dispatcher's tarball are byte-identical, except that the packer refuses the two paths described above. These runs had a `target/` folder. The second review found the changed message without one. The review of the first head found the case with the symbolic link.
- Two new tests in `pack.test.ts` cover the packer's new refusals: a target directory behind a symbolic link to another folder, and one below a folder that does not exist. With the `pack.mjs` of `main` both fail, because it exits with 0 and writes the tarball.
- The dispatcher's tarball does not contain the new script.
- `mara-npm:verify-install` passed 19 of 22 cases, among them the browser workspace in Chromium, which uses the changed server. The 3 failures are the checks that the binaries need no glibc above 2.35. They fail because this machine builds against a newer glibc, and the release workflow builds on an older one.
- The old and the new shutdown both closed 4 open connections at once: one idle, one with an unfinished response, one silent and one with an unfinished request.

Ruled out:

- Putting the check in `packages.mjs`, which loads `bin/mara.cjs`.
- Copying the new script by name in `pack.test.ts`. Its disposable repository copies the whole `scripts` folder, so it already gets the new file.
- Keeping the packer's normalized fallback. The first head did, and `mara-browser:build` then accepted a redirected directory that it had refused.
