---
title: Show that a broken data-preserving write fails its linked test
status: in-progress
type: task
discovered_from: mara-kf2tkp
created_at: 2026-12-24T10:21:39Z
---

Goal: evidence that one consequential promise is protected by a test that fails when the behavior breaks, as `govern-verification` asks at adoption.

Context: mara-kf2tkp confirmed that every accepted requirement has a linked check. It did not show that any linked check catches a faulty implementation.

- [ ] Choose an accepted requirement about a write that preserves user data on failure, and trace it from the entry point to the bytes on disk
- [ ] In an isolated copy, remove the guard and confirm that the intended assertion of the linked test fails
- [ ] Restore the guard and confirm both directions: the valid write succeeds and the invalid one is refused with the file unchanged
- [ ] Record the requirement, the faulty control and the results here; file a bug if the linked test stays green
