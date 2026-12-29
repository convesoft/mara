---
title: Write requirements for the release and data safety sentences of the cleanup
status: todo
type: task
tags:
  - slop-audit
discovered_from: mara-ep1jnq
created_at: 2026-12-29T13:41:25Z
---

The maintainer decided on 2026-12-29 that these sentences become requirements. The rest of the list in mara-ep1jnq stays page text.

- `docs/distribution.mara.md`: "Existing versions or Git tags stop preparation."
- `docs/distribution.mara.md`: "Publication uses npm Trusted Publishing with provenance, records existing dist-tags"
- `docs/distribution.mara.md`: "Verify both Linux builds, package contents, SHA-256 checksums"
- `docs/authoring/writes.mara.md`: "a failed read or write gives `io-error`"

They are the fixes of pull request 432 (build-ci-01/f6, f7 and f9) and mara-src-15/f1 of 418.

- [ ] Find an accepted item that already states each sentence, and write a requirement only where none does.
- [ ] Put `@mara verifies` on the test of each one. Write the test where none exists, and accept the requirement once it passes.
