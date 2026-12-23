---
title: Index YAML declarations and comment markers
status: done
type: feature
priority: critical
tags:
  - p0
  - yaml
  - indexing
parent: mara-yp4pek
blocked_by:
  - mara-735eer
created_at: 2026-12-22T19:20:44Z
closed_at: 2026-12-23T11:26:39Z
---

Cover `.yml` and `.yaml`. Resolve markers above GitHub Actions job keys and named steps, including steps with a multiline `run` value.

- [x] Add pinned grammar and tags assets to the catalog. Verify the download, checksum, cache and include patterns through `mara code add`.
- [x] Show the marker’s owner through `get` and `relation list` in a disposable project. Distinguish a real YAML comment from `#` in quoted scalars and shell text inside block scalars. Exercise repeated keys in separate documents.
- [x] Check fallback with a missing grammar and document the supported forms in [code links](../docs/code.mara.md).

Implements REQ-ONLY-CODE-COMMANDS-DOWNLOAD and REQ-CODE-MARKER-LINKS.

## Summary of Changes

- `mara code add yaml` pins tree-sitter-yaml 0.7.2 with the query of `queries/yaml/tags.scm` at a8b6a15, the merge of mara-735eer. It includes `**/*.yml` and `**/*.yaml`.
- The [YAML section](../docs/code.mara.md#yaml-files) names the owner of each kind of marker and the limits of the grammar.
- Proof: `cargo nextest run --package mara --run-ignored all -E 'binary(code) and (test(yaml::) or test(the_built_in) or test(adds_each_catalog))'`, which also downloads each catalog grammar from its real host, and `pnpm run checks`. The documented workflow ran in a fresh lean project against the shipped catalog: download, cached second run, owners through `get` and `relation list`, `tests-passed` on a step, a Helm template and the fallback without the grammar.

Mara items: REQ-ONLY-CODE-COMMANDS-DOWNLOAD, REQ-CODE-MARKER-LINKS, ADR-OWN-TAGS-QUERIES.

## Decisions made

- Keys of block mappings and named sequence items are declarations. Entries of flow collections are not, so a marker there belongs to the block key that holds the collection.
- Helm templates are declared as a language of their own without a grammar. A fallback for each file that the grammar reads with errors would make `project validate` fail in every project with a chart.
- The grammar's limit of 32,767 lines is documented. Upstream has no release that lifts it.
