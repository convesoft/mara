---
title: Expand Mara code indexing and match tests from one runner per language
status: todo
type: epic
priority: critical
tags:
  - languages
created_at: 2026-12-22T19:19:45Z
---

Run P0, P1 and P2 in parallel. Finish each language’s indexing issue before starting its test integration. Keep P3 in draft. P0, P1, P2 and P3 map to critical, high, normal and low. The tags preserve the tier when priorities change. JavaScript and TypeScript stay with mara-nz4zdy and mara-jbpezf.

| Tier | Language | Indexing | Proposed runner | Test support |
| --- | --- | --- | --- | --- |
| P0 | Bash and POSIX sh | mara-1rp5fe | Bats | mara-q37pkp |
| P0 | YAML | mara-eanggz | — | — |
| P0 | Python | Shipped | pytest | mara-d0qtms |
| P1 | Apex | mara-6ffhsm | Salesforce Apex tests | mara-191mtb |
| P1 | Go | mara-na43ff | go test | mara-hc1pff |
| P1 | SQL and PostgreSQL | mara-0ynmp5 | pgTAP | mara-xb8wrv |
| P2 | Lean 4 | mara-tbn7kd | LSpec | mara-yk539z |
| P2 | HTML | mara-sy1t27 | — | — |
| P2 | CSS | mara-qaytfg | — | — |
| P3 | Lua | mara-c7k472 | Busted | mara-68jwhj |
| P3 | QML | mara-qj4e4y | Qt Quick Test | mara-vazmtv |
| P3 | C | mara-0jhna4 | cmocka | mara-43z7e2 |
| P3 | C++ | mara-fa0cm9 | GoogleTest | mara-xangat |
| P3 | C# | mara-1dnkc9 | NUnit | mara-ywfp08 |
| P3 | Java | mara-vpq4z7 | JUnit Jupiter | mara-v7qtde |

Each indexing issue delivers a working `code add` language and declaration links under [code links](../docs/code.mara.md) (REQ-ONLY-CODE-COMMANDS-DOWNLOAD, REQ-CODE-MARKER-LINKS). Show where a marker belongs with `get` and `relation list`, reject lookalikes in strings, and check basic fallback when the pin is unavailable. Use licensed, reproducible grammar assets and exercise the real CLI on disposable projects.

Each test issue proposes one runner. Discover tests, import a real report and prove the linked result under [test results](../docs/results.mara.md) (REQ-TEST-DECLARATIONS, REQ-READ-TEST-REPORT, REQ-LEAN-TEST-RESULTS, REQ-LEAN-TEST-GATE). The caller runs the tests. Follow ADR-OWN-TEST-QUERIES and ADR-FIT-BY-LINE-OR-NAME. Record the runner choice, alternatives and limitations in the relevant Mara items with the implementation.

Limit YAML, HTML and CSS to indexing. Track non-test evidence separately in mara-n62j92. An ordinary workflow step, a proof or a successful tool exit cannot establish that a linked test passed.

The shared foundation comes before P3 and mara-jbpezf: mara-k4j58r, mara-mf2rc4, mara-vtprgq and mara-5yge47 for reports, mara-z412bw and mara-4pqr6m for indexing, mara-jkdzkt for copied queries and mara-wf8ty3 for the scanner version. A language issue adds to it and copies none of it.

- An indexing issue adds a catalog entry, its queries, a row in the table of fixture grammars and a row in the table of indexing cases. Its own test file holds only what no other language has.
- A test issue adds an entry in the runner table with a decoder and a placing, a profile where the report is XML, a row in the table of reader cases, a row for the lean views and a row in the runner table of `docs/results.mara.md`.
- What the foundation lacks is added to the foundation, for every language. Review rejects a second copy of a helper, a stage or a documented fact.
- The scanner version rises only while it still equals that of the last stable release.

- [ ] For each merged test query, complete its follow-up under this epic to pin the published commit and checksum. Verify that a fresh project gets discovery and results without a `--tests` override.
