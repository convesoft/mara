---
title: Decide how to handle two conflicting Location fields on a successful response
status: done
type: task
tags:
  - blood
parent: mara-2h3wx1
discovered_from: mara-dme363
created_at: 2026-12-28T18:51:41Z
closed_at: 2026-12-28T19:11:31Z
---

The approval in mara-dme363 covers redirects. A 200 response is not a redirect. In a loopback TLS trial the pinned Rust fetcher returned the three-byte body of a 200 response with two different Location values. curl 8.24.0 returned error 8, Multiple Location headers, without passing a body to Blood. Both clients accepted two identical values with the same body. Neither made a second request.

**Recommendation** Approve fetch-failed for a 200 response with conflicting Location values. Keep the audited transport, certificate and peer checks and no-write rule. Check equal values remain successful. Never reinterpret an error as a valid empty body or patch the library to ignore it. Keep every other status and redirect decision intact.

Mara items: ADR-PORT-DOWNLOADS, ADR-PORT-FETCH, ADR-PORT-LIBRARIES, ADR-PORT-PARITY, REQ-ONLY-CODE-COMMANDS-DOWNLOAD, ADR-GRAMMAR-TRUST-ON-FIRST-USE.

- [x] Decide whether to accept this refusal for an otherwise successful response.
- [x] Exercise equal and conflicting values on loopback with the real grammar and query, both cache states and a successful retry.

The maintainer approved this additional refusal on 2026-12-28. It applies only to conflicting Location values. ADR-PORT-DOWNLOADS records both the refusal and the successful control.

**Proof** Ran `dev exec ./compare.sh strict` and `dev exec ./compare.sh cache` in disposable copies with a private loopback CA. All 49 header cases met their recorded outcomes. Both clients accepted identical values. In six cases with conflicting values in a 200 response the Rust reference accepted the body and Blood refused. The cases covered grammar.wasm and tags.scm on first use, with a populated cache and with a damaged cache. Refusal preserved every file and its metadata. All 30 cache checks passed twice. In the second run all 30 retries used duplicate identical Location values on both real files. Each retry made exactly one request per file, stored the pinned bytes with mode 0600, loaded the grammar and then read it without the network. The untrusted test CA control failed and the supplied test CA worked.

`dev checks` passed 1,110 nextest and 220 Vitest cases. Project, schema and tracker checks passed. Both revision comparisons kept 1,282 tests. No missing checks in 205 enforcement rows. This resolves the decision. Integration and the same controls on the built executable remain in mara-19zxmv. Discarding curl's error or retrying without TLS would accept unverified bytes.
