---
title: Update outdated grammar and test query pins with one command
status: done
type: feature
priority: high
discovered_from: mara-bwxcwt
created_at: 2026-12-23T08:02:06Z
closed_at: 2026-12-23T09:17:37Z
---

## Goal

A project takes the grammars and test queries of the installed Mara without looking up a commit, and learns when a pin is outdated.

## Context

`mara code add` keeps an existing pin and does not say that the catalog has a repaired one. The JavaScript and TypeScript queries pinned at `3238eb1` can give a linked test the pass of another test (mara-bwxcwt), and nothing tells a project that it still pins them. The maintainer asked for the command, for all languages when none is named, for a warning of `project validate`, and for a setting that keeps an older pin on purpose.

## Tasks

- [x] `mara code update [<language>]` moves outdated pins to the catalog's, for one language or all, in one write and with the old and new pins in its result
- [x] It never replaces a pin that the installed catalog does not know as an older one, nor one of a given repository
- [x] `project validate` warns with `outdated-pin` at the pin's line
- [x] `keep_pins = true` in a language's table turns off both
- [x] A test fails when the catalog replaces a pin and does not list it as replaced
- [x] Work-counter and scaling tests of the command

## Summary of Changes

- `mara code update [<language>]` replaces outdated grammar and test query pins, for one language or all, in one write after every file is fetched and verified.
- `project validate` warns with `outdated-pin` at each pin that the command would replace.
- `keep_pins = true` in a language's table turns off both.
- The catalog lists the checksums it has replaced, and a test compares that list with the file's history.
- `code add` and `code update` refuse to replace a pin with a comment inside its braces instead of dropping the comment.
- The nightly performance workflow checks out the full history, which the new measurement reads.

Checks: the full local checks, and a run with the shipped catalog and real downloads.

## Decisions made

- A pin is outdated only when the catalog lists its checksum as replaced, so an older Mara never moves a later one's pin back (ADR-CATALOG-LISTS-REPLACED-PINS).
- `keep_pins` holds for the warning and the command alike, also when the language is named.
- Both pins stay when the grammar is of a given repository, because Mara's queries are written for the catalog's grammars.
- The command adds no missing pin and declares no language. That stays with `code add`.
- REQ-ONLY-CODE-ADD-DOWNLOADS is now REQ-ONLY-CODE-COMMANDS-DOWNLOAD and covers both commands.
