---
title: Decide how Blood treats incomplete downloads and conflicting redirects
status: done
type: task
priority: high
tags:
  - blood
parent: mara-2h3wx1
discovered_from: mara-19zxmv
created_at: 2026-12-28T17:35:30Z
closed_at: 2026-12-28T18:53:11Z
---

A loopback comparison of c63a0547 fetch.rs with Blood 0.0.25, curl 8.24.0 and OpenSSL 3.5.10 on Linux x64 found three differences that can turn success into refusal or a timeout. None is a library wording change. Keep the Rust client unchanged.

- On an HTTPS response with no declared length and no TLS close_notify, Rust returned the three body bytes and the trial refused the incomplete transfer.
- On a redirect with two different Location fields Rust followed the last. The trial refused the conflicting fields.
- When the server completed the Location line and sent nothing further, Rust followed it. The trial was still waiting at the 60-second observation. The separate whole-fetch deadline test ended at 300 seconds on both clients. When the server sent one more header and then stopped, both clients followed the redirect without waiting for the end of the header block. Keep that successful case.

**Recommendation** Keep the TLS completion check. Reject conflicting redirect targets. When the response stops immediately after the Location line, wait for the client library to deliver the value or for the existing deadline. This request does not cover any other redirect. Keep the existing 30-second connection and 300-second fetch bounds, per-request proxy rules and five-redirect limit. Report fetch-failed and preserve every project and cache byte on failure. Continue to refuse an address that the client interprets differently. Record any permitted change in the download decision and compare the unmodified reference cases. Do not equate stricter library behavior with existing approval.

The prototype also lacked module validation and durable staging. Restore both without exception. Retain the timing and proxy controls, the 64 MiB limit, peer identity, roots, all checksum checks and cache checks. These remain implementation obligations in mara-19zxmv, not requested exceptions.

Mara items: ADR-PORT-DOWNLOADS, ADR-PORT-FETCH, ADR-PORT-LIBRARIES, ADR-PORT-PARITY, ADR-UREQ-RUSTLS-FETCH, ADR-GRAMMAR-TRUST-ON-FIRST-USE, REQ-ONLY-CODE-COMMANDS-DOWNLOAD.

- [x] Decide whether to approve the three stricter outcomes for malformed or incomplete responses.
- [x] Exercise each outcome over loopback with an ordinary successful retry. Verify no file change on refusal, including on first use and in a populated cache.

**Decision** The maintainer approved precisely these three outcomes for Blood. Preserve the immediate success when one more complete header follows Location. Rust stays unchanged. See ADR-PORT-DOWNLOADS. The production tests belong to mara-19zxmv.

**Proof** ADR-PORT-DOWNLOADS records the approved outcomes. On Linux x64 with Blood 0.0.25, curl 8.24.0, OpenSSL 3.5.10 and Wasmtime 48.0.8 the loopback client refused the two malformed responses and stopped at 300 seconds on the stall. With a further complete header it still followed immediately. All 24 cache cases and four full-deadline cases preserved contents, inode, mode, size and timestamps after refusal. All retries fetched the real grammar and query and then reused the cached files. The 25 code add comparisons passed. The transport checks used a local test root in the pinned fetcher, and the unmodified Rust command used loopback HTTP. These trials do not cover the Blood configuration editor.

**Limit** Waiting for the entire header block would delay a valid redirect. Missing module checks or unflushed staged files are unacceptable. Keep both in mara-19zxmv. A 200 response with conflicting Location fields needs a separate decision in mara-dtdxsb.

**Checks** A disposable copy passed dev checks with 1,110 nextest and 220 Vitest cases, the schema, project and tracker. Both comparisons were complete and retained all 1,282 tests. The 204 enforcement rows had no gaps.
