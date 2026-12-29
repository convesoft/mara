---
title: Match scan identity and comparisons across revisions
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-ztr2b2
  - mara-k9aje2
created_at: 2026-12-28T16:34:12Z
---

Compute the same complete scan descriptor, hash, version and change rows from the supplied inputs, including program contents, settings and grammar pins. Keep the existing public formats.

Mara items: REQ-SCAN-HASH, REQ-SCAN-CHANGES, ADR-SCAN-INPUTS, ADR-SCANNER-VERSION, REQ-LEAN-COMPARISON-UNAVAILABLE, REQ-LEAN-VERIFICATION-SNAPSHOT.

Check in disposable projects. Run every one-setting and ordering perturbation, explicit defaults and comments, old/new snapshot comparisons, unavailable causes, test and verification changes. Compare all values with Rust. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

## Digests (from mara-4q8znw)

`ScanInput`, `ScanKind`, `scan_hash` and `ignore_patterns_key` are in `blood/engine/digest.blood` and compared with Rust. This issue makes the inputs, in this order, as `scan_inputs` of `crates/mara-engine/src/scan.rs` does:

- Versions, with an empty path: `mara` (the release as a JSON string), `document_parser`, `code_scanner` and `scan_hash` (plain numbers).
- Settings, with the path `.mara/config.toml`, in the order of `add_config`. Text is a JSON string, a list is `[a, b]` with a comma and a space, and a pin is the JSON string of `Digest.checksum`. An optional list that is absent or empty (`inputs`, and `unavailable` of a gate) and a description that equals an invariant's message give no input. Without a `[rules]` table no `rules.` setting is an input. With one, `rules.programs` and then `rules.time_limit_seconds` always are, the time limit with its default of 10 when it is not set.
- Files: `schema` with the path of the setting, each `program` in the byte order of the paths, and each `gitignore` in the byte order of the directories, with the path of the file. The value is the text of the digest, that of `ignore_patterns_key` for the last kind.

Port the four tests of `scan.rs` here. They need `scan_inputs`.
