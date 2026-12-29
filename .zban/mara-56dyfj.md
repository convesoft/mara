---
title: Refuse a grammar fetch in Blood when a proxy variable is not UTF-8
status: todo
type: bug
tags:
  - slop-audit
  - blood
parent: mara-2h3wx1
blocked_by:
  - mara-19zxmv
discovered_from: mara-1yj4gm
created_at: 2026-12-25T23:23:00Z
---

**Question.** Should `mara code add` and `mara code update` fail with `fetch-failed` before they connect when a proxy variable holds bytes that are not UTF-8?

**Today.** `usable_proxy` in `crates/mara/src/cli/code/fetch.rs` reads such a variable as absent, and so does the HTTP client (`ureq` 3.5.2, `Proxy::try_from_env`). The fetch then ignores the proxy that the user named and goes to the next proxy variable or connects directly (audit finding mara-src-04/f2). To see it with a debug build in a project that declares `rust`:

```sh
HTTP_PROXY=$'http://\xff:1' mara code add rust --repository http://127.0.0.1:9 --version 1
```

This prints `Connection refused`, so Mara did try to connect. A proxy URL that is text but unreadable is refused before a connection.

**Why this is a question.** The Proxies bullet under "Grammar assets" in `docs/code.mara.md` says that every fetch fails with `fetch-failed`, naming the variable and the scheme, when a variable "names a proxy that the client cannot read". That covers this case as written. But it is page text. No accepted requirement or decision states the proxy rule. REQ-ONLY-CODE-COMMANDS-DOWNLOAD and ADR-UREQ-RUSTLS-FETCH do not mention proxies. The cleanup may follow page text alone only when no input that works today is refused, and here one is. With `HTTP_PROXY=$'http://\xff:1'`, `code add` from a loopback repository exits 0 today and caches the grammar. It does so with a readable `ALL_PROXY` beside it too, the variable that the client reads first. Option 1 refuses both.

**Options.**

1. Refuse the fetch, as the page says. A user with such a variable now gets an error in place of a fetch that bypasses the proxy.
2. Keep ignoring the variable and say so on the page.

**Recommendation.** Option 1. It follows the page, and a direct connection that the user did not ask for is the worse surprise.

- [x] Choose an option.
- [ ] Build option 1 in Blood with a test for an unreadable, an absent and an empty variable.

## Decision of 2026-12-29

The maintainer approved the recommended option for the Blood version alone. Rust stays unchanged. ADR-PORT-APPROVED-DIFFERENCES records it. It is built with mara-19zxmv.
