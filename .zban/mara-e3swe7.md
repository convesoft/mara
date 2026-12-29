---
title: Execute bounded rules, queries and explanations
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-fxg6gk
  - mara-ns9k68
created_at: 2026-12-28T16:34:12Z
---

Integrate real confined Soufflé, stream and validate outputs, handle provenance, diagnostic rows, gate and report outcomes, explanations and cancellation. Keep all limits including escaped proof sizes and deadlines.

Mara items: REQ-EVALUATION-TIME-LIMIT, REQ-EXPLAIN-OUTCOMES, REQ-PROGRAM-FAULTS-REPORTED, REQ-UNAVAILABLE-NOT-PARTIAL, ADR-MARA-COMPUTES-GATE-OUTCOME, ADR-SOUFFLE-ROOT-PROOFS.

Check in disposable projects. Run programs, explain, fixtures, gate and fault cases. Split streams at every boundary, reject invalid replies and exercise missing stderr, timeouts, truncation, cancellation and repeated work. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Keep the original probe inputs, including malformed JSON rows, at the direct evaluator boundary in Blood. In review4, short-row and extra-row return recorded rows and not-row gives the recorded fault. The three invalid CLI inputs must still be refused before evaluation. Run all five admitted trial programs at the same direct boundary with the original snapshot relations. Keep the two existing Rust tests.

Replace the memory probe’s sample findings with the real configuration parser and invariant findings before giving mara-engine::diagnostic_memory credit. Preserve the 1,000 distinct 64-byte names, matching diagnostic codes and complete release of owned strings in both builds. Keep the leaked-name and allocation-cache controls. Exercise the original case under its own name and add the mapping for mara-bgtvwt.

## Digests (from mara-4q8znw)

The streams use `KeyHasher` of `blood/engine/digest.blood`: `new(kind, version)`, then `bytes` (an eight-byte length, the lowest byte first, and the bytes), `digest` (32 raw bytes), `optional` (a byte 1 and the digest, or a byte 0), `u32` (four raw bytes) and `u64` (a part of eight bytes after its length).

- Evaluation key: `new("mara evaluation", 2)`, `optional` snapshot key (absent for empty facts), `u32` number of the program's files, and for each in the order of `Program::files` `bytes` path and `digest` of its contents. `mara.dl` stands for Mara's declarations and has the hash of their text. Then `u32` number of supplied relations, and for each `bytes` name, `u32` number of rows, for each row `u32` number of values, and for each value `u32` 0 and `bytes` text for a symbol, or `u32` 1 and `u32` of the 32 bits of a number. Then `u32` number of outputs and `bytes` of each, `u32` time limit in seconds, `u64` memory limit and `u64` output limit in bytes. `dev verify digest` compares this rule with Rust. When the Blood code exists, make the probe call it.
- `read_key(layer, operation, parts, diagnostics)` for queries. The request's diagnostics are those of the inventory with the code files listed. After the evaluation, those of the scan of code, if the program read code, and then the refusal of each document that was refused as a whole are added, each only when no equal one is there, and all are sorted by path and then line, where equal places keep their order. The key takes all of them, not only those that a page shows.
  - `query list`: the schema layer key, no part and no diagnostic.
  - `query execute` and `query view`: the evaluation key, the operation by that name, the entry's name and the MIDs of the items asked for, in byte order and each once, and the request's diagnostics. An empty relation is a result as any other and has this key. Only an evaluation that failed gives `program-failed` and no key.
  - `query gate`: the entry's name and the MID of each judged item in the order asked for, each item once. The diagnostics are the problems that made the gate unavailable, in their own order, and then the request's, not sorted together.
  - `query report`: the entry's name and the MID of the item, and the diagnostics as for a gate.
  - The layer of a gate and a report is the evaluation key, and the snapshot key when there is none: when no program could be planned for the entry, because its program is missing or refused or the entry does not fit it. An evaluation that was planned and then failed, by a compile error, a fault, its time limit or a missing Soufflé, keeps the evaluation key.
