---
title: Decide how to handle two conflicting Location fields on a successful response
status: in-progress
type: task
tags:
  - blood
parent: mara-2h3wx1
discovered_from: mara-dme363
created_at: 2026-12-28T18:51:41Z
---

The approval in mara-dme363 covers redirects. A 200 response is not a redirect. In a loopback TLS trial the pinned Rust fetcher returned the three-byte body of a 200 response with two different Location values. curl 8.24.0 returned error 8, Multiple Location headers, without passing a body to Blood. Both clients accepted two identical values with the same body. Neither made a second request.

**Recommendation** Approve fetch-failed for a 200 response with conflicting Location values. Keep the audited transport, certificate and peer checks and no-write rule. Check equal values remain successful. Never reinterpret an error as a valid empty body or patch the library to ignore it. Keep every other status and redirect decision intact.

Mara items: ADR-PORT-DOWNLOADS, ADR-PORT-FETCH, ADR-PORT-LIBRARIES, ADR-PORT-PARITY, REQ-ONLY-CODE-COMMANDS-DOWNLOAD, ADR-GRAMMAR-TRUST-ON-FIRST-USE.

- [x] Decide whether to accept this refusal for an otherwise successful response.
- [ ] Exercise equal and conflicting values on loopback with the real grammar and query, both cache states and a successful retry.

The maintainer approved this additional refusal on 2026-12-28. It applies only to conflicting Location values. ADR-PORT-DOWNLOADS records both the refusal and the successful control.
