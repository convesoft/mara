---
title: Expand Mara code indexing and match tests from one runner per language
status: draft
type: epic
priority: critical
tags:
  - languages
created_at: 2026-12-22T19:19:45Z
---

Follow the maintainer’s order from top to bottom. P0, P1, P2 and P3 map to critical, high, normal and low. The tags preserve the tier when priorities change. JavaScript and TypeScript stay with mara-nz4zdy and mara-jbpezf.

| Tier | Language | Indexing | Proposed runner | Test support |
| --- | --- | --- | --- | --- |
| P0 | Bash and POSIX sh | mara-1rp5fe | ShellSpec | mara-q37pkp |
| P0 | YAML | mara-eanggz | Helm unittest | mara-10sf3v |
| P0 | Python | Shipped | pytest | mara-d0qtms |
| P1 | Apex | mara-6ffhsm | Salesforce Apex tests | mara-191mtb |
| P1 | Go | mara-na43ff | go test | mara-hc1pff |
| P1 | SQL and PostgreSQL | mara-0ynmp5 | pgTAP | mara-xb8wrv |
| P2 | Lean 4 | mara-tbn7kd | LSpec | mara-yk539z |
| P2 | Soufflé Datalog | mara-6wv5w4 | — | — |
| P2 | HTML | mara-sy1t27 | — | — |
| P2 | CSS | mara-qaytfg | — | — |
| P3 | Lua | mara-c7k472 | Busted | mara-68jwhj |
| P3 | QML | mara-qj4e4y | Qt Quick Test | mara-vazmtv |
| P3 | C | mara-0jhna4 | cmocka | mara-43z7e2 |
| P3 | C++ | mara-fa0cm9 | GoogleTest | mara-xangat |
| P3 | C# | mara-1dnkc9 | NUnit | mara-ywfp08 |
| P3 | Java | mara-vpq4z7 | JUnit Jupiter | mara-v7qtde |

Each indexing issue delivers a working `code add` language and declaration links under [code links](../docs/code.mara.md) (REQ-ONLY-CODE-ADD-DOWNLOADS, REQ-CODE-MARKER-LINKS). Show where a marker belongs with `get` and `relation list`, reject lookalikes in strings, and check basic fallback when the pin is unavailable. Use licensed, reproducible grammar assets and exercise the real CLI on disposable projects.

Each test issue proposes one runner. Discover tests, import a real report and prove the linked result under [test results](../docs/results.mara.md) (REQ-TEST-DECLARATIONS, REQ-READ-TEST-REPORT, REQ-LEAN-TEST-RESULTS, REQ-LEAN-TEST-GATE). The caller runs the tests. Follow ADR-OWN-TEST-QUERIES and ADR-FIT-BY-LINE-OR-NAME. Record the runner choice, alternatives and limitations in the relevant Mara items with the implementation.

Keep HTML, CSS and Soufflé scoped to indexing unless a runner can identify tests declared in those files. Track non-test evidence separately in mara-n62j92. An ordinary workflow step, a proof or a successful tool exit cannot establish that a linked test passed.

- [ ] For each merged test query, complete its follow-up under this epic to pin the published commit and checksum. Verify that a fresh project gets discovery and results without a `--tests` override.
