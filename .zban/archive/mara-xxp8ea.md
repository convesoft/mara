---
title: Build a pinned Blood workspace beside Rust
status: done
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-3kesx7
created_at: 2026-12-28T16:33:01Z
closed_at: 2026-12-28T17:53:44Z
---

Add the Blood 0.0.25 workspace below blood/, a pure engine package, separate native test and release roots, frozen dependencies and a per-checkout store. Carry Mara's version from the shared source. Use zban's scripts/blood as a reference. Keep Rust the default and avoid a fallback to it.

Mara items: ADR-PORT-BASELINE, ADR-PORT-HOOKS, ADR-PORT-CHECKS, ADR-DEV-COMMANDS, REQ-RUN-WITHOUT-TOOLCHAIN.

Check in disposable projects. Compile from empty and warm stores. Repeat ordinary pure tests to prove caching. Verify the artifact version and that the release omits the test hook names. Run both Rust and Blood builds. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Use ADR-PORT-ENGINE and ADR-PORT-TARGETS. Check a locked dependency and a clean source mutation as well as the version string.

**Proof** On a disposable copy of 2d81b286 with these changes, `dev checks` passed 1,110 nextest and 220 Vitest cases. Project and schema validation and the enforcement map were clear. Both change views were complete with 1,282 tests before and after. `dev evidence` reported the Blood reference checks separately, without treating them as passed by Rust. `dev blood build`, `dev blood release`, `dev blood check` and `dev blood test` worked with Blood 0.0.25. All five tests ran in a new store and all five were cached on a second unchanged run. The lint advice for ignoring a closed output stream matches the Rust behavior.

**Controls** `dev verify blood` passed 44 checks, including mistaken versions, untrusted or inherited stores, a real locked package, a changed source, a deliberately leaked hook, a host test and an unexpected effect in a previously pure test. Require every original pure test and a majority of the whole new suite to cache. A refusal of a malformed argument or the implementation of `--version` does not prove any other operation. The full CLI and its exact comparisons remain separate issues.

**Rejected** An inherited toolchain or shared store that can select another checkout, a second copy of the release version, a production test-hook gate and a dependency added merely to make a lock file. The first actual external package must bring its compiler-generated lock and a verified fetch. Keep all existing Rust tasks and the installed binary in place.

**Review and recheck** Concurrent runs on a cold store could end each other with “source was superseded by a newer owner”. Starting the debug and release builds together lost the debug executable three times in three new stores. The wrapper now serializes access in each checkout. In disposable copies `dev verify blood` passed all 47 checks, including simultaneous compilations in two new stores. Against the previous wrapper the three new checks failed. The cache majority now counts actual workspace tests separately from a synthetic host test. Four extra host tests passed with five cached of nine. Adding a fifth failed the majority check as expected. An unrelated nested repository no longer breaks the checks. The command copies only the workspace inputs. Locking only builds failed for simultaneous check and test. Inheriting the lock would let a compiler daemon keep it.

**Second review** A Git file list missed Blood sources in `.git/info/exclude`. With five more host tests the compiler cached five of ten, while the verifier saw five of five. A linked `Cargo.toml` also let version probes touch the original file. Inherited `CDPATH` made the wrapper look for the wrong workspace. The verifier now copies regular inputs directly, including ignored tests. It skips unrelated repositories and generated version files, and refuses links before editing. The wrapper clears `CDPATH` before finding its root.

**Proof** `dev verify blood` passed all 54 checks in a disposable copy. The same five ignored host tests now fail only the cache majority check, with 53 of 54 passing. A linked manifest is refused with its contents and timestamp intact. Both hook tests ran with `CDPATH` set. Keeping links or asking Git alone which files to copy failed these controls.

**Third review** The synthetic ignored-test file could replace a source that already had that name in a disposable copy. The regular workspace passed but a valid file named `ignored_tests.blood` left 14 tests where the copy should have found 18. Fixed names in the other probes had the same risk. Choose unused names for paths and declarations, create files exclusively and check previous contents.

**Proof** `dev verify blood` passed all 55 checks, both on a regular copy and alongside the same four ignored host tests. That case failed at 9698d7d8 with 53 of 54. Overwriting the file again failed both `inputs/existing-file` and `inputs/ignored-tests` in a control. The original source stayed unchanged throughout.
