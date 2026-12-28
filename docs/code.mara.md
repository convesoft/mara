# Code links

## Index code comments

For a first link, use basic indexing. Configure the file's language below and add a comment such as `// @mara verifies REQ-APPROVAL` to the test for the [review requirement](authoring/index.mara.md#link-a-requirement-to-a-goal). Run `mara relation list REQ-APPROVAL` and look for the test file and line.

| Level | Needs | Endpoint |
| --- | --- | --- |
| Basic, every language | Comment prefixes and include patterns configured per language | File and line |
| Grammar | A tree-sitter WASM grammar and a `tags.scm`, its upstream one or [Mara's](#grammar-assets) | File and owning declaration |

Add `[code]` to `.mara/config.toml` for marker syntax version 1. Each language needs [include patterns](project.mara.md#project-configuration) and one or more nonempty `comment_prefixes` without spaces, tabs, or line breaks. The `grammar` pin is optional, as is [`keep_pins`](#update-pins). See [Grammar assets](#grammar-assets).

Without languages, Mara indexes no code. It skips a language with an invalid name, pattern list, or prefix list.

```toml
[code]
format_version = 1

[code.languages.rust]
include = ["src/**/*.rs"]
comment_prefixes = ["//", "///", "*"]
grammar = { version = "0.24.2", checksum = "blake3:f03b54d5fcef88042d4645c2820c4a4bedbd4edaed2e01ad85e67b325c2d7149" }
```

- A file that patterns of two languages match belongs to the first language in the configuration. A document, or a temporary file of a write ([Write procedure](authoring/writes.mara.md#write-procedure)), is never a code file.
- A marker is a comment whose text is the marker, on its own line or after code on the same line, as in 0.3.0: the comment start, then `@mara`, directly or after spaces or tabs, then a relation's forward name and an ID, each after spaces or tabs, and nothing after the ID but spaces, tabs and a carriage return. `@mara` later in a comment's text is no marker. The text of a comment that starts with `/*`, `/**` or `*` ends before the first `*/` on that line, and the text of one that starts with `<!--` before the first `-->`, at both levels.
- At basic level a comment starts at the first of the language's comment prefixes on a line that stands at the line's start or after a space or tab, so `"// @mara …"` holds none. Where several prefixes start there, the longest one is the comment start, so `/// @mara …` is a marker when `///` is a prefix. A prefix that is also an operator, such as `*`, starts a comment after a space too, so `a * b; // @mara …` holds no marker. After a `*/` or `-->` that ends a comment, the next comment on the line counts too. A prefix after a space inside a string literal is read as a comment start; only the grammar level tells strings apart.
- A comment start followed by `@mara` and a space, a tab or the line's end, but not by one forward name that the schema declares and one word of the form of an ID ([Human-readable IDs](identity.mara.md#human-readable-ids)), is `invalid-marker`. A marker whose ID no item has is `unresolved-marker`, and one whose relation does not lead from `code` to the target's type is `disallowed-target` ([Built-in checks](validation.mara.md#built-in-checks)). Each is an error at the marker's path and line, without an item's ID or MID. A `disallowed-target` marker still links.
- Code files are read as bytes, in lines that end at a line feed. A marker is ASCII, so the rest of a file need not be UTF-8.
- At grammar level, declarations are the nodes that `tags.scm` captures as `@definition.*`, each named by the text from the first to the last `@name` capture of its match, with each run of whitespace as one space. Comments are recognized by node kind: `comment`, `line_comment`, `block_comment`, and a `doc_comment` that starts with `//`. A comment starts where its node starts, or on a later line of a block comment at a prefix that is the line's first text; text in a string is never a comment there, so a marker-like string is a marker at basic level only.
- At grammar level, a marker has the same owner as its source line in `get` and `relation list`. Start at the line's first text, even for a trailing marker. A declaration owns the line if it starts there or its parent starts there and the declaration starts on the same line, as in `export function f() {}`. Otherwise the innermost declaration that contains the first text owns the line, or the file if none does.
- If the first text is in a comment or attribute, use the owner of the line where that node starts. When the node starts at that line's first text, skip the run of comments, attributes and whitespace. Apply the same declaration start rule at the next token. If none starts there, a declaration that starts with those attributes owns the line, as an annotated Apex method does. Otherwise, use the innermost declaration that contains the node's start, or the file. A test of a [test query](results.mara.md#test-declarations) that starts with its attributes, as a decorated Python test, is one declaration with the function below them. Attributes are nodes of the kinds `attribute_item`, `inner_attribute_item`, `decorator`, `annotation`, `marker_annotation` and `attribute_list`.
- At grammar level, a declaration ends before the blank space and comments at its end, except comments that share a line with its text or are indented deeper than it. YAML's grammar, for example, puts the comment above the next key inside the key before it.
- A marker names one relation and one ID, never a MID. Several items take several markers. Each marker is one code link; one whose ID several items have links to each of them.
- A code location is addressed as `<path>:<line>`, like a narrative unit ([Narrative units](retrieval.mara.md#narrative-units)). Its line is the marker's line at basic level, and at grammar level the owning declaration's first line, or 1 for the file. `relation list` adds the declaration name at grammar level. A code link's source is the marker's path and line.
- `get` and `relation list` of `<path>:<line>` name that line at basic level and its owner at grammar level. `<path>` names the whole file.
- `get` of a code location returns the owning declaration, from its first line to its last, or the whole file that owns it, at grammar level, and the file from that line at basic level.

## Operations that read code

An operation reads code only when its result holds something from code.

| Operation | Reads code |
| --- | --- |
| `relation list` | Yes: it returns code links |
| `item rename`, `item delete` | Yes: markers name the ID |
| `project validate` | Yes: it reports a marker whose ID does not resolve or whose relation the schema does not allow for code, and gives code links to invariants |
| `query` operations | Only when the program uses code links |
| `item validate` | Only when an invariant's program uses code links |
| `get` of a code location | That file |
| Every other operation, `search` included | No |

- Mara reuses successful scans of [unchanged files](engine.mara.md#project-inputs). After a file exceeds its parse budget or traps, the next request that needs it retries the grammar. A [dropped grammar](#grammar-assets) stays unavailable for the life of the process. `get` of a code location reads only that code file, and scans it when its language has a grammar. It reads no document or program and builds no snapshot. When a code include pattern matches the path and the path is no document or program, it lists the project root and each directory above the path and reads their `.gitignore` files, which tell whether the path is a code file as the inventory would; it lists no other directory and reads no other `.gitignore`. Its diagnostics are those of these directories, their `.gitignore` files, the path and the scan, never the documents' or another directory's. A document's path, a line in a document, and a path that no code include pattern matches are read as `get` of an item is: nothing is listed, watched or read for code alone, and no diagnostic of code is reported. A path that a code include pattern matches and that is no code file, a directory included, is read as a document after that check; such a path is neither a document nor an ID, so that `get` fails as not found, and its failure carries the diagnostics of the check after its own: a `.gitignore`, directory or path on the way that hides it says why. Decided by the orchestrator on 2026-11-21 (mara-h4z424).
- A project that configures no code language never reads code.
- Mara [excludes rule programs](#01M7BF6GSKJFB28V4HFVSED44G) from code indexing even when a code include pattern matches them.
- A program uses code links when a clause of it, or of a file it includes other than `mara.dl`, names the relation `code_link`, `test_declaration`, `test_occurrence` or `test_module` of [Fact bridge](rules/index.mara.md#fact-bridge) unqualified, or when an entry of its run consumes one.
- An operation that reads code only for such a program lists the code files with the documents, and reads and scans them after it has admitted the program and checked the request's inputs. Its result then reports the diagnostics of reading code, as `project validate` does: `unavailable-grammar`, each file that fell back, and each problem that leaves code incomplete. In `item validate` they are the item's problems, with their severity, so an error makes the item invalid; an `item validate` that reads no code reports none of them. A run of a program that does not use code links gets empty `code_link`, `test_declaration`, `test_occurrence` and `test_module` relations and no `source_complete("code")`, and no code file is read for it.
- Without a pin, the basic scan supplies [program facts](rules/index.mara.md#fact-bridge). If a pinned grammar fails, `get` and `relation list` still show the basic scan with a diagnostic. Programs keep links from the files that succeeded, including other files of the same language after a single-file timeout.
- Mara supplies `source_complete("code")` when it scans every declared file at its configured level. A failed pin with no matching files, an empty code inventory and marker diagnostics do not make code incomplete.
- A code file that is an `io-error`, or a directory or `.gitignore` that cannot be read or applied where a code file could be, leaves code incomplete. `item rename` and `item delete` fail with `io-error` at such a place before they write anything, since a marker there could name the ID. `item delete` counts every marker that names one of the item's IDs, its relation declared or not and its target allowed or not.
- `item rename` rewrites each marker that names the old ID, its relation declared or not, by replacing only the bytes of that ID, at the offsets the scan found. Before the write procedure ([Write procedure](authoring/writes.mara.md#write-procedure)), it checks that those bytes are the old ID and that the new ID has the form of an ID, so each line stays a marker of its relation, naming the new ID; a failed check is `unreadable-edit` and nothing is written. A code file is not scanned again: unlike a document, it is not read back.

## Grammar assets

- `mara code add <language>` fetches the grammar's `.wasm` and `tags.scm` from the built-in catalog, from the repository of the language's stored pin, or, with `--repository <url> --version <version>`, from a given repository.
- It also fetches and pins Mara's [test query](results.mara.md#test-declarations) for the language, stored beside the grammars in `mara/tests/<language>/<commit>/<checksum>/tests.scm`. Its pin is `tests = { commit = "…", checksum = "blake3:…" }`, the BLAKE3 hash of the file, and needs a `grammar` pin. The checks, fetch rules and errors of this section hold for it too.
- It verifies a checksum, stores the files in a per-user cache, and pins version and checksum in the project configuration.
- A catalog entry carries the language, the release's version, the URL of its `.wasm` release file, the URLs of its tags queries, whose contents joined with a line feed are its `tags.scm`, the checksum of the two files, the extensions of the language's files and its comment prefixes. A language that `[code.languages]` does not declare is declared from its entry, with `include = ["**/*.<extension>", …]`, before the pin; without an entry it is `unknown-grammar`, also with a repository.
- For a grammar whose release has no tags query, or [an incomplete one](#01MAH8BZ6TB6WZTH8ZVZQC52G8), Mara has its own, `queries/<language>/tags.scm` in its repository. A catalog entry names it at a commit of `main`.
- The built-in catalog holds [these languages](#built-in-languages). TypeScript's tags queries are its own and JavaScript's, as its `tree-sitter.json` lists them. Each `.wasm` URL is the grammar's tree-sitter GitHub release asset, and each `tags.scm` URL is `raw.githubusercontent.com` at the release's tag, or at a commit of Mara for a query of its own. [Apex](#apex-files) has no release on GitHub, so its `.wasm` URL names a commit. So do those of [Blood](#blood-files) and [Lean 4](#lean-4-files), whose modules Mara builds.
- A given repository serves `<url>/<language>/<version>/grammar.wasm` and `tags.scm`, the layout of the cache without the checksum. It is trusted on first use: `code add` pins the checksum of what it fetched, and the repository with it. Every later fetch and every load checks the files against the pin: a fetch that does not match fails with `checksum-mismatch` and leaves the cache and the configuration unchanged; a load is `unavailable-grammar`.
- Two repositories are the same when they have the same form, which is what the pin holds and what `code add` compares and fetches from: the scheme and the host in lowercase, a final root `.` of the host dropped, an IPv6 address in its shortest form, the scheme's default port left out, and every `/` at the end removed; the rest of the path counts as written.
- With a pin and without `--repository`, `code add <language>` fetches the pinned release from the pin's repository, or from the catalog when its entry has that version and checksum, else fails with `unknown-grammar`. A repository and version that the pin holds are checked against it; others are trusted on first use and replace the pin. Files already in the cache with the expected checksum are not fetched again.
- A repository, and a URL of the catalog, is an `https://` URL, or an `http://` URL whose host is a loopback address, an IPv4 address in `127.0.0.0/8` or `[::1]`; a name such as `localhost` is none. Its host is a name of letters, digits, `-` and `.`, or an IP address, a port is 1 to 65535 in at most 5 digits, and it has no credentials, query, fragment, backslash or space. Anything else is rejected with `invalid-argument` before a connection, and in a pin is `invalid-value`. Before connecting, the host gives the URL to the HTTP client's own parser and refuses it with `fetch-failed` when that reads another scheme, host or port.
- An `https://` fetch verifies the certificate against the WebPKI roots and follows at most 5 redirects, each to an `https://` URL, which may carry a query, as release hosts' signed URLs do; a loopback fetch follows no redirect ([ADR-UREQ-RUSTLS-FETCH](#01M7YXNWW8XPC1B1QTQKQGMS8N)). A file over 64 MiB, a connection not open within 30 s of resolving its host, a file not fetched within 300 s, resolving included, a status other than 2xx, and a `.wasm` file that wasmtime does not validate as a WebAssembly module are `fetch-failed`. The module is validated, never compiled or run, by `code add`.
- Proxies: the first of `ALL_PROXY`, `HTTPS_PROXY` and `HTTP_PROXY`, each in capitals or lowercase, that is set and not empty names the proxy, unless `NO_PROXY` exempts the host. An `https://` fetch goes through an `http://` or `https://` proxy so named; a loopback fetch uses none. When any of these variables names a proxy that the client cannot read or of a SOCKS scheme, every fetch fails with `fetch-failed` naming the variable and the scheme before any connection, whatever `NO_PROXY` says, since a redirect could lead to a host it does not exempt.
- Every check of the configuration comes before a connection: a configuration with an error is refused with `invalid-project`, and one whose language or pin is not written as a table it can edit in place, whose pin to replace holds a comment inside its braces, or that would not read back as the new pin with every other setting unchanged, with `unreadable-edit`. Nothing is written before the checksum is checked. Each file goes to a temporary name in its cache directory, then is renamed. The configuration is written last, through [Write procedure](authoring/writes.mara.md#write-procedure), and only when the pin changes: the pin's inline table replaced, or a `grammar` line added after the language's last key. A refusal after the files are cached, such as `changed-file` or `io-error` at that write, leaves the project's files as they were; the cache keeps the verified files, being addressed by checksum, and the message names their directory.
- The client runs `code add` itself, in direct mode: no daemon and no MCP tool serves it. It reads the configuration and no document or code file. The result is `language`, `version`, `checksum`, `repository` (null for the catalog), `tests` (null, or the test query's `commit`, `checksum` and `fetched`), `fetched` and `pinned`, each false when the files were cached or the pins unchanged.
- A grammar runs as WebAssembly in tree-sitter's WASM store inside Mara's process: it reaches no file, network or native code, and `tags.scm` is a query, not code. The store gives a module only a subset of the C library, the lexer's callbacks and a few builtins, among them `tree_sitter_debug_message`, which prints to standard output.
- Grammar ABI compatibility is checked on load: a grammar whose ABI version lies outside the range of the tree-sitter runtime cannot be loaded. Before that, Mara checks that the module exports the function that returns the grammar, `tree_sitter_<name>`, as one without parameters that returns an `i32`, and each initializer it exports as a function without parameters or results; tree-sitter's store ends the process on another signature. Known limitation: a module that passes and still fails another assertion of the store, such as a language whose tables name functions the module lacks, ends the process.
- The pin is `grammar = { version = "…", checksum = "blake3:…" }`, with `repository = "…"` for a given repository, in the language's table ([Index code comments](#index-code-comments)). The version is letters, digits, `.`, `-`, `_` and `+`, not starting with `.`. The checksum is the BLAKE3 hash of the BLAKE3 hashes of the `.wasm` and of `tags.scm`, in that order, as 64 lowercase hexadecimal digits. A repository is as `--repository` takes it. An invalid pin is `invalid-value`, and its language is read at the basic level.
- The per-user cache is `$XDG_CACHE_HOME/mara/grammars` when that is absolute, else `~/.cache/mara/grammars`, and `~/Library/Caches/mara/grammars` on macOS. A pinned grammar's files are `<language>/<version>/<checksum>/grammar.wasm` and `tags.scm` there, the checksum in hexadecimal. Mara loads the grammar that the module exports as `tree_sitter_<language>`, with `-` read as `_`, else the only one it exports. So a language named `shell` can pin tree-sitter-bash. A daemon finds the cache from its own environment, that of the client that started it.
- A process loads a grammar once, for every request and project it serves, and again only when its files' stats change; each request that reads its language's code checks those stats. A request that scans every code file, such as `project validate`, loads each pinned grammar, also one whose language has no file, so that it reports every grammar it cannot use. The grammar's files are no project input that the work counters count ([Measure work and scaling](performance.mara.md#measure-work-and-scaling)).
- A grammar that is not in the cache, does not match its pin or cannot be loaded is `unavailable-grammar`, an error at the configuration line that pins it naming `mara code add`; that language's files are scanned at the basic level. No operation but `code add` and `code update` fetches it.
- A grammar runs on a thread of its own with at most 128 MiB of linear memory, tree-sitter's limit for the module and not for the process, and 1 s plus 1 s per 256 KiB of a file to parse it and run its tags query. Finding the markers and their owners from what it found runs after that time, in work linear in the file. A trap, or the end of that time, leaves the file at the basic level, with `unavailable-grammar` at the pin's line naming the language and the file. A grammar that does not answer within twice that time and 1 s more, as when it loops inside one call, is no longer used in that process and its thread is left running. Every file of its language in that request, those scanned before too, is then read at the basic level, with one `unavailable-grammar`, and later requests of that process neither load that grammar nor wait for it ([ADR-GRAMMAR-WATCHDOG-THREAD](#01M7K2QH6DMGBZ1S9SPKJC296V)).
- A grammar loads on its thread too, within 10 s, counted from the start of that thread to the end of compiling its module and its tags query; reading, hashing and checking its files before that are not counted. One that does not load in that time is dropped for the process the same way, its thread left running: that request reports `unavailable-grammar`, and later requests of that process neither load it nor wait for it.
- A load holds up only the requests that need that grammar: a request for another grammar, of any project, is served meanwhile, and one for the same grammar waits for that load and starts no other. A load that fails for another reason than its time gives that failure to the requests that waited for it, and a later request tries it again, since its files may have been repaired.

### Built-in languages

| Language | Version | Extensions | Comment prefixes |
| --- | --- | --- | --- |
| [`apex`](#apex-files) | 3.0.2 | `cls`, `trigger`, `apex` | `//`, `*` |
| [`blood`](#blood-files) | 0.0.24 | `blood` | `//`, `///` |
| [`go`](#go-files) | 0.25.0 | `go` | `//` |
| [`html`](#html-files) | 0.23.2 | `html` | `<!--` |
| `javascript` | 0.25.0 | `js`, `mjs`, `cjs`, `jsx` | `//`, `*` |
| [`lean`](#lean-4-files) | 0.1.0-f5ff94e | `lean` | `--` |
| [`postgres`](#sql-and-postgresql) | 19.0.0 | `sql` | `--`, `*` |
| `python` | 0.25.0 | `py` | `#` |
| `rust` | 0.24.2 | `rs` | `//`, `///` |
| [`css`](#css-files) | 0.25.0 | `css` | `/*`, `/**`, `*` |
| [`shell`](#shell-scripts) | 0.25.1 | `sh`, `bash`, `bats` | `#` |
| `typescript` | 0.23.2 | `ts`, `mts`, `cts` | `//`, `*` |
| [`yaml`](#yaml-files) | 0.7.2 | `yml`, `yaml` | `#` |

### Add a built-in language

The catalog entry names Mara's own queries at a commit of `main`, so merge the queries before the entry.

1. Write the queries in `queries/<language>/`: `tags.scm` if the grammar's release has none or lacks declarations, and `tests.scm` if Mara finds the language's [tests](results.mara.md#test-declarations).
2. Put the grammar's module and `LICENSE` in `crates/mara/tests/fixtures/grammars/<language>/`, with the release's `tags.scm` if Mara uses it. Add a row to `GRAMMARS` in `crates/mara/tests/support/grammars.rs`. For a grammar that publishes no module, add its commit to `scripts/build-grammar.sh`.
3. Add the entry to `crates/mara/src/cli/code/catalog.toml`. Add the language to the [table above](#built-in-languages).
4. Add a row to `CASES` in `crates/mara/tests/code/languages.rs`. It holds the include patterns and comment prefixes that `code add` declares, and a file with one declaration, two markers and marker-like text in strings.

The tests of `languages.rs` fail for a language of the catalog without a row. For each row they check four cases:

- the block that `code add <language>` writes to the configuration
- the declaration that owns each marker
- the text that `get` returns for the declaration
- one `unavailable-grammar` and links by line when the grammar is missing, and the refusal of `item rename`

Test what only this language has in `crates/mara/tests/code/<language>.rs`. The helpers in `declarations.rs` beside it check a test query.

## Apex files

`mara code add apex` indexes `**/*.cls`, `**/*.trigger` and `**/*.apex` with [tree-sitter-sfapex](https://github.com/aheber/tree-sitter-sfapex).

```java
// @mara implements REQ-LOGIN
@AuraEnabled
public static void login(String name) {}
```

| Marker above or inside | Owner |
| --- | --- |
| A class, interface, enum, method, constructor or trigger, also above or between its annotations | That declaration |
| A property, a field, a `static` block or an enum constant | The type around it |
| A statement | The method or trigger around it, or the file in an anonymous script |

- Overloads share a name and differ by line. `get` shows their parameters.
- To link a whole anonymous script, put the marker above its first statement.
- In a `/* … */` comment, start the marker's line with `*`. `/* @mara … */` on one line is no marker.

## Blood files

`mara code add blood` indexes `**/*.blood` with the [grammar of Blood 0.0.24](#01MAT8H4B6EN04Y2RP8PXNRWZX). Put a marker in a `//` comment above a declaration or inside it:

```rust
// @mara implements REQ-LOGIN
/// Checks a password.
@inline
pub fn User.check(input: str) -> bool { input != "" }
```

| Marker above | Owner |
| --- | --- |
| A `fn`, `struct`, `enum`, `trait`, `type`, `const`, `service`, `layer` or `bundle` | That declaration, by its name as source writes it, such as `User.check` |
| An `impl` | That implementation, by its header, such as `Show for User` |
| A `fn` or `const` in a trait, an implementation, a service or a layer | That function or constant |
| A `test` or `prop` | That [test](results.mara.md#test-declarations), by its title |
| A `namespace` | The namespace, which owns only its own line |
| A field, a variant or a `let` of a layer | The declaration around it |

- Documentation and attributes can stand between the marker and its declaration. A marker between two attributes belongs to the declaration too.
- A `///` line can hold a marker, as `/// @mara implements REQ-LOGIN`, with the same owner. Prefer `//`, because `///` text is documentation.
- A declaration starts at its first attribute, so `get` gives that line. It leaves out the documentation above.
- A declaration's name leaves out the namespace.
- Marker-like text in a plain, raw or block string is no marker.
- Blood changes its syntax between releases. Where the grammar does not know a form, it can miss a declaration near it. Check a new marker with `relation list`.

## Go files

`mara code add go` indexes `**/*.go`, tests in `_test.go` files included, with tree-sitter-go.

| Marker above | Owner |
| --- | --- |
| A function or method | That function or method |
| `type Name …`, or a type inside `type ( … )` | That type |
| A struct field or an interface method | The type that holds it |
| The package clause | The file |
| A type alias, a constant, a variable or `type (` | The function around it, or the file |

- Methods of the same name have the same declaration name. Their lines tell them apart, and `get` shows the receiver.
- A `//` in a raw string starts no comment.

## Lean 4 files

`mara code add lean` indexes `**/*.lean` with [tree-sitter-lean-lazy](#01MAHC4WX02PQ3D76R1FYHSPGX). Put a marker in a `--` comment above a declaration or inside it:

```lean
-- @mara implements REQ-LOGIN
/-- Checks a password. -/
@[simp]
def check (input : String) : Bool :=
  input != ""
```

| Marker above | Owner |
| --- | --- |
| A `def`, `abbrev`, `theorem`, `lemma`, `opaque`, `axiom`, `structure`, `class` or `inductive` | That declaration, by its name as source writes it |
| An `instance` or `example` | That declaration. One without a name is called `instance` or `example` |
| One or two commands with `in` before a declaration, such as `open Nat in` | The declaration after them. With more commands, put the marker directly above the declaration |
| A `namespace` | The namespace, which owns only its own line |
| A field, a constructor or a `where` function | The declaration around it |
| A `section`, a `mutual` or another command, such as `#eval` | The file |

- A declaration's name leaves out the namespace. The path and line tell two of one name apart.
- A declaration starts at its documentation comment or attribute, so `get` gives that line.
- Mara reads no marker in a documentation comment, `/-- … -/` or `/-! … -/`. In another block comment, start a line with `--` before the marker.
- A theorem is no [test](results.mara.md#test-declarations). Its `verifies` marker cannot make `tests-passed` pass.
- Macros and notation of a project can keep the grammar from finding a declaration near them. Check a new marker with `relation list`.
- [Match LSpec results](results.mara.md#match-lspec-cases-to-linked-tests) to the tests that markers link.

## Shell scripts

`mara code add shell` indexes Bash and POSIX sh with tree-sitter-bash. An existing `[code.languages.shell]` table keeps its patterns and gets the pin. A new one includes `**/*.sh`, `**/*.bash` and `**/*.bats`. Add a pattern for each script without an extension:

```toml
[code.languages.shell]
include = ["scripts/**/*.sh", "bin/release"]
comment_prefixes = ["#"]
```

- The declarations are functions, written as `name() { …; }`, `function name { …; }` or `function name() { …; }`. A marker above an assignment, an alias or a command belongs to the function around it, or to the file.
- To link a whole script, such as a smoke check, put the marker near the top, with a command such as `set -eu` between it and the first function. A marker with only comments and blank lines before a function belongs to that function.
- A `#` in a string or a here-document starts no comment, but one inside `$(…)` does.
- [Match Bats results](results.mara.md#match-bats-cases-to-linked-tests) to the tests that markers link.

## CSS files

`mara code add css` indexes `**/*.css` with tree-sitter-css. Put the marker in a comment above the rule or at-rule:

```css
/* @mara implements REQ-APPROVAL */
.approve,
.approve:hover {
  color: green;
}
```

At grammar level the declarations are the rules and the at-rules. A rule has the name of its whole selector list, here `.approve, .approve:hover`. An at-rule has the name of its keyword, as `@media` or `@layer`, and its line tells two of them apart.

| Marker | Owner |
| --- | --- |
| Above a rule or an at-rule, also a nested one | That rule or at-rule |
| Above a property, or at the end of a block | The innermost rule or at-rule around it |
| In `@keyframes`, also above `50%` | `@keyframes` |
| After code on the same line | The rule or at-rule that starts at the line's first text, else the innermost one around that text |
| Outside every rule, with none after it | The file |

- In a comment of several lines, start the marker's line with `*`. A line without it holds no marker.
- `//` starts no comment in CSS.
- At grammar level, text in a string is no marker. At basic level it is one when `/*` starts the line or follows a space or tab.
- The grammar cannot read a media range with two comparisons, as `@media (20em <= width <= 40em)`. A marker above it belongs to the rule around it, or to the file. The rules inside keep their markers.

## HTML files

`mara code add html` indexes `**/*.html` with tree-sitter-html. Put the marker in a comment above the element:

```html
<!-- @mara implements REQ-APPROVAL -->
<form action="/approve">…</form>
```

At grammar level every element is a declaration with the [name of its tag](#01MAHAAB8Y554CN0JQNNJ41YY5), here `form`. That includes void, `script` and `style` elements.

| Marker | Owner |
| --- | --- |
| Above an element, also with other comments between | That element. Siblings with the same tag differ by their line |
| After an element on the same line | The element that starts at the line's first text |
| Above text | The innermost element around the comment |
| Outside every element, with none after it | The file |

- Write the marker on the line where `<!--` stands. A later line of the comment holds none.
- At grammar level, text in an attribute value, a script or a style is no marker. At basic level it is one when `<!--` starts the line or follows a space or tab.
- Known limitation: tree-sitter-html reads an attribute value that starts with `<!--` as a comment up to the next `-->`. If the value lacks its own `-->`, the markers up to that point are missed.

## YAML files

`mara code add yaml` indexes `**/*.yml` and `**/*.yaml` with tree-sitter-yaml. Put a marker above a job or a named step:

```yaml
jobs:
  # @mara enforces REQ-CHECKED-MERGE
  checks:
    steps:
      # @mara enforces REQ-NO-WARNINGS
      - name: Lint
        run: |
          cargo clippy -- --deny warnings
```

| Marker above | Owner |
| --- | --- |
| A key of a block mapping, such as a job or `metadata` | That key, with everything below it |
| A sequence item whose mapping has a `name`, such as a named step | That item, by its `name`, wherever the `name` stands in it |
| Any other sequence item | The key that holds the sequence, such as `steps`. Give the step a `name` to link it |
| An entry in a flow collection, `{…}` or `[…]` | The block key that holds the collection |

- A `#` in a quoted scalar or a block scalar, such as a multiline `run`, starts no comment.
- A quoted key or `name` keeps its quotes, as `"on"`. A `name` written as a block scalar names no item.
- The same key in another document of the file is another declaration. Their lines tell them apart.
- A job or step is no [test](results.mara.md#test-declarations). Its `verifies` marker cannot make `tests-passed` pass.
- The grammar reads the first 32,767 lines of a file. Mara finds no marker after them and reports nothing.
- Helm templates are not YAML until Helm renders them. A `{{ … }}` can hide the markers of the whole file, without a diagnostic. Declare the templates as a language without a grammar, before `yaml`, because the first language that matches a file gets it:

```toml
[code.languages.helm]
include = ["charts/*/templates/**/*.yaml"]
comment_prefixes = ["#"]
```

## SQL and PostgreSQL

`mara code add postgres` indexes `**/*.sql` as PostgreSQL. For another database, declare a language without a `grammar` pin, with `comment_prefixes = ["--"]`.

```sql
-- @mara implements REQ-INVOICE-TOTAL
CREATE FUNCTION billing.total(invoice bigint) RETURNS numeric LANGUAGE sql AS $$ … $$;
```

`relation list REQ-INVOICE-TOTAL` names `billing.total` and its line. A name keeps its schema and quotes as written. Overloads share a name and differ by line.

| Marker above or inside | Owner |
| --- | --- |
| A `CREATE` statement that names what it creates | The statement |
| `ALTER TABLE` that changes columns, constraints or settings | The statement, under the table's name |
| Any other statement, such as `ALTER TABLE … RENAME`, `CREATE INDEX` without a name, `INSERT`, `GRANT`, `COMMENT ON` or `DO` | The file |

- A quoted function body, such as `$$ … $$`, is a string, so a comment in it is no marker. Put the marker above `CREATE FUNCTION`. A `BEGIN ATOMIC` body is SQL, and its comments can hold markers.
- Text that is not PostgreSQL's SQL can hide what follows it. A template such as `{{ schema }}.users` leaves its statement without an owner. A single quote in the data after `COPY … FROM stdin` or in a `psql` command such as `\echo it's` starts a string, which hides the markers up to the next quote. Keep markers out of such files. `relation list` shows whether Mara found one.
- With Mara's test query, a pgTAP assertion owns its markers too. [Match pgTAP results](results.mara.md#match-pgtap-cases-to-linked-tests) to the tests that markers link.

## Update pins

`mara code add` keeps an existing pin. After you update Mara, move the pins that its catalog has replaced:

```sh
mara code update              # every language
mara code update typescript   # one
```

- A pin is outdated when the installed Mara's catalog lists its checksum as replaced. `project validate` then warns with `outdated-pin` at the pin's line. A warning leaves the project valid.
- The command replaces only outdated pins. It adds no missing pin and declares no language: use `code add`.
- To keep an older pin on purpose, set `keep_pins = true` in the language's table. Then neither the warning nor `code update` concerns its pins, also when you name the language. `code add` still does what you ask.

```toml
[code.languages.typescript]
keep_pins = true
```

- The JSON result is `format_version` (1), `languages` and `pinned`, false when nothing changed. A language holds `language`, `state`, `grammar` and `tests`. The last two are null, or `old`, `new` and `fetched` for a pin that moved.

| `state` | The language's pins |
| --- | --- |
| `updated` | At least one was outdated and is now the catalog's |
| `current` | Are the catalog's |
| `kept` | Stay because of `keep_pins` |
| `repository` | Stay, the test query too, because the grammar is of a given repository |
| `unknown` | Stay because the catalog does not know the grammar or the test query. A later Mara or `--tests` can have set them |
| `unpinned` | There is no grammar pin |

- A language that the configuration does not declare is `unknown-grammar`.
- The fetches, checks, cache and errors are those of [`code add`](#grammar-assets). The client runs the command itself, and it is no MCP tool.

## Requirements

---

<a id="01M7BF6GPD85NN3TCFJE7RCKWB"></a>

### Link code to items with comment markers

| Type | Requirement |
| --- | --- |
| ID | REQ-CODE-MARKER-LINKS |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

A comment `@mara <relation> <ID>` in a code file creates an edge from that code location to the item, and `relation list` shows it from both ends. Code endpoints are recomputed on every scan and never written into documents.

If any code file falls back from its pinned grammar to [basic indexing](#index-code-comments), `item rename` and `item delete` refuse with `unavailable-grammar` before using any markers, even when the scan finds none.

Programs receive links only from files scanned at their configured level. A fallback leaves the code source incomplete even when the file has no markers.

---

<a id="01M7BF6GPR0B36WAK7ESQH41WM"></a>

### Only `mara code add` and `mara code update` download

| Type | Requirement |
| --- | --- |
| ID | REQ-ONLY-CODE-COMMANDS-DOWNLOAD |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

No operation other than `mara code add` and `mara code update` connects to another machine. With a grammar missing, scanning falls back to the basic level and reports a diagnostic.

---

<a id="01MAGYYHF8ZAPQEFN01733HWWC"></a>

### Update outdated pins only

| Type | Requirement |
| --- | --- |
| ID | REQ-UPDATE-OUTDATED-PINS |
| Status | Accepted |
| Enforcement | Behavioral |
| Contributes to | [GOAL-ONE-SOURCE](product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

`mara code update [<language>]` replaces each pin that the installed catalog lists as replaced with the catalog's, for one language or all. It leaves both pins of a language whose grammar the catalog does not know or that names a repository. It changes no other pin or setting, and none at all when a file cannot be fetched or verified.

---

<a id="01MAGYYHK7MJP0XTC7GSYMWP4D"></a>

### Warn about an outdated pin

| Type | Requirement |
| --- | --- |
| ID | REQ-WARN-OUTDATED-PIN |
| Status | Accepted |
| Enforcement | Behavioral |
| Derives from | [REQ-UPDATE-OUTDATED-PINS](#01MAGYYHF8ZAPQEFN01733HWWC) |

`project validate` gives the warning `outdated-pin` at each pin that `mara code update` would replace, and no such warning for a language with `keep_pins = true`.

---

## Decisions

---

<a id="01M7JN6VK2WTSD2XWXCTY38KYY"></a>

### Trust a given grammar repository on first use

| Type | Decision |
| --- | --- |
| ID | ADR-GRAMMAR-TRUST-ON-FIRST-USE |
| Status | Accepted |
| Justifies | [REQ-ONLY-CODE-COMMANDS-DOWNLOAD](#01M7BF6GPR0B36WAK7ESQH41WM) |

- Pin the checksum on first use of a custom grammar repository. Verify every later download and cached copy.
- An unpinned cache permits silent changes. A checksum copied from the same server gives no independent assurance.

---

<a id="01M7K2QH6DMGBZ1S9SPKJC296V"></a>

### Bound a grammar's time with a thread the request can leave

| Type | Decision |
| --- | --- |
| ID | ADR-GRAMMAR-WATCHDOG-THREAD |
| Status | Accepted |
| Justifies | [REQ-CODE-MARKER-LINKS](#01M7BF6GPD85NN3TCFJE7RCKWB) |

- Run each grammar on a dedicated thread with a deadline. Drop a stalled grammar for the life of the process.
- Progress callbacks cannot stop all stalls. Retrying a stalled load can leave another thread behind.

---

<a id="01M7BF6GSKJFB28V4HFVSED44G"></a>

### Link code through comment markers, not SCIP

| Type | Decision |
| --- | --- |
| ID | ADR-COMMENT-MARKERS-NOT-SCIP |
| Status | Accepted |
| Justifies | [REQ-CODE-MARKER-LINKS](#01M7BF6GPD85NN3TCFJE7RCKWB) |

- **Decision** `@mara` comment markers, located by file and line or by a tree-sitter declaration.
- **Rejected** SCIP indexers. `rust-analyzer scip` cost 14–20 s and about 3.3 GB on every read.
- **Rejected** Indexing [declared rule programs](rules/index.mara.md#programs-and-their-consumers) for markers. `project init` copies template rules into each project. A marker that names a Mara requirement could become an unresolved link or point to an unrelated local item with the same ID.

---

<a id="01MAHAAB8Y554CN0JQNNJ41YY5"></a>

### Name an HTML element by its tag

| Type | Decision |
| --- | --- |
| ID | ADR-NAME-ELEMENTS-BY-TAG |
| Status | Accepted |
| Justifies | [REQ-CODE-MARKER-LINKS](#01M7BF6GPD85NN3TCFJE7RCKWB) |

- **Decision** Every element is a declaration with the name of its tag. Its line tells siblings with the same tag apart.
- **Rejected** The `id` attribute as the name. Most elements have none, and templates compute many.
- **Rejected** Only elements with an `id` as declarations. A marker above any other element would then belong to an element around it.

---

<a id="01M7YXNWW8XPC1B1QTQKQGMS8N"></a>

### Fetch grammars through `ureq` with rustls

| Type | Decision |
| --- | --- |
| ID | ADR-UREQ-RUSTLS-FETCH |
| Status | Accepted |
| Justifies | [REQ-ONLY-CODE-COMMANDS-DOWNLOAD](#01M7BF6GPR0B36WAK7ESQH41WM) |

- Use blocking `ureq` with Rustls for the grammar downloads.
- A second async runtime adds dependencies. A native TLS library adds a platform build requirement.

---

<a id="01MAGYYHQ73FY0QWKJN67SNYTH"></a>

### List replaced pins in the catalog

| Type | Decision |
| --- | --- |
| ID | ADR-CATALOG-LISTS-REPLACED-PINS |
| Status | Accepted |
| Enforcement | Structural |
| Justifies | [REQ-UPDATE-OUTDATED-PINS](#01MAGYYHF8ZAPQEFN01733HWWC) |

- **Decision** The catalog lists the checksums that earlier catalogs gave. Only these are outdated. An older Mara then neither warns about the pins of a later one nor brings a repaired fault back.
- **Decision** `keep_pins` holds for a language, for the warning and for the command alike. One rule is easier to rely on than a command that overrides the setting when the language is named.
- **Decision** A replaced test query beside a grammar of a given repository stays, because Mara's queries are written for the catalog's grammars. `code add` likewise pins no query for such a grammar on its own.
- **Rejected** Calling every other pin outdated. A commit hash does not tell which of two pins is older.
- **Rejected** A severity setting for the warning. A project would lose the warning for all languages to keep one pin.
- **Rejected** Updating in `code add`. A second machine that only needs the pinned files would change the project.

---

<a id="01MAH8BZ6TB6WZTH8ZVZQC52G8"></a>

### Keep tags queries for grammars without one

| Type | Decision |
| --- | --- |
| ID | ADR-OWN-TAGS-QUERIES |
| Status | Accepted |
| Justifies | [REQ-CODE-MARKER-LINKS](#01M7BF6GPD85NN3TCFJE7RCKWB) |

- **Decision** For a grammar whose release has no `tags.scm`, or one that leaves out declarations, as Apex's leaves out triggers and constructors, keep one in `queries/<language>/` and name it in the catalog at a merged commit. Git keeps that file unchanged, so the pin's checksum holds after a later fix.
- **Rejected** The tags queries of editors and other tools. Helix's Bash query has no `@name` capture and Aider's puts the name in another capture, so neither gives Mara a declaration.
- **Rejected** A query inside the binary. The catalog would need a second kind of source beside its URLs.

---

<a id="01MAHAM0FRCT7WEV5Q4SJJYK18"></a>

### Read SQL with a grammar generated from PostgreSQL

| Type | Decision |
| --- | --- |
| ID | ADR-POSTGRES-GRAMMAR |
| Status | Accepted |
| Justifies | [REQ-CODE-MARKER-LINKS](#01M7BF6GPD85NN3TCFJE7RCKWB) |

- **Decision** Use [`tree-sitter-postgres`](https://github.com/gmr/tree-sitter-postgres), under BSD-3-Clause. It is generated from PostgreSQL's own grammar, and its releases have a `.wasm` with a build attestation. It takes 15 MB in the cache and about 0.3 s to load in each process that reads SQL.
- **Decision** Name the language `postgres`, as the grammar does. The name `sql` would promise other dialects.
- **Decision** A declaration is a `CREATE` statement that names what it creates, or an `ALTER TABLE`, because migrations add constraints and columns with it. Other statements declare nothing, such as `CREATE CAST` or `CREATE INDEX` without a name.
- **Rejected** [`tree-sitter-sql`](https://github.com/DerekStride/tree-sitter-sql), which covers several dialects. Its releases have no `.wasm`, so Mara would have to build and host one.
- **Rejected** Parsing PL/pgSQL bodies with the grammar's second language. Its releases have no `.wasm` for it, and a marker above the function has the same owner.

---

<a id="01MAHC4WX02PQ3D76R1FYHSPGX"></a>

### Build the Lean grammar from tree-sitter-lean-lazy

| Type | Decision |
| --- | --- |
| ID | ADR-LEAN-LAZY-GRAMMAR |
| Status | Accepted |
| Justifies | [REQ-CODE-MARKER-LINKS](#01M7BF6GPD85NN3TCFJE7RCKWB) |

- **Decision** Use [tree-sitter-lean-lazy](https://github.com/travitch/tree-sitter-lean-lazy) for Lean 4. It leaves terms and proofs mostly unparsed. In December 2026, it parsed 97% of 897 mathlib files without a syntax error.
- **Decision** Build its unmodified source with `scripts/build-grammar.sh lean`, because no Lean grammar publishes a `.wasm`. Keep the module among the test fixtures. A catalog entry names it at a merged commit of `main`.
- **Rejected** [Julian/tree-sitter-lean](https://github.com/Julian/tree-sitter-lean), which parsed 15% of those files without an error and gives a module of 8 MB instead of 0.9 MB.
- **Rejected** The Lean grammar of Exercism, which parsed 7%. Syntax errors lose declarations.

---

<a id="01MAT8H4B6EN04Y2RP8PXNRWZX"></a>

### Build the Blood grammar from Blood's repository

| Type | Decision |
| --- | --- |
| ID | ADR-BLOOD-GRAMMAR |
| Status | Accepted |
| Justifies | [REQ-CODE-MARKER-LINKS](#01M7BF6GPD85NN3TCFJE7RCKWB) |

- **Decision** Use the tree-sitter grammar in `editors/tree-sitter` of [Blood](https://github.com/anomalyco/blood) at the tag v0.0.24, the release of December 2026. It parsed 6,236 of the 6,248 `.blood` files at that tag without a syntax error.
- **Decision** Build it with `scripts/build-grammar.sh blood`. The repository leaves out the generated parser, so the script generates it with the pinned tree-sitter CLI. Two builds from separate fetches gave the same bytes. Keep the module among the test fixtures. A catalog entry names it at a merged commit of `main`.
- **Decision** Give the pin the version of the Blood release, `0.0.24`. Blood changes its syntax between releases, and a syntax error can hide a declaration near it. Compare the grammar again when Mara supports a later release.
- **Decision** Read a `///` line as a comment that can hold a marker, as at the basic level. A documentation comment of another form, such as `/-- … -/` in Lean 4, stays without markers.
- **Decision** Name an implementation by its header, as `Show for User`, because it has no name of its own.
- **Rejected** The mirror [tree-sitter-blood](https://github.com/anomalyco/tree-sitter-blood) at `5386830`, which holds the parser but matches v0.0.19. It failed on 7 of the 5,764 files of that release and on 22 of those of v0.0.24.

---

<a id="01MAYZ93SE1Q44Q2HQEF04K00A"></a>

### Reject incomplete grammar transfers and conflicting redirects in Blood

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-DOWNLOADS |
| Status | Accepted |
| Justifies | [REQ-ONLY-CODE-COMMANDS-DOWNLOAD](#01M7BF6GPR0B36WAK7ESQH41WM) |

- **Decision** The maintainer approved three exceptions for incomplete transfers and redirects to the [Rust client comparison](distribution.mara.md#01MAYRBG2NC0940909E92AJBWP) for Blood. Refuse an HTTPS transfer that has neither a declared length nor a clean TLS close. Refuse a redirect with conflicting destinations. If the server stops sending bytes immediately after the Location line, the client may wait for the library to deliver the value or for the existing five-minute deadline.
- **Decision** The maintainer separately approved refusing an HTTP 200 response with conflicting Location fields. The C client rejects that response before it supplies the body, even though no redirect is needed. If both values agree, accept the otherwise valid response as before. Do not follow either value on a 200.
- **Decision** When a complete additional header follows the Location line and the server then pauses, follow the valid redirect as before. Keep every other redirect rule, the five-redirect limit, the 30-second connection budget after name resolution, the overall deadline and the 64 MiB limit. Preserve certificate and hostname checks, proxy selection, checksums and module validation.
- **Decision** Report a refused transfer as `fetch-failed`. Leave every project and cache byte intact on failure. An ordinary retry must work on first use and in a populated cache. Keep Rust unchanged.
- **Rejected** Waiting for the entire header block on every redirect. That also delays a request that both clients can already complete.

---

<a id="01MAZ1E04S8BE5CH23PHK3YQ2P"></a>

### Evaluate grammar query predicates on captured bytes in Blood

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-PREDICATES |
| Status | Accepted |
| Justifies | [REQ-TEST-DECLARATIONS](results.mara.md#01MAF9GSPEPVZKQPP9YXZ8Z090) |
| Justifies | [REQ-CODE-MARKER-LINKS](#01M7BF6GPD85NN3TCFJE7RCKWB) |

- **Decision** For the native [grammar loader](distribution.mara.md#01MAYKGQDFA1GVMKB94S6F60V5), pass the query steps, capture ranges and source bytes to a pure Blood matcher. Preserve the Rust binding's treatment of absent and repeated captures, quoted strings, properties and byte matches. Return a query error at the same stage as Rust.
- **Decision** Use the compatible Unicode tables of Blood 0.0.25 and supply the missing break properties. Parse each expression once. Apply the nesting limit of 250 and the 10 MiB compiled size limit separately to each automaton the Rust library would build. Search the parsed expression without backtracking. The grammar's time and memory limits still apply.
- **Why** A query can change which test or marker belongs to a declaration. In the trial, an extra class, capture or long expression could make Blood's regex package refuse a query that the pinned Rust binding accepted. Checking the syntax tree also lets us count the compiled size without allocating an oversized automaton.
- **Rejected** Passing the expression directly to `pkg/regex` or raising a limit after a refusal. Both would let the choice of library change which queries run.
