---
title: Run every JavaScript test with Vitest in TypeScript
status: todo
type: epic
created_at: 2026-12-22T18:11:28Z
---

The maintainer chose one runner and one language for the repository's JavaScript tests: Vitest and TypeScript. The tests run with `node --test` today, and `verify-install.mjs` has a harness of its own. With one runner Mara needs one JavaScript reporter profile, and Mara's own tests are the first real use of it.

Published files in `packages/mara-npm/{bin,lib}` and `packages/mara-browser` stay JavaScript. Vitest does not check types, so `tsc --noEmit` does.

Rejected: `node:test` with TypeScript. It needs no dependency, but Mara would need a second JavaScript reporter profile.
