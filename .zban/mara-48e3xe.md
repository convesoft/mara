---
title: Show no error for the missing dist-tags record of a first release attempt
status: in-progress
type: bug
related:
  - mara-jdhvd3
created_at: 2026-12-23T09:08:37Z
---

Publish of `.github/workflows/release.yml` looks for the artifact `dist-tags-before` of an earlier attempt by name. A first attempt has none, so every successful release shows the error "Artifact not found for name: dist-tags-before", as in [run 51290250313](https://github.com/convesoft/mara/actions/runs/51290250313). `continue-on-error` hides every other download failure too, until the later upload fails on the taken name.

- [ ] A first attempt shows no error, and a rerun still keeps the record of the first attempt
- [ ] A failed download stops the job at that step
