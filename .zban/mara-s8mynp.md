---
title: Skip building mara for the grammars when CI restored them
status: in-progress
type: task
created_at: 2026-12-25T08:50:47Z
---

## Goal

A CI job that restores the pinned grammars from the cache does not build a debug `mara` only to confirm them.

## Context

- `.github/actions/host-prerequisites` restores `~/.cache/mara` under a key made of the pins and the catalog, then always runs `.github/scripts/add-grammars.sh`, which builds `mara` and runs `code add` for both languages.
- Measured on x64 in coverage run 51757108480 (2026-12-25), before the grammar cache reached that workflow: the step took 58 s, of which Chromium was 9 s and the build of `mara` 48 s. `pnpm install` took 2 s in the setup step, so a pnpm cache is not worth it.
- The coverage workflow restores no `target/debug`, so the build is paid in full there, on two architectures after every merge. The hosts job of `checks.yml` restores `target/debug` and pays less.
- Skipping `code add` on a cache hit is sound: every load checks the files against the pin ([code](docs/code.mara.md)), so a damaged copy cannot pass unnoticed. The review found that no test reads the per-user cache, since tests install fixture grammars under their own `HOME`. The reader is `mara project validate`, which every Hosts scope runs, so a damaged copy fails there.
- A damaged entry would stay until the key changes. Entries are saved only after `code add` succeeded, so this needs a fault in the cache service.

## Tasks

- [x] Run `add-grammars.sh` only when the grammars were not restored
- [x] Say so in the action and in the distribution page
- [ ] Confirm on a runner that a job with restored grammars passes its host tests without the step's build, and record the step's duration
