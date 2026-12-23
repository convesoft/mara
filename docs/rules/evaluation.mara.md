# Rule evaluation

To explain a failed invariant or gate, run `mara query report <name> --id <ID>` with the same [request inputs](index.mara.md#inputs-a-request-supplies). Follow the proof to the source lines or supplied records. An unavailable explanation leaves the outcome unchanged.

If validation reports `program-error`, check the indicated source line. For `program-refused`, check the [admitted program profile](index.mara.md#admitted-program-profile). For `program-fault`, read the diagnostic at the program declaration for the cause.

## Evaluation limits and errors

- A declared program is a file that a `[rules] programs` pattern matches ([Programs and their consumers](index.mara.md#programs-and-their-consumers)). `project validate` runs each one that an entry names or that no other declared file includes, then, in path order, each that no run so far reads, such as a file of an include cycle; each once, with the snapshot's facts when an invariant uses it, else against empty facts (2–6 ms), which compiles it. So every declared file is read by a run or refused. `item validate` runs only the programs that invariants use, every entry of such a program shaping the run, and reports their faults with the item's diagnostics. There is no compile-only operation.
- Validation supplies no input: each input that an entry of the program lists is read as an empty relation, and `source_complete` holds no row.
- Natively, resource limits of the child process bound an evaluation besides its time: 1 GiB of address space (`RLIMIT_AS`) and 64 MiB per file it writes (`RLIMIT_FSIZE`), an output relation or what it prints. Past the memory limit Soufflé fails with `std::bad_alloc` and aborts; past the file size the system ends it with `SIGXFSZ`. Its soft core limit is 1 byte (`RLIMIT_CORE`) where the inherited hard limit allows it, so neither stop writes a core or is recorded as a crash where `core_pattern` pipes to a handler such as systemd-coredump or names a file; Linux logs one kernel line (`RLIMIT_CORE is set to 1, aborting core`) instead ([ADR-LIMIT-STOPS-NOT-CRASHES](decisions.mara.md#01M7K0ZGQTPCKA5Z5M49NW7C35)). On a host whose `core_pattern` names a socket, or pipes to a handler while the hard core limit for `mara` is 0, the user still sees each such stop as a crash of `souffle` in the crash records, without a core, beside the fault that names the limit. The host reads at most 64 KiB of what it printed and quotes at most 4 KiB in a diagnostic.
- An evaluation never outlives `mara`: on Linux the child gets SIGKILL when the thread that started it ends (`PR_SET_PDEATHSIG`). SIGINT, SIGTERM or SIGHUP during an evaluation stops the child and removes the private directory, then ends `mara` by the signal's default action; at other times they act as by default. A host embedded in another program, the Node addon ([Node library and typed clients](../hosts.mara.md#node-library-and-typed-clients)), registers no handler, so that the program's own handlers keep their signals: a signal that ends the program during an evaluation leaves the private directory, as SIGKILL does. After SIGKILL the private directory stays under the temporary directory until the system cleans it; nothing reads it again.
- Browser: Soufflé runs in a worker of its own, `souffle-worker.js` of `@convesoft/mara/browser`, apart from the one that holds the workspace, which starts it when a run needs it. It compiles `souffle.wasm` once. For each evaluation it creates a fresh instance, writes the private directory's files into the instance's in-memory filesystem, runs `main` with the arguments above and the run's standard input, and returns the exit status of `main` (the module is built with `-sEXIT_RUNTIME=1`), what it printed on each stream and the files under `out/`.
- Browser limits: a run's time limit counts from its start, the start of Soufflé's worker and the load of its module included. The module's memory grows to at most 1 GiB, past which it aborts with `OOM`, reported as the memory limit. A write that would take a file of the private directory past the output-size limit ends the run, reported as that limit: the in-memory filesystem bounds no file, so `output-limit.js` of the browser package replaces `FS.write` of each instance, which the pinned Emscripten SDK routes every write of Soufflé through; the smoke run of [Build Soufflé](../distribution.mara.md#build-soufflé) checks that routing, and after the run a file under `out/` past the limit gives the same fault. So does what Soufflé prints past the limit on a stream that is a file natively. A worker that cannot be started, a module that cannot be loaded or compiled, and a worker that fails are each a fault of the host for the run.
- Numbers are signed 32-bit integers on every host. A row in an output file that does not fit the relation's columns, or a value that is not valid UTF-8 (`substr` counts bytes), is a fault.
- Explanations run on demand in provenance mode (`-t explain`), driven on stdin by `format json`, then `explain <relation>(<args>)`. Use JSON: the text proof format garbles negated atoms. In the browser the host supplies that input through the module's `stdin` hook. When provenance mode aborts, the host reports the explanation as unavailable.
- The `explain` command does not decode escapes, and a default-depth proof holds unresolved `subproof` references. The host expands them, checks that the proof it gets back is for the row it asked about, and reports the explanation as unavailable when the row's values cannot be written in the command (quotes, backslashes, control characters, negative numbers), when the reply is not valid JSON, when a branch ends in an aggregate's internal relation, or when the exchange passes the time limit. It leaves constraint leaves out: Soufflé prints internal numbers for symbols there. A leaf from a supplied input names that input and holds the row's values as supplied, instead of a location.
- A leaf of `item` or `edge` is at the path and line its row holds; one of `test_declaration`, `test_occurrence` or `test_module` at its code file and first line; one of `unread_document` or `unread_document_reason` at the place it names; one of `code_link` at its code file and the marker's line, at the grammar level too, where its values hold the owning declaration's line and name ([Fact bridge](index.mara.md#fact-bridge)); one of `title`, `revision`, `content_revision` or `field` at its item's; one of `folded` at the first item, in snapshot order, whose title or field value is its text. A place found through a MID that several items have, as after an item was copied with its anchor, is no one place: such a leaf cannot be explained, and the reason names the MID. A leaf of a relation the program states by facts, such as the `engineering` template's `relation_class`, is at the program file and line of the fact that writes that row with literal values; a row that no such fact writes, or of a relation with an aggregate in one of its rules or that the program does not declare, cannot be explained. A leaf matches a row when Soufflé prints that row as the leaf; a leaf that matches no row, or rows with different values, cannot be explained.
- Soufflé prints a rule's string constants between quotes as they are, without escapes, decoded as Mara's parser decodes them. The host reads a printed rule with the program's own string constants: at each quote, the one constant that a quote closes there; when none or several do, the rule cannot be read and the row cannot be explained. A rule is shown on one line by making each run of whitespace outside its constants one space.
- A proof passes an aggregate when a rule of one of its steps holds one (`: {` outside its constants), even when its branch ends in an input. A step's children are its atoms and negations in the order of its rule, then its constraints; so no atom or negation follows a constraint, their number is the rule's, and the nth negation is the rule's nth negated literal; a reply that breaks this is not a proof. A negated literal with a wildcard is shown as the rule writes it, since Soufflé prints arbitrary values for wildcards, and one without as Soufflé prints it. An expanded `subproof` must be a step of the relation its reference names. A proof of more than 1,000 steps, or of more than 32 KiB in a result, cannot be explained.
- A constraint leaf is one of the forms Soufflé 2.5 prints for a binary constraint (its `constraintList`): `<number> <operator> <number>` for `=`, `!=`, `<`, `<=`, `>=`, `>`, a symbol as its internal number; and `<name>("<symbol>", "<symbol>")` for `match`, `contains`, `not_match` and `not_contains`, the last two being how it prints a negated `match` or `contains`. Where the program declares a relation named `not_match` or `not_contains`, such a leaf cannot be told from a row of it and the row cannot be explained.
- On every host, a failed `to_number` conversion reports the offending value and the rule location that Soufflé supplies.
- Soufflé's compile diagnostics name a file and a line. Anything else it prints on stderr or stdout during a run, such as the warning for a `substr` out of range, is a runtime fault, also when it exits with 0. A compile warning, such as for a relation without rules or facts, is a compile error for Mara: only an invariant gives a warning ([Diagnostics](../validation.mara.md#diagnostics)).
- A compile error, a refusal or a fault is an error diagnostic at the project path of the file it concerns, never the private copy's, and at its line; a compile error's message ends with the source line and a caret under the column. A fault without a line, or from a limit, which it names, is at the configuration line that declares the program. `project validate` is then invalid, `query execute` and `query view` fail, and a gate and every item it names are unavailable. The codes are `program-refused` for a refusal, `program-error` for a compile diagnostic and `program-fault` for the rest.
- At the time limit ([REQ-EVALUATION-TIME-LIMIT](#01M7CMW70G711Z67QEWW5Z0MK0)) the host kills the child process natively and terminates the Soufflé worker in the browser; the workspace and its unexported edits are not in that worker.

## Linux sandbox

On Linux, permit `close_range`, no-new-privileges, Landlock, and seccomp in the host or container. If setup fails, Mara reports the failed step and never starts Soufflé. The child inherits only standard input, output, and error.

| Object | Allowed |
| --- | --- |
| The private directory | Read files, list directories |
| Its `out/` | Also create, write and truncate regular files |
| The Soufflé binary | Execute, read |
| The ELF interpreter that the binary names (`PT_INTERP`) | Execute, read |
| The directory that holds the interpreter, after symbolic links | Read files: the shared libraries |
| `/etc/ld.so.cache` | Read |

- The loader's directory holds every library of the Soufflé that Mara runs: the one it ships or that `scripts/build-souffle.sh` builds, linked only against the C library, `libm` and the loader, which glibc installs together ([Build Soufflé](../distribution.mara.md#build-soufflé)); Mara never runs another. A Soufflé whose libraries lie elsewhere (RPATH, `/opt`, Nix with nix-ld, Homebrew on Linux) cannot load them: its fault names the library and this rule.
- The child can still read file metadata outside (`stat`, `access`), which Landlock does not restrict, and it can run code it maps from memory, inside the same sandbox.
- A denied call fails with an error. Soufflé reports a file it cannot read, so the evaluation is a fault; it skips an output file it cannot open without a message, so such a write is stopped and the outcome holds the program's rows.
- On macOS Soufflé runs without a sandbox.

## Requirements

---

<a id="01M7BF6HCQX66B3MYRH5BZM6BE"></a>

### Explain an outcome down to document locations

| Type | Requirement |
| --- | --- |
| ID | REQ-EXPLAIN-OUTCOMES |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](../product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

Without changing an invariant or gate outcome, Mara explains each row down to each fact's document path and line or supplied input name, or reports why Soufflé cannot explain it.

Each root proof reserves `record #0` for `nil` and numbers distinct pairs of record type (after resolving aliases) and handle from 1 in order of first appearance in visible atoms. Count negations without wildcards and later `subproof` replies, skip wildcard negations and references, and apply the 32 KiB limit to the escaped JSON with those labels.

---

<a id="01M7BF6HCZ88PSSQTFKXE8KJ81"></a>

### A faulty program never passes

| Type | Requirement |
| --- | --- |
| ID | REQ-PROGRAM-FAULTS-REPORTED |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](../product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

A program that fails to compile is reported with file, line and caret. A compile error or a runtime fault makes the outcome unavailable, never passed. If the browser cannot instantiate Soufflé, it immediately reports the memory limit for an out-of-memory error or a host fault for any other failure.

---

<a id="01M7CMW70G711Z67QEWW5Z0MK0"></a>

### An evaluation that runs too long is stopped

| Type | Requirement |
| --- | --- |
| ID | REQ-EVALUATION-TIME-LIMIT |
| Status | Draft |
| Contributes to | [GOAL-ONE-SOURCE](../product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

An evaluation still running at its time limit is stopped, and its outcome is unavailable, never passed. The limit is 10 s unless the configuration sets another; the number is provisional.
