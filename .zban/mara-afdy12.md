---
title: Accept the tarballs of a release when grep closes its pipe early
status: todo
type: bug
discovered_from: mara-fz321j
created_at: 2026-12-23T11:29:56Z
---

`record keeps the native tarball and the SHA-256 of every tarball verified` in `packages/mara-npm/tests/tarballs.test.ts` failed once in a full `pnpm run checks` and passed alone. The script refused the three tarballs it expects.

`.github/scripts/release-tarballs.sh` pipes `printf` into `grep -Fxq` under `pipefail`. When `grep -q` finds the first line and closes the pipe before `printf` has written the rest, `printf` ends with SIGPIPE and the match counts as none. Inferred from the script, not reproduced.

- [ ] Compare the names without a pipe that can close early.
