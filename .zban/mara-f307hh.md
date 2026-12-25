---
title: Keep only the program fixtures that a test reads
status: in-progress
type: task
tags:
  - slop-audit
created_at: 2026-12-25T15:40:56Z
---

Goal: `crates/mara-engine/tests/programs/` holds only what a test reads, and the two `programs` suites keep proving what they prove today.

Context: the audit of commit `11355cbd` found 187 removals in the review probes (`review4/`, `review5/`). Some cases repeat the verdict and message of another case. Others hold recorded Soufflé output that neither loader reads (`crates/mara-engine/tests/programs.rs` and `crates/mara/tests/programs/fixtures.rs`). The maintainer agreed that unread recordings go. Git keeps them, and the commit message names the last commit on `main` that holds them. No Mara item changes. The probes carry no `@mara` marker.

- [ ] Remove the duplicate cases and the unread fields that the audit names
- [ ] Compare the counts of probes, admitted programs and compared relations before and after, and name a kept case for each deleted one
- [ ] Show that the suite still fails when a refused case is admitted

Out of scope: the 10 findings that ask for stronger assertions, and the unread lines of refused cases beyond the findings.
