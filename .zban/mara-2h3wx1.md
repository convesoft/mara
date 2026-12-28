---
title: Port Mara to Blood
status: draft
type: epic
tags:
  - blood
  - maintainer
related:
  - mara-f4cgt2
  - mara-sryn9a
created_at: 2026-12-28T13:25:20Z
---

**Outcome.** A `mara` written in Blood passes the checks of the Rust one ([Check a port](../docs/distribution.mara.md#check-a-port), ADR-PORT-CHECKS), and the maintainer has decided whether it replaces it.

This is a draft. The maintainer plans the port and has not started it. Each question below needs an answer before the work that depends on it. The recommendations are the agent's, and only the build of an addon and a browser module and the loading of grammars have been tried in Blood code.

## Open questions

- [x] **How does the port load grammars?** Mara runs each language's tree-sitter grammar as a pinned WebAssembly module. Blood's `pkg/tree_sitter` at v0.0.25 reads tables of its own format, `.bstb` v2, that are extracted ahead of time. Its README lists as missing: compiling a grammar at run time, minimum-cost error recovery, and external scanners other than JavaScript's. Tried on 2026-12-28 on Linux x86-64: a Blood 0.0.25 program of about 490 lines called the C libraries that the Rust one uses, tree-sitter 0.27.2 and Wasmtime 48.0.8, through FFI. It loaded the 13 pinned grammars unchanged and evaluated the text predicates of the queries with `pkg/regex`. Its comments, attributes, declarations, tests, namespaces and modules were identical to those of the grammar code of `main` on 4,581 source files with 14,307 tests, and on 865 pieces cut from the middle of such files. On warm files, parsing took from 7% less to 18% more time than the Rust code for Go, Python, Rust and TypeScript. A cut, empty or random grammar and a wrong query gave an error, and a time limit stopped a parse. One of 12 grammars with flipped bits hung the program. Mara's checksum rejects such a file, and Mara also abandons a grammar that does not answer. The prototype has neither. Not tried: abandoning a grammar's thread, the 10-second load limit, the check of the module's functions (`crates/mara/src/grammar/module.rs`), use from several threads, the browser module, and macOS or Windows. Decided by the maintainer on 2026-12-28: call the two C libraries through FFI, keep the pinned grammars, and do not use `pkg/tree_sitter` (ADR-PORT-GRAMMARS in `docs/distribution.mara.md`). Try the abandoned thread first when the work starts. The prototype is on the branch `prototype/blood-grammars`, which is not merged.
- [ ] **How does the port sandbox Soufflé?** The Rust code restricts it with Landlock and seccomp, and no Blood wrapper for either was found. ADR-SOUFFLE-SANDBOX and ADR-SANDBOX-REQUIRED have only Rust tests as proof. Recommendation: call the system interfaces through FFI, write tests that start the executable first, and accept no port that runs Soufflé without the sandbox.
- [x] **Do the browser module and the Node addon move to Blood too, and when?** Blood 0.0.25 can build both kinds of file. Tried on 2026-12-28 with one function that takes bytes and returns bytes, the shape of `mara_call`: Node called it through an addon, and a `wasm32-unknown-unknown` module without imports answered it in Node's WebAssembly engine. The addon needs a small C file for Node's interface, linked to Blood's library by a separate step. The WebAssembly build needs LLD 23. Mara's engine itself, grammars and rules in the browser were not tried. Decided by the maintainer on 2026-12-28: move both, after the executable passes its checks, and keep the Rust ones until then (ADR-PORT-HOSTS in `docs/distribution.mara.md`). `dev benchmark addon` and `dev benchmark browser` compare them with the Rust ones.
- [ ] **May the port use Blood's TLS and BLAKE3?** Blood calls its cryptography and TLS unaudited and not for production. Mara downloads grammars over TLS and checks them with BLAKE3. Recommendation: use audited C libraries through FFI for both.
- [ ] **Which differences from the release are acceptable?** The cases `wording/` of `dev verify cli` hold messages of the TOML library, and `markdown/` holds documents on which parsers can differ. Recommendation: accept other wording of library messages, case by case, and no difference in Markdown that changes an item, a link or a written byte.
- [ ] **Does the port get the debug hooks and the counters of `--debug-stats`?** The suites that pause, stop or stall a process need the hooks of `crates/mara/src/hooks.rs`, and the scaling tests need the counters. Recommendation: yes to both, with the hooks only in a test build.
- [ ] **What replaces the tests that reach only Rust code?** These are the unit tests in `crates/*/src` and the suites of `mara-engine` and `mara-in-process`. Recommendation: list the contracts that only they prove, and move each to a test that starts the executable where one can.
- [ ] **Which Blood release does the port pin?** The installed compiler is 0.0.25, and Mara's grammar and test reader for Blood follow 0.0.24. Blood promises no compatibility before 1.0. Recommendation: pin one exact release, and move the compiler, the grammar and the reader together.
- [ ] **Is mara-sryn9a fixed first?** Until then a Blood test can get the result of another test with the same name in a file that Mara does not index. Recommendation: fix it before evidence of the port counts.
