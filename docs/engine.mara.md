# Engine

If a file is missing from results, check the [project root and include patterns](project.mara.md#project-configuration) first. Then check [ignored files, symbolic links, and nested projects](#project-inputs). For a browser workspace, check which files you [supplied to the worker](hosts.mara.md#browser-workspace).

## Host responsibilities

- The engine is a library over file contents, the `mara-engine` crate: no filesystem, processes, threads, clocks or network. It compiles to WASM for `wasm32-unknown-unknown`.
- Hosts (CLI, daemon, Node library, browser worker) supply contents and own I/O, watching, caching and process management. They also supply the time and the random bytes of each new MID.

## Project inputs

- Inputs are only the files the configuration declares ([Project configuration](project.mara.md#project-configuration)): documents, schema, the configuration itself, programs, code files and grammar assets. `.git` and undeclared files are never read or hashed, except the report file and a converted schema that an earlier run left, which only the conversion of a 0.3.0 project reads ([Conversion mapping](migration.mara.md#conversion-mapping)).
- A document or code file that a `.gitignore` file in the project tree ignores is never an input. Those `.gitignore` files are inputs themselves; Git's global excludes and `.git/info/exclude` are never read.
- The `ignore` crate matches `.gitignore` patterns. Known limitation: unlike Git, it reads `{a,b}` as alternatives, reads `[[:digit:]]` as a set followed by `]` instead of a POSIX class, trims trailing tabs, and keeps a NUL byte in a pattern instead of ending the pattern there.
- The inventory lists the project root and each directory below it in which an include pattern can still match a path, except an entry named `.git` at any depth, a directory that a `.gitignore` file ignores, another project's root ([Project configuration](project.mara.md#project-configuration)) and a symbolic link. The `.gitignore` files of the listed directories are its inputs. A document is a listed `*.mara.md` file that a pattern matches and no `.gitignore` file ignores.
- The inventory follows no symbolic link, not even to stat its target. A link that a pattern matches as a document is `symbolic-link` at the link's path, line 1, and is not read. Any other link is skipped like an undeclared file, so nothing below a linked directory is an input. A directory whose `.mara` is a link is `symbolic-link` at that `.mara`, and nothing below it is an input.
- A directory that cannot be listed or examined for a `.mara`, an input that cannot be read or is not a regular file, and an entry whose name is not UTF-8 where an input could be are `io-error` at that path, line 1. Nothing below such a directory is an input; the rest of the inventory goes on.
- A `.gitignore` that cannot be applied is an error at its path, and nothing in its directory or below is an input: any entry there might be one it ignores. That is one that cannot be read, is not a regular file or is a symbolic link (`symbolic-link`), at line 1; or one the `ignore` crate cannot take (`unsupported-gitignore`, with the crate's reason), at the line that is not UTF-8 or whose pattern it refuses, or at line 1 when it cannot compile the file's patterns together. It is never opened unless it is a regular file, and never applied in part.
- A file is re-read and re-hashed (BLAKE3, computed by the engine, so every host has the same keys) only when its size, mtime, ctime or inode changes, or when the check that last hashed it came less than 2 s after its mtime or ctime. That second case finds an edit made in the same timestamp tick as that check, however late the next check comes. This assumes timestamps advance on the checker's wall clock and a timestamp tick is shorter than 2 s. Known limitation: a write through a writable shared memory mapping that is not yet flushed or unmapped can leave the size, mtime, ctime and inode unchanged until the kernel updates the timestamps, and the change is found only then. Contents that hash as before keep what was derived from them.

## Snapshot freshness

Each request reads one immutable snapshot of the project. A change to an input of a paged result invalidates its cursor. Identical contents can reuse parsed values.

## Requirements

---

<a id="01M7BF6GXHZNABX9R7NKPNGJNM"></a>

### Same inputs, same result on every host

| Type | Requirement |
| --- | --- |
| ID | REQ-SAME-RESULT-ON-EVERY-HOST |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

Given the same file contents, every host returns the same result for an operation it supports.

---

<a id="01M7BF6GXSJVVASJ4C8ZGHM909"></a>

### Unavailable, never partial

| Type | Requirement |
| --- | --- |
| ID | REQ-UNAVAILABLE-NOT-PARTIAL |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

A host that cannot provide a capability, such as grammar-level code links in the browser, reports it as unavailable. It never returns partial results as complete.
