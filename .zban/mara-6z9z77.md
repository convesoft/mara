---
title: Include nested third-party notices from locked Rust dependencies in the packages
status: in-progress
type: bug
priority: high
parent: mara-qzp1gd
related:
  - mara-h5fde2
discovered_from: mara-6qcfn5
created_at: 2026-12-15T15:25:06Z
---

The 0.4.0-rc.2 local tarballs at dbb9397 list every external package in the locked normal/build dependency graphs. The generator only reads top-level files, a top-level licence directory and Cargo’s license_file. Some included code has additional notices inside the source tree. Retain the generator chosen in mara-6qcfn5 and include those notices before stable 0.4.0. This is separate from the C/C++ runtime review in mara-h5fde2.

- [x] Inspect locked source files and effective release features. Cover regex-syntax 0.8.11 src/unicode_tables/LICENSE-UNICODE, tree-sitter 0.27.2 src/unicode/LICENSE, ring 0.17.14 third_party/fiat/LICENSE and the two src/polyfill/once_cell notices named in its root LICENSE. Include attribution and licence text in the applicable THIRD-PARTY-LICENSES. Use the existing text deduplication and credit each source. A bounded list of verified files is enough. Do not copy Rust source files such as copying.rs.
- [x] Keep target and feature claims accurate. For the shipped targets cargo tree shows tracing-core with std (spin disabled), regex-syntax with Unicode features on Linux but only std for the separate mara-wasm build, and tree-sitter only on Linux. Check other nested notices and retain conservative coverage without claiming every inventoried file is linked.
- [ ] Add regression tests for missing expected files and attribution, preserve the locked inventories and check the actual dispatcher and native tarball contents. Exercise notice generation for both Linux targets. Leave staged compatibility checks to mara-a4m588.

See ADR-ONE-MAIN-PACKAGE and REQ-RUN-WITHOUT-TOOLCHAIN. Include notices conservatively. Do not claim legal sufficiency.
