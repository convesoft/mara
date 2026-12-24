---
title: Set the scanner version to 7, one step from the last release
status: todo
type: task
priority: high
tags:
  - indexing
  - audit
parent: mara-yp4pek
created_at: 2026-12-24T08:30:38Z
---

Goal: `SCANNER_VERSION` is one more than in the last release, and the code says when it rises.

Context: the maintainer decided on 2026-12-24 that the version rises once between two releases.
- `SCANNER_VERSION` (`crates/mara-engine/src/code.rs`) is 6 in `v0.4.1-rc.2`, the last release, and 11 at `6721d25`.
- Five merges after that release each raised it: `3905d2f` to 7 (Lean declarations), `626d564` to 8 (Apex), `8ef235d` to 9 (CSS), `f1c786f` to 10 (HTML comments) and `94f76d0` to 11 (LSpec). No release holds 7 to 11.
- It is part of the language key and of the marker key (`code.rs` near 57 and 72), which a session keeps in memory (`crates/mara/src/inputs.rs`), and of the scan hash as `code_scanner` (`crates/mara-engine/src/scan.rs` near 88).
- No other version constant changed after `v0.4.1-rc.2`: the parser is 17, the code layer 2, `mara.dl` 2, reads 2, evaluation 2 and the snapshot 2.

Do this before the next release. If a release holds 11 first, cancel this issue.

- [ ] `SCANNER_VERSION` is 7
- [ ] Nothing that a build of `3905d2f` to `94f76d0` stored is taken for current: confirm that no key with this version is written to disk, and that a daemon of such a build does not serve the new binary. A baseline that such a build exported is already no evidence, since ADR-SCAN-HASH asks for a new baseline with each release
- [ ] The comment at the constant, and a decision in `docs/code.mara.md` if the maintainer wants one, say that a change to what the scan gives raises the version only when it still equals that of the last release
- [ ] The issues of mara-yp4pek that still add a language name the rule

Relates to ADR-SCAN-HASH in `docs/comparison.mara.md`.
