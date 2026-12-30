---
title: Decide whether the page text behind the cleanup's fixes becomes requirements
status: done
type: task
tags:
  - slop-audit
  - maintainer
discovered_from: mara-v4r24b
created_at: 2026-12-26T22:19:06Z
closed_at: 2026-12-29T13:41:26Z
---

**Question for the maintainer:** should these sentences of `docs/` become requirements? The fixes below rest on page text and on no Mara item, so their tests carry no `@mara verifies` marker, and Mara cannot show that the behavior is tested.

## Recommendation

Only the sentences on release and data safety: those of #432, and the one of `docs/authoring/writes.mara.md` in #418. The others can stay page text.

## The list

- #414, `docs/daemon.mara.md`, Lifecycle:
  - mara-src-04/f12 and the `status` half of f13: "`status` prints whether the daemon of the client's build runs, its process ID, the root of each open session, and how many operation requests it has run and answered since it started"
  - mara-src-02/f8, no test: "the client does not wait for it, and a start that fails does not fail the request"
  - mara-src-13/f3, tested only for a socket whose state cannot be read (`crates/mara/src/daemon.rs:662`), not for a failed `fcntl` or `poll`: "A client connects without blocking: while the daemon's queue of connections is full it tries again for at most 2 s, then serves its request in-process and starts no daemon"
- #415, `docs/daemon.mara.md`, Lifecycle:
  - mara-src-05/f1 and f2, the second without a test: "`daemon start` takes the lock and forks the daemon, which [...] closes every other descriptor it inherited but the socket of its listener for browsers, and listens; `start` then returns."
- #418:
  - mara-src-23/f5, `docs/daemon.mara.md`: "A watcher overflow or error triggers a full rescan: every session re-derives, which checks every input."
  - mara-src-15/f1, `docs/authoring/writes.mara.md`: "a failed read or write gives `io-error`"
- #423, `docs/distribution.mara.md`:
  - build-ci-02/f4: a refresh "publishes only while `main` holds the same code"
  - build-ci-02/f3: a refresh "fails unless every test it ran passed", which `packages/mara-npm/tests/coverage-baseline.test.ts:94` tests
  - build-ci-02/f8: no sentence states it and no test covers it. `scripts/check-coverage-selection.sh:96-99` prints what nextest reported when it cannot list the suite. mara-5drj7w asks for the test.
  - build-ci-02/f9: the local script refreshes "only if the main checkout is on a clean `main`"
- #431, `docs/rules/evaluation.mara.md`:
  - npm-01/f11: "A worker that cannot be started, a module that cannot be loaded or compiled, and a worker that fails are each a fault of the host for the run."
- #432, `docs/distribution.mara.md`:
  - build-ci-01/f6: "Existing versions or Git tags stop preparation."
  - build-ci-01/f7: "Publication uses npm Trusted Publishing with provenance, records existing dist-tags"
  - build-ci-01/f9: "Verify both Linux builds, package contents, SHA-256 checksums"

Checked: each quotation was compared with its page at `40e41cec`.

- [x] Get the maintainer's decision
- [x] File an issue for each requirement to write, with the marker on its test

## Decision of 2026-12-29

The maintainer followed the recommendation. One new issue, discovered from this one, holds the sentences on release and data safety. The others stay page text.
