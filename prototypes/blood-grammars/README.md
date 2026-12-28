# Prototype: Mara's grammars in Blood

This branch is not merged. It answers one question of the port to Blood: can a Blood program load Mara's pinned tree-sitter grammars? It can (ADR-PORT-GRAMMARS in `docs/distribution.mara.md` on `main`, epic `mara-2h3wx1`).

- `proto/` is the Blood program. `c.blood` declares the C libraries tree-sitter and Wasmtime, and `main.blood` runs the queries, evaluates their predicates and prints what it finds.
- `refdump/` prints the same from Mara's own Rust code.
- `./build.sh` builds both. It downloads Wasmtime's C library.
- `./compare.sh rust <list>` compares them on the files that a list names, one absolute path a line.

On 2026-12-28 both gave the same output for 13 grammars and 4,581 files.

Do not use it as it is in the port. It has no checksum, no check of a grammar's functions and no way to abandon a grammar that does not answer. A damaged grammar can hang it.
