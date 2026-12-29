---
title: Compute Mara’s digests with Blood’s built-in BLAKE3
status: done
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-bgtvwt
created_at: 2026-12-28T16:34:11Z
closed_at: 2026-12-28T21:58:21Z
---

Reproduce exactly the Rust input streams, chunk boundaries, domains, checksum spelling and fixed sizes for content, revisions, generations, cursor keys and grammar pins. Use Blood 0.0.25’s built-in std.hash.Blake3 in the pure engine, as approved in ADR-PORT-LIBRARIES. Keep the existing algorithm and every pin check.

Mara items: ADR-PORT-LIBRARIES, ADR-SCAN-HASH, REQ-SCAN-HASH, REQ-STABLE-IDENTITY.

Check in disposable projects. Compare the official vectors, every hash fixture and real pins, lengths around chunk boundaries, changed queries and wrong inputs. Prove refusal before use or write. Compare one-shot and streaming digests across native and WebAssembly targets. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

## Proof

`blood/engine/digest.blood` gives digests a type with its text and pins, a hasher for keys, and the keys whose inputs exist: code markers, the schema layer, reads, validations, the scan hash and ignore patterns. `GrammarPin.check` and `TestsPin.check` refuse contents that a pin does not name. The issues that own the other inputs have the exact rules.

- `dev verify digest`: 100 of 100 checks pass, also with the seeds 2 to 6 before the number of fault copies went from 3 to 2. Rust and Blood, native and as WebAssembly without imports, give the same answers: the 35 official vectors, all lengths of the issue and around 16 KiB, 64 KiB, 1 MiB and 4 MiB, one-shot against streaming, digest texts and all keys. Inputs that differ never share a key. About 30 s.
- Cutting covers every place for each length up to 1,025 and for 2,047 to 2,049, 3,072 and 8,192, every pair of places up to 193 bytes, and every way at all for up to 12 bytes, also for the 12 bytes around the ends of blocks, chunks and batches. Longer inputs are cut around their blocks and batches, and in pieces of equal size.
- Every real pin of the catalog, the replaced ones included, `.mara/config.toml` and `reference/cases.mjs` takes the contents it names. Changed contents and malformed pins are refused.
- Each of 19 planted faults changes an answer, and unchanged copies change none.
- The keys of a snapshot, a code layer, code links and an evaluation have no Blood code yet. The probe holds their rules, and Rust's public functions give the same keys.
- `dev blood test`: 147 of 147 pass, with the three Rust tests of `hash.rs` assertion by assertion. `dev verify engine`: 70 of 70. `dev verify blood`: 99 of 99. `dev verify toml`: 52 of 52.

The comparison itself had two faults, both found by its runs. Its sample for the planted faults held no long cut, so a fault in streaming went unseen. Copies that shared Blood's object cache could fail to build at once, so each now has its own.

Not proved: an ARM build, the rules of the daemon's build key, of a browser run and of a validation's program files, which are read from private Rust code, and refusal before a write, which needs the code of mara-fqebca and mara-19zxmv.

Rejected:

- A Blood type for each kind of key. Rust's keys mix freely as parts of other keys, and a cursor holds any of them.
- Code for the streams whose inputs do not exist. It would fix the shape of those inputs before their issues do.
