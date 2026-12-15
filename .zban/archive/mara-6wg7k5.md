---
title: Exclude unreliable grammar fallback evidence from code facts and readiness gates
status: done
type: bug
priority: high
parent: mara-qzp1gd
discovered_from: mara-7ztypp
created_at: 2026-12-15T14:22:57Z
closed_at: 2026-12-15T17:40:35Z
---

At b22b191, both engineering gates `verified` and `release-ready` incorrectly passed when the Rust grammar was missing. A string literal was the only evidence of implementation. The same requests with the grammar installed correctly failed as not_implemented.

Reproduce in a valid engineering project with an accepted Requirement REQ-ONE, Need, Goal and Verification. Supply a complete passing verification_result for the current revisions and candidate. For release-ready supply empty validation_context and validation_result and mark the latter complete. Pin the catalog Rust grammar. Put a line `// @mara implements REQ-ONE` inside a multiline Rust raw string and add no real marker. Compare the gates with the grammar cached and an empty XDG_CACHE_HOME. In the latter both print unavailable-grammar and exit 0.

- [x] Prevent grammar fallback rows from proving implementation or readiness. Omit untrusted markers from program facts and leave code incomplete when scans of pinned files fall back. The two gates must report unavailable without trustworthy evidence, never pass on the string alone. An existing failure must still win.
- [x] Keep intentional basic scans, reliable evidence from other files and diagnostic fallback for browsing. Check per-file and per-language fallback, code-dependent invariants and gate explanations. Never keep a transient per-file timeout as a successful grammar scan for later requests. Test an unchanged file in the same session after a transient failure and compare with a cold scan. Preserve the separate process-wide rule for an abandoned grammar (ADR-GRAMMAR-WATCHDOG-THREAD).
- [x] Test real commands with the above fixture, healthy pin, missing pin assets, timeout, a true marker, and explicit basic mode. Include the compact comment in `fn sample() {}// @mara implements REQ-ONE`, which passes with a working grammar but is currently reported missing after fallback. Check applicable hosts, work counters and scaling.
- [x] Update docs/code.mara.md and the rule and template documentation with the distinction between fallback for browsing and evidence a program can use.

See REQ-TEMPLATE-GATES-PROVE-READINESS, REQ-CODE-MARKER-LINKS, REQ-ONLY-CODE-ADD-DOWNLOADS and REQ-UNAVAILABLE-NOT-PARTIAL.

## Summary of Changes

- Excluded grammar fallback markers from program facts and withheld code completeness on affected scans. Browsing retains the markers and diagnostics.
- Verified both readiness gates, explanations, invariants, warm retries, edits, mixed languages and no downloads across the applicable CLI, daemon, MCP, Node and Chromium paths.
- Passed fast and exclusive full checks, including work counters and scaling. Schema and project validation passed with no missing enforcement.

## Decisions made

- Record the pin on each file so an intentional basic scan and an unavailable grammar can share scanned bytes without sharing reliability.
- Retain the bytes of a timed-out file for a fresh parse on the next request. Reuse its basic scan only after the same failure recurs. Keep abandoned grammars unavailable for the life of the process.
