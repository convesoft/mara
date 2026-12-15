---
title: Should release builds strip mara and mara.node to reduce native package size?
status: done
type: task
tags:
  - maintainer
  - question
related:
  - mara-9a1zjp
discovered_from: mara-865a2e
created_at: 2026-11-25T18:30:35Z
closed_at: 2026-12-15T17:24:04Z
---

Goal: decide whether release builds of `mara` and `mara-node` should strip symbols (`strip = true` or `strip = "symbols"` in `[profile.release]`) before 0.4.0.

Context: in `0.4.0-rc.2` (`mara-865a2e`), each Linux native package grew to ~23 MB packed / ~70–79 MB unpacked because unstripped `bin/mara.node` is ~32 MB alongside unstripped `bin/mara`. Stripping release builds would substantially reduce npm download and disk size, at the cost of symbol names in native backtraces unless debuginfo is kept separately.

Original options:
- Strip symbols in `[profile.release]` before 0.4.0 (recommended; provisional: keep unstripped for rc.2).
- Keep release builds unstripped.

- [x] Compare package size and native panic backtraces, then record one choice for both Rust binaries in ADR-LINUX-BUILD-IMAGE.

## Decisions made

- Keep the Rust symbol tables in `bin/mara` and `bin/mara.node` for 0.4.0. Without a separate symbol archive, function names in pasted panic traces are worth the larger download and install during the rewrite.
  A workspace-wide `[profile.release]` setting would also strip WebAssembly names and release test symbols. The inherited `profiling` profile would lose its line tables without an override.

## Summary of Changes

Recorded the tradeoff in ADR-LINUX-BUILD-IMAGE. Builds and the existing stripped Soufflé stay unchanged.

The comparison used copies of the local Linux x64 `0.4.0-rc.2` package from PR #150 at `ec951ef`, before the Soufflé patch. GNU `strip --strip-all` on both Rust files and offline `npm pack` cut the download from 24,189,743 to 22,141,674 bytes (8.47%). Unpacked size fell from 79,776,383 to 63,437,511 bytes (20.48%). Dynamic exports matched. A Rust 1.100.0 panic probe kept the message and panic location but lost the Rust frames with `RUST_BACKTRACE=1`.

Both install runs passed 15 cases and failed the same three glibc 2.35 symbol checks on omahawk. Ubuntu 22.04 and arm64 verification remain in mara-a4m588. Mara schema and project validation passed.
