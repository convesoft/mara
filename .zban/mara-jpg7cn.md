---
title: Initialize projects and manage installed grammar pins
status: todo
type: task
tags:
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-ms0djk
  - mara-dnjcjs
  - mara-nhbpx9
  - mara-19zxmv
  - mara-4tzzhg
created_at: 2026-12-28T16:35:09Z
---

Reproduce init, agent guidance, catalog lookup and code add/update using the shared templates and protocol. Splice only admitted TOML byte ranges and preserve the original write order.

Mara items: REQ-PROJECT-INIT, REQ-AGENT-GUIDE, REQ-UPDATE-OUTDATED-PINS, REQ-WARN-OUTDATED-PIN, REQ-ONLY-CODE-COMMANDS-DOWNLOAD, ADR-CATALOG-LISTS-REPLACED-PINS.

Check in disposable projects. Compare every init, guide and code case. Include unsupported inline and dotted tables, comments, LF and CRLF, multiple query files, re-run behavior, wrong expected digest and no unrequested network. Keep every Rust assertion and reference case. Run dev checks and the checks for the changed paths.

Prove cli::catalog::tests::reads_the_built_in_catalog_and_refuses_invalid_entries from mara-ms0djk. Exercise the real embedded catalog and malformed inputs with the Blood parser, including the original URL and checksum checks. Map its passing test without changing the original case.
