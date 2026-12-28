---
title: Decide how to handle item deletion after a non-ASCII final character
status: done
type: bug
tags:
  - blood
  - maintainer
parent: mara-2h3wx1
discovered_from: mara-3kesx7
created_at: 2026-12-28T16:18:11Z
closed_at: 2026-12-28T17:00:44Z
---

At c63a0547, on a disposable lean project with a single draft goal whose last paragraph ends in `é`, `mara --no-daemon item delete GOAL-A` panics at crates/mara-engine/src/write.rs:780 with exit 101. With or without a final newline the file stays unchanged. The same goal ending in `e` is deleted with exit 0. The start of a slice falls inside the last UTF-8 character. The 2,079-document edit trial found it and an independent minimal reproduction confirmed it.

I recommend fixing the Rust reference in a separate reviewed change, preserving every unrelated byte and using character boundaries for the deletion range. Then bring the fix into the Blood implementation. REQ-DELETE-ITEM and REQ-MINIMAL-REWRITE imply success but neither reproducing a panic nor silently changing the outcome is an approved parity exception. Check two-, three- and four-byte characters with no final newline, LF and CRLF, a following item and an unrelated paragraph. Assert exit, reread and exact file bytes, then compare both builds.

**Decision** The maintainer directed that Rust bugs stay untouched and Blood implement the required behavior without those bugs. ADR-PORT-REFERENCE-DEFECTS supersedes the earlier recommendation to fix Rust. The pin and every reference case remain intact. The actual Blood deletion checks belong to mara-t93fxs. Closing this question does not count them as passed.

- [x] Decide whether to reproduce the panic, change Rust or implement the correct deletion in Blood alone.
