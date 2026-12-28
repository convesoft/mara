# Rules decisions

If Mara refuses a program that runs in Soufflé, check the [allowed constructs](index.mara.md#admitted-program-profile) and [why Mara restricts them](#01M7CMW6ZGC0PY8DVYNQDSBPRH). For a gate, [let Mara compute the outcome](#01M7CT60PP6JY095YYYJMT9TVV) from the rows your program returns.

---

<a id="01M7BF6GSZ16MZQAGBY5M9TDKZ"></a>

## Write project logic in Soufflé Datalog

| Type | Decision |
| --- | --- |
| ID | ADR-SOUFFLE-DATALOG |
| Status | Accepted |
| Justifies | [REQ-PROJECT-AUTHORED-LOGIC](index.mara.md#01M7BF6HDMR4G13G7VFDA770ZN) |

- **Decision** Soufflé. A program declares its typed input and output relations, mistakes are rejected before evaluation, and modules are native (`.include`, `.once`, `.comp`). Keep Nemo as a fallback if Soufflé becomes unworkable. Its dynamic typing can silently skip mismatched rows.
- **Rejected** GraphQL. Computed fields need custom resolvers or Mara-specific directives.
- **Rejected** SPARQL. It has no modules or typed input and output declarations, so it needed a JSON wrapper plus separate SHACL constraints.
- **Rejected** Rego (`regorus`). It forbids recursive rules.

---

<a id="01M7CQ57SYJ9BH5XMVVV9F6QA3"></a>

## Register invariants, gates and views in the configuration

| Type | Decision |
| --- | --- |
| ID | ADR-CONSUMERS-IN-CONFIGURATION |
| Status | Accepted |
| Justifies | [REQ-PROJECT-AUTHORED-LOGIC](index.mara.md#01M7BF6HDMR4G13G7VFDA770ZN) |

- **Decision** Named configuration entries that point at a program's output relations. Programs stay plain Soufflé.
- **Rejected** Output relations that register themselves by name, such as `invariant_error_<name>`. Names would carry hidden meaning, and a message has no place.
- **Rejected** Reaching any output relation by program file and relation name. Helper relations would become public, without a description.

---

<a id="01M7BF6GT9PVXSKV1ANGEWA7WR"></a>

## Run Soufflé through its command line

| Type | Decision |
| --- | --- |
| ID | ADR-SOUFFLE-AS-PROCESS |
| Status | Accepted |
| Justifies | [REQ-PROJECT-AUTHORED-LOGIC](index.mara.md#01M7BF6HDMR4G13G7VFDA770ZN) |

- **Decision** Soufflé's command-line contract: a bundled child process natively, the Emscripten build in the browser worker.
- **Rejected** The C++ interface ([`souffle/SouffleInterface.h`](https://souffle-lang.github.io/interface)) and [SWIG](https://souffle-lang.github.io/swig). They run only programs translated with `souffle -g` and compiled; the interpreter's `ProgInterface` leaves `run()` and `loadAll()` empty (`src/interpreter/ProgInterface.h:258`). Every rule change would need a C++ compiler on the user's machine, and none of it works in a browser.
- **Rejected** In-process evaluation. Even with `SOUFFLE_ALLOW_SIGNALS` (`src/include/souffle/SignalHandler.h:96`), integer division by zero raises SIGFPE, and any C++ exception reaches `SignalHandler::error()`, which calls `exit(1)` (`SignalHandler.h:148–154`). A child process contains both.
- Track object boundaries across reads so a closing brace inside a proof never triggers another parse of the prefix. Resolve leaves from their rows and index folded text on first use.
- Keep the proof bytes checked against the size limit with the tree used for human output. Count both against the session budget. Rendering again for the report would repeat the work for every page.
- When Soufflé 2.5 reports an unsupported arity, replace the host-specific assertion with the relation limit and advise splitting wide relations. Ordinary evaluation allows 22 columns. Checking declarations up front would reject relations that Soufflé removes and hide compile errors.
- In provenance mode, two extra columns leave 20 for a program relation. Rule metadata takes three columns, leaving 19 for atoms, negations and binary constraints. Counting source literals would miss changes during translation.
- An abort before the first reply leaves the report unavailable. After Mara reads the rows, an abort leaves the outcome and completed proofs intact. Retrying without provenance would evaluate the program twice.
- Each join adds nested operations to a flat rule. In the browser build, walk the operations iteratively when rewriting scans, collapsing filters, reordering conditions, and renumbering tuples. Recurse only into the local expressions of each operation. When indexing scans or removing duplicate conditions, move the child into the replacement operation to avoid copying the remaining joins.
- Record index bounds and `Break` conditions from the outermost scan inward so each tuple reference uses the correct index order. Build the interpreter nodes in reverse order. Recursive construction adds a WebAssembly call frame for each join.
- Dispatch the child of a false `Break` in the same interpreter frame. A true condition still ends the enclosing scan. Increasing Emscripten's linear-memory stack would leave the browser's WebAssembly call stack unchanged.
- Compile only Soufflé's `interpreter/Engine.cpp` with `-fexceptions` so Soufflé can catch a failed `to_number` conversion and report the active rule. By default the module aborts before it prints the fault. Enabling catches throughout the compiler can push wide provenance queries past the time limit. With `-fwasm-exceptions`, the output limit triggers an abort instead of propagating the worker's `Stopped` exception.
- Keep the [source notices](../distribution.mara.md#packages) with the packer so a cached build needs no SDK to supply them. Runtime notices alone would omit the utility and profiler headers.
- With `-fexceptions`, libc++abi uses libunwind headers and Emscripten handles exceptions in JavaScript. Only WebAssembly exception mode adds the native libunwind library.
- Use Flex 2.6.4 for both [source builds](../distribution.mara.md#build-soufflé). Flex 2.7.9 generates a `yy_c_buffer_state*` where Soufflé 2.5 expects `yy_buffer_state*`. Check Flex only when compiling so a working binary or module needs no Flex installation.
- Record the patch SHA-256 after the WebAssembly module passes its smoke test and both files are in place. An older interpreter can pass the Node smoke test and still fail in Chromium.
- Assign [proof labels](evaluation.mara.md#01M7BF6HCQX66B3MYRH5BZM6BE) in Soufflé's typed formatter. The hosts pack records in different orders, and unrelated types can share a handle. A symbol can contain the literal text `", record #99, "`, so changing a printed atom can corrupt it.
- Masking handles would hide a [host difference](../engine.mara.md#01M7BF6GXHZNABX9R7NKPNGJNM). Dropping labels loses identity, and refusing records loses explanations. Keep [one root command per selected row](../decisions.mara.md#01M9TBM7XSQTGE942HB1CE2DQH) and its timeout order.

---

<a id="01M7CMW6ZGC0PY8DVYNQDSBPRH"></a>

## Refuse program constructs that reach outside the evaluation

| Type | Decision |
| --- | --- |
| ID | ADR-PROGRAM-PROFILE |
| Status | Accepted |
| Justifies | [REQ-EVALUATION-TIME-LIMIT](evaluation.mara.md#01M7CMW70G711Z67QEWW5Z0MK0) |
| Justifies | [REQ-PROGRAMS-ONLY-COMPUTE](index.mara.md#01M7CMW6ZTAJHSF5BR9SF9KR86) |

- Parse a restricted grammar before evaluation. Check types and reject unrecognized constructs.
- Word lists miss constructs whose meaning depends on context.

---

<a id="01M7CT60PG5Q68ZNJ9125TZKXH"></a>

## Keep vocabulary out of the fact bridge

| Type | Decision |
| --- | --- |
| ID | ADR-GENERIC-FACT-BRIDGE |
| Status | Accepted |
| Justifies | [REQ-PROJECT-AUTHORED-LOGIC](index.mara.md#01M7BF6HDMR4G13G7VFDA770ZN) |

- **Decision** `mara.dl` declares only what every vocabulary has. A template declares its own inputs, such as results, and a request supplies them.
- **Rejected** `verification_result` and `validation_result` in `mara.dl`. Other vocabularies would carry them, and changing a column would need a Mara release.
- **Rejected** Stored result files. Run results are not documentation.
- Render JSON when a run needs the relation file and reuse it for later runs. Build evaluation keys from typed rows so a cache hit needs no JSON.

---

<a id="01M7CT60PP6JY095YYYJMT9TVV"></a>

## Let Mara compute a gate's outcome

| Type | Decision |
| --- | --- |
| ID | ADR-MARA-COMPUTES-GATE-OUTCOME |
| Status | Accepted |
| Justifies | [REQ-PROJECT-AUTHORED-LOGIC](index.mara.md#01M7BF6HDMR4G13G7VFDA770ZN) |

- **Decision** A gate names subject, condition and unavailable relations, and Mara derives the outcome of each named item.
- **Rejected** An outcome relation that each program fills. Every program would repeat the precedence of failed over unavailable and the handling of a wrong or empty scope.
- **Rejected** A separate `required_validation` gate, as in the previous template. A validation is a named item of `release-ready`.
- Group rows by the requested MIDs once. Keep request order for gate results and sorted, distinct MIDs for query cursors. Scanning every relation for each item makes a gate quadratic.

---

<a id="01M7CZA3GYB8DH1YPKH0T06JZP"></a>

## Generate every input and output directive, as JSON

| Type | Decision |
| --- | --- |
| ID | ADR-GENERATED-JSON-IO |
| Status | Accepted |
| Justifies | [REQ-PROGRAMS-ONLY-COMPUTE](index.mara.md#01M7CMW6ZTAJHSF5BR9SF9KR86) |

- Generate JSON input and output directives for the selected relations. Keep directives out of user programs.
- Project-supplied directives could choose files or load code. Delimited text can split a value across rows.

---

<a id="01M7K0ZGQTPCKA5Z5M49NW7C35"></a>

## Stop an evaluation at a limit without a crash record

| Type | Decision |
| --- | --- |
| ID | ADR-LIMIT-STOPS-NOT-CRASHES |
| Status | Accepted |
| Justifies | [REQ-PROGRAM-FAULTS-REPORTED](evaluation.mara.md#01M7BF6HCZ88PSSQTFKXE8KJ81) |

- Use `RLIMIT_AS` and `RLIMIT_FSIZE` in the child. Limit core dumps to one byte or the inherited hard limit if lower.
- Per-request cgroups need a delegated controller or a systemd user manager.

---

<a id="01M7K4XZPESXME0JGJMP2CAXPS"></a>

## Contain Soufflé with Landlock and seccomp on Linux

| Type | Decision |
| --- | --- |
| ID | ADR-SOUFFLE-SANDBOX |
| Status | Accepted |
| Enforcement | Behavioral |
| Justifies | [REQ-PROGRAMS-ONLY-COMPUTE](index.mara.md#01M7CMW6ZTAJHSF5BR9SF9KR86) |

- Confine the Linux child with Landlock and seccomp even after checking the program grammar.
- A parser cannot contain faults in the evaluator. Landlock alone leaves operations outside the file policy.
- Before allocating space for the ELF program headers, check the entry size times the count and reject tables larger than 64 KiB. Trusting those two fields could let a damaged binary request nearly 4 GiB.

---

<a id="01M7K4XZRS4DDAREPZSWC0WZF7"></a>

## Evaluate no program without the sandbox

| Type | Decision |
| --- | --- |
| ID | ADR-SANDBOX-REQUIRED |
| Status | Accepted |
| Enforcement | Behavioral |
| Justifies | [REQ-PROGRAMS-ONLY-COMPUTE](index.mara.md#01M7CMW6ZTAJHSF5BR9SF9KR86) |

- Fail Linux evaluation before starting Soufflé if the sandbox cannot be established. Report the failed step.
- A warning or opt-out would allow an untrusted checkout to escape confinement.

---

<a id="01M89DA9KA577J1HF2SMKHABSH"></a>

## Answer a browser request that evaluates programs by passes

| Type | Decision |
| --- | --- |
| ID | ADR-BROWSER-EVALUATION-PASSES |
| Status | Accepted |
| Justifies | [REQ-BROWSER-LOCAL-WORKSPACE](../hosts.mara.md#01M7BF6H0G63VTGGYK0HSE5XDE) |

- Replay the synchronous WASM request with each new Soufflé result supplied by the worker.
- A synchronous wait requires cross-origin isolation. Promise integration lacks support in some browsers.

---

<a id="01M9YW8FPGJZDGA4NKSASCAAGP"></a>

## Reserve the source name `code` for the code scan

| Type | Decision |
| --- | --- |
| ID | ADR-RESERVE-CODE-SOURCE |
| Status | Accepted |
| Enforcement | Behavioral |
| Justifies | [REQ-EXTERNAL-RECORDS-AS-SUPPLIED](index.mara.md#01M7BF6HDVZSZM8E9BAEF7NNQ0) |
| Justifies | [REQ-UNAVAILABLE-NOT-PARTIAL](../engine.mara.md#01M7BF6GXSJVVASJ4C8ZGHM909) |
| Justifies | [REQ-CODE-MARKER-LINKS](../code.mara.md#01M7BF6GPD85NN3TCFJE7RCKWB) |
| Justifies | [REQ-PROJECT-AUTHORED-LOGIC](index.mara.md#01M7BF6HDMR4G13G7VFDA770ZN) |

- When planning a query, view or gate, reject `code` in `inputs` even if the program never reads `code_link`. Both `project validate` and execution report `invalid-relation` at that name in `.mara/config.toml`.
- An internal `.decl code` remains legal. Other entries that share the program still read inputs unique to the refused entry as empty relations.
- To migrate, rename the input, external relation and request key together, for example to `code_record`. Use `--complete code_record` and `source_complete("code_record")` for the external records. Keep `source_complete("code")` for the scan.
- Rejecting the project at load time would block unrelated reads. In `mara.dl` v1, sharing the name lets either source certify the other. Rejecting only `--complete code` would still let a complete scan certify partial records.

---

<a id="01MAZ1E05S26BSHZQAZAGB1GHX"></a>

## Keep program parsing separate from admission in Blood

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-RULE-TREE |
| Status | Accepted |
| Justifies | [REQ-PROGRAMS-ONLY-COMPUTE](index.mara.md#01M7CMW6ZTAJHSF5BR9SF9KR86) |
| Justifies | [REQ-PROGRAM-FAULTS-REPORTED](evaluation.mara.md#01M7BF6HCZ88PSSQTFKXE8KJ81) |

- **Decision** Read a rule file from its supplied text into a tree with byte offsets. Store terms and expressions in flat lists owned by that tree. Refer to a child by its index within the same tree. Report the source line and character column from the original text.
- **Decision** Count nesting at the same four grammar productions as the Rust parser and keep its limit of 100. Check the complete [admission profile](#01M7CMW6ZGC0PY8DVYNQDSBPRH), including file inclusion, name resolution, types and expansion, before any evaluation. A successfully parsed file alone cannot start Soufflé.
- **Why** Even a short expression can be deeply nested. Indices avoid copying nested subtrees and let the file be dropped without a recursive walk. The parser trial matched the Rust reference in native and WebAssembly builds within a 1 MiB stack. Check that bound again through admission.
- **Rejected** Asking Soufflé whether an unchecked program parses. It would see programs Mara must refuse before execution.
