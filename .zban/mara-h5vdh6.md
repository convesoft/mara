---
title: Update outdated grammar and test query pins with one command
status: in-progress
type: feature
priority: high
discovered_from: mara-bwxcwt
created_at: 2026-12-23T08:02:06Z
---

## Goal

A project takes the grammars and test queries of the installed Mara without looking up a commit, and learns when a pin is outdated.

## Context

`mara code add` keeps an existing pin and does not say that the catalog has a repaired one. The JavaScript and TypeScript queries pinned at `3238eb1` can give a linked test the pass of another test (mara-bwxcwt), and nothing tells a project that it still pins them. The maintainer asked for the command, for all languages when none is named, for a warning of `project validate`, and for a setting that keeps an older pin on purpose.

## Tasks

- [ ] `mara code update [<language>]` moves outdated pins to the catalog's, for one language or all, in one write and with the old and new pins in its result
- [ ] It never replaces a pin that the installed catalog does not know as an older one, nor one of a given repository
- [ ] `project validate` warns with `outdated-pin` at the pin's line
- [ ] `keep_pins = true` in a language's table turns off both
- [ ] A test fails when the catalog replaces a pin and does not list it as replaced
- [ ] Work-counter and scaling tests of the command
