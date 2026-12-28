---
title: Port Mara to Blood
status: in-progress
type: epic
tags:
  - blood
related:
  - mara-f4cgt2
  - mara-sryn9a
created_at: 2026-12-28T13:25:20Z
---

**Outcome.** The Blood executable, Node addon and browser module pass Mara’s checks for every operation except `project convert`, which stays in Rust. The maintainer decides whether to switch builds after reviewing the evidence and rollback plan.

On 2026-12-28 the maintainer approved the recommendations below and commissioned the port. Keep the installed Rust Mara and its source. The maintainer will decide on switchover and release after the port passes its checks. The decision log is in [`.audit/blood-port.tsv`](../.audit/blood-port.tsv).

## Decisions

- [x] **Does Blood provide `project convert`?** No. Keep it and its checks in Rust. Blood must still recognize legacy projects, refuse unsafe changes and read the current format. [ADR-PORT-CONVERSION](../docs/migration.mara.md#01MAZ0CWMY8XPPYNPQ1QR0NDFP)

- [x] **How does the port load grammars?** Mara runs each language's tree-sitter grammar as a pinned WebAssembly module. Blood's `pkg/tree_sitter` at v0.0.25 reads tables of its own format, `.bstb` v2, that are extracted ahead of time. Its README lists as missing: compiling a grammar at run time, minimum-cost error recovery, and external scanners other than JavaScript's. Tried on 2026-12-28 on Linux x86-64: a Blood 0.0.25 program of about 490 lines called the C libraries that the Rust one uses, tree-sitter 0.27.2 and Wasmtime 48.0.8, through FFI. It loaded the 13 pinned grammars unchanged and evaluated the text predicates of the queries with `pkg/regex`. Its comments, attributes, declarations, tests, namespaces and modules were identical to those of the grammar code of `main` on 4,581 source files with 14,307 tests, and on 865 pieces cut from the middle of such files. On warm files, parsing took from 7% less to 18% more time than the Rust code for Go, Python, Rust and TypeScript. A cut, empty or random grammar and a wrong query gave an error, and a time limit stopped a parse. One of 12 grammars with flipped bits hung the program. Mara's checksum rejects such a file, and Mara also abandons a grammar that does not answer. The prototype has neither. Not tried: abandoning a grammar's thread, the 10-second load limit, the check of the module's functions (`crates/mara/src/grammar/module.rs`), use from several threads, the browser module, and macOS or Windows. Decided by the maintainer on 2026-12-28: call the two C libraries through FFI, keep the pinned grammars, and do not use `pkg/tree_sitter` (ADR-PORT-GRAMMARS in `docs/distribution.mara.md`). Try the abandoned thread first when the work starts. The prototype is on the branch `prototype/blood-grammars`, which is not merged.
- [x] **How does the port sandbox Soufflé?** Use FFI for Landlock and seccomp. Require both before starting Soufflé and check them through the executable on each Linux target. [ADR-PORT-SANDBOX](../docs/distribution.mara.md#01MAYP88EKQT7PWJBYHF256WB1)
- [x] **Do the browser module and the Node addon move to Blood too, and when?** Blood 0.0.25 can build both kinds of file. Tried on 2026-12-28 with one function that takes bytes and returns bytes, the shape of `mara_call`: Node called it through an addon, and a `wasm32-unknown-unknown` module without imports answered it in Node's WebAssembly engine. The addon needs a small C file for Node's interface, linked to Blood's library by a separate step. The WebAssembly build needs LLD 23. Mara's engine itself, grammars and rules in the browser were not tried. Decided by the maintainer on 2026-12-28: move both, after the executable passes its checks, and keep the Rust ones until then (ADR-PORT-HOSTS in `docs/distribution.mara.md`). `dev benchmark addon` and `dev benchmark browser` compare them with the Rust ones.
- [x] **May the port use Blood's TLS and BLAKE3?** Use Blood 0.0.25’s built-in BLAKE3 with the maintainer’s approval of that unaudited implementation. Keep TLS in an audited C library. Verify every pin before use or write. [ADR-PORT-LIBRARIES](../docs/distribution.mara.md#01MAYP88EZXKDCWP1EFCPF1RH5)
- [x] **Which differences from the release are acceptable?** Review library wording case by case. Preserve every item, link and written byte. [ADR-PORT-PARITY](../docs/distribution.mara.md#01MAYP88FBNBSZQ5QSV6HVH908)
- [x] **Does the port get the debug hooks and the counters of `--debug-stats`?** Retain the counters and compile the hooks only into the test build. [ADR-PORT-HOOKS](../docs/distribution.mara.md#01MAYP88FPTNYVCFZZHSN44D4Z)
- [x] **What replaces the tests that reach only Rust code?** Map every Rust-only contract to its replacement check. Use the real executable where possible. [ADR-PORT-PROOF](../docs/distribution.mara.md#01MAYP88G1TA7MKETNBKJ0ZA8C)
- [x] **Which Blood release does the port pin?** Pin Rust at `c63a054709494004ba9bb2103f51ac964e3f06cd` and Blood at `0.0.25`. Move the compiler, grammar and report reader together. [ADR-PORT-BASELINE](../docs/distribution.mara.md#01MAYP88E25197373N1TXPXJBZ)
- [x] **Is mara-sryn9a fixed first?** Fix mara-sryn9a before counting Blood results as proof. [ADR-PORT-EVIDENCE](../docs/distribution.mara.md#01MAYP88GE8EZPF2KG5SNMBHGW)

The maintainer also approved replacements for Rust libraries and tools that preserve behavior and safety. See [ADR-PORT-TOOLS](../docs/distribution.mara.md#01MAYP88GYP91284RCTY0A0042). These checkmarks record the decisions. The child issues track their implementation.
