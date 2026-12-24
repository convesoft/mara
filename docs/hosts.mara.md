# Hosts

Run `mara` for CLI arguments. Use `mara --format json project validate` in a script, [configure MCP](agents.mara.md#set-up-an-agent) for an agent, or import a client from the [npm package](distribution.mara.md#packages).

```js
import { createClient } from "@convesoft/mara";
import { createWorkspace } from "@convesoft/mara/browser";
```

## Execution modes

| Mode | Host | Input access |
| --- | --- | --- |
| CLI, direct | In-process | Filesystem |
| Daemon | One per OS user and Mara build; serves CLI, MCP and Node over native IPC, browsers over loopback HTTP | Filesystem |
| Node library | Embedded through the native addon ([Node library and typed clients](#node-library-and-typed-clients)), or through the daemon | Filesystem |
| Browser through daemon | Loopback HTTP ([REQ-BROWSER-ACCESS-AUTHORIZED](daemon.mara.md#01M7BF6GR0N9J4C8Z5QQ4CSCB7)) | Daemon's filesystem |
| Browser, local | Engine as WASM in a worker | Supplied file contents |

## Operations

Every operation is `<group> <verb>`, except `search` and `get`. An MCP tool is named `<group>_<verb>`.

| Group | Operations |
| --- | --- |
| `project` | `init`, `validate`, `fix`, `convert` |
| `schema` | `get`, `list`, `validate` |
| `item` | `create`, `update`, `move`, `rename`, `delete`, `list`, `validate` |
| `relation` | `add`, `remove`, `list` |
| Top level | `search`, `get` |
| `query` | `execute`, `view`, `gate`, `report`, `list` |
| `code` | `add` |
| `daemon` | `status`, `start`, `stop` |
| `mcp` | Serves the document operations (every group above except `code` and `daemon`) over stdio |
| `prime` | Prints the agent guide ([Choose the guide](agents.mara.md#choose-the-guide)) |

- An MCP server takes the project on each call, or is bound to one project when started with `--project` ([MCP server](#mcp-server)).
- The CLI's global options stand anywhere: `--project <dir>`, `--format human|json` (default `human`), `--debug-stats` ([Measure work and scaling](performance.mara.md#measure-work-and-scaling)) and `--no-daemon`, the direct-mode flag ([Lifecycle](daemon.mara.md#lifecycle)). An operation's options follow its words, as `--<name> <value>` or `--<name>=<value>`; the argument after `--<name>` is its value whatever it reads as, so `--id --no-daemon` names an ID and leaves direct mode off. `--` ends no options: it is an unknown option. Bare `mara` prints the usage and exits 0. `mara --version` prints `mara <version>`, the workspace version, on stdout and exits 0. The top-level `mara --version` invocation takes no other argument. Until the parser has read a complete operation name, it treats `--version` in option position as the top-level flag. The flag is outside the document operation set.
- An option that does not repeat, given twice, is rejected with `invalid-argument`; its last value never wins. The CLI rejects it before it sends a request, in direct mode and with a daemon, and MCP takes one value for such a parameter, so an array is mistyped ([MCP server](#mcp-server)). The daemon checks a request again by the same rule ([Lifecycle](daemon.mara.md#lifecycle)) and refuses one that repeats such an option with `malformed-request`, without running it; no client of its build sends one.
- Exit status: 0 for a valid result or a successful operation, 1 for an invalid result or a failed request, 2 for rejected arguments.
- `--output <file>` of `query execute`, `query view` and `results read` names a file relative to the working directory. The command writes its rows there ([REQ-OUTPUT-FILE](#01MAMZPKHZAHYTPSPR4G41QKMH)) and prints the file, the number of rows and any diagnostics on stdout, in JSON as `output`, `rows_written`, `diagnostics` and `diagnostics_total`. An existing file keeps its mode. A file that cannot be written fails the command with `io-error`. MCP tools, the Node library and browsers have no such option ([ADR-OUTPUT-CLI-ONLY](#01MAMZQRVH9SMA65HFD36BM8NH)).
- `--format json` prints one JSON object on stdout: the result, or `{"format_version": 1, "error": {"code", "message", "diagnostics"}}` when the request fails, `diagnostics` holding the problems in project files that caused it. Each result also carries `format_version` 1.
- The human form prints a result on stdout, and a failure on stderr as `mara: error[<code>]: <message>` followed by its diagnostics ([Diagnostics](validation.mara.md#diagnostics)).
- Besides the selection codes of [Project configuration](project.mara.md#project-configuration) and the write codes of [Single-file write requests and results](authoring/index.mara.md#single-file-write-requests-and-results), a request fails with these codes; a failure's message lists names as a diagnostic's does ([Built-in checks](validation.mara.md#built-in-checks)):

| Code | Failure |
| --- | --- |
| `invalid-argument` | An option or argument the operation does not declare, a missing, repeated or malformed one (exit status 2) |
| `invalid-project` | The configuration or the schema has an error, so a read refuses the project; `diagnostics` holds their diagnostics |
| `unknown-item` | No item has the ID or MID given |
| `ambiguous-item` | Several items have the ID or MID given |
| `unknown-node` | A path, or path and line, names no document, item or narrative unit that the read takes |
| `unknown-declaration` | The schema declares no type or relation of the name given |
| `invalid-utf8` | `get` or an edit of a document that is not UTF-8 |
| `changed-file` | A file the edit writes changed after the edit was computed, or appeared where it creates one ([Write procedure](authoring/writes.mara.md#write-procedure)) |
| `existing-file` | A file `project init` would write exists, or `.mara` is no directory ([Initialize a project](project.mara.md#initialize-a-project)); nothing is written |
| `unreadable-edit` | The new contents of a document would not read back as the edit writes them, or would change how text it does not touch reads, such as an item inside an unclosed code block or a link reference definition that other text uses removed ([Writing item text](authoring/index.mara.md#writing-item-text)); nothing is written |
| `invalid-position` | A line where an edit would put an item lies inside an item or past the end of the document ([Move and rename edits](authoring/index.mara.md#move-and-rename-edits)) |
| `not-an-input` | A document that an edit would create would be no input of the project ([Project inputs](engine.mara.md#project-inputs)) |
| `duplicate-id`, `wrong-id-prefix`, `missing-row` | A rename would cause that diagnostic, or the item has no `ID` row to rename ([Move and rename edits](authoring/index.mara.md#move-and-rename-edits)) |
| `not-a-legacy-project` | `project convert` of a project that is not a 0.3.0 project ([Conversion mapping](migration.mara.md#conversion-mapping)) |
| `daemon-lost` | The daemon ended before it answered a request sent to it ([Lifecycle](daemon.mara.md#lifecycle)); a write may be left interrupted ([REQ-INTERRUPTED-EDIT-LOSES-NOTHING](authoring/writes.mara.md#01M7BF6HJ3758Y06V61901ZSKK)) |
| `unavailable-operation` | The host cannot run the operation, such as `project init` in a browser ([Browser workspace](#browser-workspace)); nothing is written |
| `daemon-running` | `mara daemon start` asks for another browser listener than the running daemon of the build has ([Browser listener](daemon.mara.md#browser-listener)); nothing changes |
| `stale-cursor` | The cursor belongs to another result |
| `unknown-entry` | No entry of the operation's kind has the name given ([Query requests and results](rules/index.mara.md#query-requests-and-results)) |
| `missing-input`, `unlisted-input`, `repeated-input`, `invalid-input` | The request's inputs do not fit its entry's ([Inputs a request supplies](rules/index.mara.md#inputs-a-request-supplies)) |
| `program-failed` | [Query or view evaluation](rules/index.mara.md#query-requests-and-results) failed. See `error.diagnostics` for the cause. |
| `record-too-large` | A record exceeds a page ([Paging](retrieval.mara.md#paging)) |

## MCP server

- `mara mcp` speaks MCP over stdio through `rmcp` ([ADR-RMCP-SERVER](#01M7J0N6M9GKB113E35X5QPTZY)): the 2026-07-28 revision, whose requests carry their version, and the `initialize` handshake of 2024-11-05 to 2025-11-25.
- `tools/list` returns one tool per document operation of [Operations](#operations) on one page. Its description is the operation's summary.
- A positional argument is a required string parameter. An option is a string parameter, an integer for a whole number (`limit`, `line`), an array of them when it repeats; `title` and `body` of `item create` and `id` of `query gate` and `query report` are required. `input` of the `query` tools is an object ([Inputs a request supplies](rules/index.mara.md#inputs-a-request-supplies)). A parameter set to `null` counts as left out.
- A server started without `--project` adds a `project` parameter to every tool: the project root, absolute or relative to the server's working directory. Without it, the project is found from the server's working directory upward, as the CLI finds it from its own. A server started with `--project` lists no `project` parameter, and a call that gives one is rejected.
- A call's result is one text content block holding the JSON object that `--format json` prints, with `isError` true for a failure; there is no structured content. An undeclared, missing or mistyped parameter is rejected with `invalid-argument` before the operation runs, in a message that names the parameter; a required parameter is missing when it is left out, `null`, or an empty array. An unknown tool is a JSON-RPC error.
- Calls run on the runtime's blocking pool, several at once if the client sends them so. Each is a request of a client of the daemon, from the server's working directory ([Lifecycle](daemon.mara.md#lifecycle)): the daemon of the build serves it, or the server serves it in-process when none runs and starts one. The server keeps nothing between calls. Writes wait for the write lock ([REQ-WRITERS-SERIALIZED](authoring/writes.mara.md#01M7CXC2N8EZYVHGY7T2GPPB3X)). A call that the client cancels still runs to its end; only its response is dropped.
- Its `instructions` are the agent guide ([Choose the guide](agents.mara.md#choose-the-guide)).
- With `--debug-stats`, the server prints one stats line when it exits: the work of all its calls.

## Browser workspace

- A workspace starts from supplied files, each a path relative to the project root with its bytes. The caller may later write a file's bytes or remove a file; such a change is an edit, as a Mara write is.
- It runs every document operation but `project init` and `project convert`, which fail with `unavailable-operation` and change nothing. A browser that reaches the daemon gets the same failure for them ([Browser listener](daemon.mara.md#browser-listener)).
- It loads no grammar: every pinned grammar is `unavailable-grammar`, with a message that the browser cannot load grammars, and its language's files are scanned at the basic level ([Grammar assets](code.mara.md#grammar-assets)).
- A Soufflé module that cannot be loaded or compiled is a fault without a line for each evaluation ([Evaluation limits and errors](rules/evaluation.mara.md#evaluation-limits-and-errors)).
- Export returns the change set and leaves the workspace as it is. The change set has one entry per path whose final contents differ from its supplied contents: the final bytes, or none for a removed file, and `base`, the BLAKE3 hash of the supplied bytes in the form of `revision` ([Read results](retrieval.mara.md#read-results)), or none for a file that was not supplied. A file written back to its supplied bytes, or added and removed again, has no entry.
- A supplied path is relative to the project root, in the form a diagnostic gives it: `/` between parts, none of them empty, `.` or `..`, and no NUL. A path in another form, supplied twice or below another supplied file, a write to a directory or below a file, and a removal where no file is, are refused with `invalid-argument`; so are an unknown operation, arguments that are no object or that cannot be sent to the worker, and a `project` argument, since the workspace holds one project. `project init` and `project convert` fail before their arguments are read.
- A request runs as its MCP tool's call does ([MCP server](#mcp-server)), against inputs that the workspace keeps between requests as a daemon's session keeps them ([Sessions, watching and concurrency](daemon.mara.md#sessions-watching-and-concurrency)). The host library, the `mara` crate with the engine, is compiled to WebAssembly for it, not the engine alone. A read of contents from its memory counts no file read.
- The files lie in the module's memory ([ADR-MEMORY-FILESYSTEM](#01M896GJ66CDBJE28PYCWXYBC0)), which gives each change of a file's contents or of a directory's entries a new modification time from a logical clock starting at the Unix epoch: a stat shows every change, so a check settles what it read at once, whatever the worker's clock reads ([Project inputs](engine.mara.md#project-inputs)). As a Git checkout, the memory holds no empty directory: a directory goes with its last file.
- The JavaScript API of `@convesoft/mara/browser`, an ES module with its TypeScript declarations ([Packages](distribution.mara.md#packages)); every method but `close` returns a promise and throws nothing:

| Call | Does |
| --- | --- |
| `createWorkspace(files)` | Starts a workspace in a dedicated worker of its own, which loads the package's WebAssembly modules ([ADR-RAW-WASM-MODULE](#01M896GJAKXNE1E6VXT4JYD2WQ)). `files` is an iterable of `{path, contents}`, the contents a `Uint8Array` or an `ArrayBuffer`, which the call copies and leaves as they are |
| `workspace.run(name, args, options)` | Runs the document operation whose MCP tool is `name` with the tool's arguments `args`, and resolves with the object that `--format json` prints. A failure rejects with a `MaraError` holding `code`, `message`, `diagnostics` and `reply`, the printed object. With `options.debugStats` true it resolves with `{result, stats}`, and a `MaraError` holds `stats` |
| `workspace.write(path, contents)`, `workspace.remove(path)` | The caller's write and removal |
| `workspace.export()` | Resolves with the change set in path order, each change `{path, contents, base}`: `contents` a `Uint8Array`, or `null` for a removed file, and `base` a string, or `null` for a file that was not supplied |
| `workspace.close()` | Ends the worker; every later call rejects |

## Node library and typed clients

- `@convesoft/mara` is the Node library, an ES module with its TypeScript declarations: `lib/index.js`, `lib/index.d.ts` and `lib/operations.d.ts`, exported as the package's `.`, with `"type": "module"` ([Packages](distribution.mara.md#packages), [ADR-ONE-MAIN-PACKAGE](decisions.mara.md#01M89SV8ET0DMQ7H24ZACSNK2X)).
- The addon is `bin/mara.node` of the native package that the dispatcher runs `bin/mara` of: the package for `process.platform` and `process.arch`, installed for the dispatcher at its version ([Packages](distribution.mara.md#packages)). It loads once per process, on the first call. A call that finds no such package rejects with an `Error` holding the dispatcher's message; one whose addon Node cannot load, with Node's error, which names the `.node` file.
- The addon is the `mara` library built as an N-API library ([ADR-NAPI-RS-ADDON](#01M89K1EVRVANHY87X8RPYHT5B)). It exports one function, `call(name, arguments, project, cwd, noDaemon)`, which runs on a thread of libuv's pool, so the event loop never waits for an operation. A call runs as a tool call of `mara mcp` does ([MCP server](#mcp-server)): through the daemon of the addon's build, or in-process, which then starts one, or in-process only in direct mode: `noDaemon`, or `CI` or `MARA_NO_DAEMON=1` in the calling thread's `process.env`, which a worker thread holds apart from the process's environment, or in the process's.
- `cwd` is Node's working directory when `run` is called: a later change of it reaches no call already made.
- The addon is a host embedded in Node: its build is the file `mara` in the addon's own folder, as the dynamic loader names it, which it reaches as its daemon, starts with `daemon start` and finds Soufflé beside ([Lifecycle](daemon.mara.md#lifecycle)). The build is that file's version, path, size and modification time when the addon first needs it, kept for the addon's life, as a process keeps its image: a file that later replaces it is another build, whose daemon the addon neither reaches nor starts. In direct mode it needs no `mara` file.
- The addon changes no state of the Node process. It leaves the process's signals to Node ([Evaluation limits and errors](rules/evaluation.mara.md#evaluation-limits-and-errors)). It never sets the umask: a request to the daemon carries the umask from `Umask:` of `/proc/self/status`, and where that file does not tell it, as on macOS or in a chroot without `/proc`, the call runs in-process, where the process's own umask applies.
- `lib/operations.d.ts` types every client: each document operation by its tool name, its arguments as its MCP tool takes them, a required one required, and its result as `--format json` prints it, no type holding `any`. The package also holds it as `browser/operations.d.ts`, beside the workspace and the daemon's client, which implement its `Client`; `mara-browser:build` copies it into `packages/mara-browser` for the host tests.
- A client holds one project, so a `project` argument is refused with `invalid-argument`, as in a browser workspace.
- `run`, the one method of each client, takes the tool's name and arguments and resolves with the result, or with `{result, stats}` when `options.debugStats` is true; a failure rejects with a `MaraError` holding `code`, `message`, `diagnostics`, `reply` and, with debug stats, `stats` ([Measure work and scaling](performance.mara.md#measure-work-and-scaling)), all zero for a failure that ran nothing, such as arguments that the client or the listener refuses. It throws nothing.

| Call | Package | Does |
| --- | --- | --- |
| `createClient({project, noDaemon})` | `@convesoft/mara` | A client of `project`, resolved from the working directory when the client is created, or of the project found upward from `cwd` of each call; `noDaemon` is the direct-mode flag |
| `connectDaemon({url, token, project})` | `@convesoft/mara/browser` | A client of `project`, an absolute path that the daemon allows, through its listener at `url`, `http://127.0.0.1:<port>`, with the token that `daemon start --http` printed ([Browser protocol](daemon.mara.md#browser-protocol)) |
| `createWorkspace(files)` | `@convesoft/mara/browser` | A browser workspace ([Browser workspace](#browser-workspace)) |

- The daemon client sends a tool's positional arguments, options and inputs in the request of the listener, by a table of each tool's parameters that a test compares with the tool list of `mara mcp`. As every client, it checks the arguments before it sends them ([Operations](#operations)): their names, presence, the required options included, and types, in the order given, as `mara mcp` does, with its messages; a whole number is one whose JSON text is digits within 64 bits, as `mara mcp` reads it. It sends `project_init` and `project_convert` without their arguments, which the listener answers as unavailable before it reads any.
- The listener checks the values. Its `malformed-request` refusal of a value, whose message is `` `<option>`: <reason> ``, rejects as `invalid-argument` with that message, which is `mara mcp`'s. Every other refusal, such as of a body past the listener's limit, rejects with its code and message, and a request that the browser refuses, such as one without the listener's CORS headers, with `fetch`'s error. Where `mara mcp` would refuse a value before a later parameter's name or type, the client names the later parameter: it checks values only through the listener.

## Requirements

---

<a id="01M7BF6H00N50GBQGCYF4RSR1Z"></a>

### CLI and MCP expose the same operations

| Type | Requirement |
| --- | --- |
| ID | REQ-CLI-MCP-PARITY |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

Every document operation is available from the CLI and from the MCP server with the same inputs and results; `--format json` prints what MCP returns. An undeclared option or argument is rejected before anything runs.

---

<a id="01M7BF6H09NQCQTEZA4WEZAXEZ"></a>

### Use Mara from Node

| Type | Requirement |
| --- | --- |
| ID | REQ-NODE-LIBRARY |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

A Node application imports Mara as a typed, asynchronous ESM library and runs operations without spawning the CLI, embedded or through the daemon.

In all three [JavaScript clients](#node-library-and-typed-clients), `run` treats `null` options and `undefined` object properties as omitted. It rejects non-string names with `invalid-argument`.

For available operations, `run` rejects boxed strings, boxed or non-finite numbers, and unpaired UTF-16 surrogates in argument keys or values with `invalid-argument` before any work runs. This includes values in arrays and query rows. The same applies if the workspace cannot clone the arguments or JSON serialization fails.

The same refusal applies to a `Date` or a boxed primitive such as `Object(1n)` in place of the argument map or the query `input` map. A `null` map counts as omitted.

`run` rejects valid and invalid `Date` objects as scalar parameters, repeated option values, or inline query inputs before JSON converts them to text or `null`. ISO strings remain valid text. None of these refusals sends a request to the daemon.

A function or symbol in an argument or query row prevents cloning. This includes an object's own enumerable `toJSON` method, which the clients never call.

---

<a id="01M7BF6H0G63VTGGYK0HSE5XDE"></a>

### Work on a project inside the browser

| Type | Requirement |
| --- | --- |
| ID | REQ-BROWSER-LOCAL-WORKSPACE |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

In a browser the engine runs as WASM in a worker over supplied file contents. Edits change only that in-memory workspace and are exported as a change set: the final contents of added, changed and deleted files, with the hashes of the base contents they apply to.

---

<a id="01MAMZPKHZAHYTPSPR4G41QKMH"></a>

### Save every row to a file

| Type | Requirement |
| --- | --- |
| ID | REQ-OUTPUT-FILE |
| Status | Accepted |
| Contributes to | [GOAL-BOUNDED-CONTEXT](product.mara.md#01M7BF6H5B5Q7V0GB9CFXF1KJ8) |

With `--output <file>`, `query execute`, `query view` and `results read` write every row to the file as one JSON array that `--input <name>=@<file>` takes. A command that succeeds replaces the file whole. One that fails leaves an existing file as it was and creates none.

---

## Decisions

---

<a id="01M7J0N6M9GKB113E35X5QPTZY"></a>

### Serve MCP through `rmcp`

| Type | Decision |
| --- | --- |
| ID | ADR-RMCP-SERVER |
| Status | Accepted |
| Justifies | [REQ-CLI-MCP-PARITY](#01M7BF6H00N50GBQGCYF4RSR1Z) |

- **Decision** The `rmcp` SDK, as in 0.3.0, so that Mara does not maintain the protocol's edges itself. Its async runtime starts only in `mara mcp`, single-threaded.
- **Rejected** A hand-written JSON-RPC server on `serde_json`. Every lifecycle, version and error rule of each protocol revision would be Mara's to keep.

---

<a id="01M7CQ57SDRGXWJPC1CAK82Z98"></a>

### Name every operation `<group> <verb>`

| Type | Decision |
| --- | --- |
| ID | ADR-GROUP-VERB-COMMANDS |
| Status | Accepted |
| Justifies | [REQ-CLI-MCP-PARITY](#01M7BF6H00N50GBQGCYF4RSR1Z) |

- **Decision** `<group> <verb>` for every operation. Only `search` and `get` stay top-level, because they return items, narrative and code alike.
- **Rejected** A top-level `related`, as in 0.3.0. It lists relations from outside the `relation` group.
- **Rejected** `relation get`, as in 0.3.0. A relation is one row, which `relation list` already returns with its location.

---

<a id="01M896GJ66CDBJE28PYCWXYBC0"></a>

### Run the host's own code on files in memory in the browser

| Type | Decision |
| --- | --- |
| ID | ADR-MEMORY-FILESYSTEM |
| Status | Accepted |
| Justifies | [REQ-BROWSER-LOCAL-WORKSPACE](#01M7BF6H0G63VTGGYK0HSE5XDE) |

- Run the shared host operations against an in-memory filesystem in the browser worker.
- A separate host would duplicate selection, request handling, and serialization.

---

<a id="01M896GJAKXNE1E6VXT4JYD2WQ"></a>

### Export plain functions from the browser's WebAssembly module

| Type | Decision |
| --- | --- |
| ID | ADR-RAW-WASM-MODULE |
| Status | Accepted |
| Justifies | [REQ-BROWSER-LOCAL-WORKSPACE](#01M7BF6H0G63VTGGYK0HSE5XDE) |

- Build the Rust workspace module as a Cargo `cdylib` for `wasm32-unknown-unknown` with a small explicit ABI.
- A generated binding layer would require a matching command-line tool at every build.

---

<a id="01M89K1EVRVANHY87X8RPYHT5B"></a>

### Build the Node addon with napi-rs and Cargo

| Type | Decision |
| --- | --- |
| ID | ADR-NAPI-RS-ADDON |
| Status | Accepted |
| Justifies | [REQ-NODE-LIBRARY](#01M7BF6H09NQCQTEZA4WEZAXEZ) |

- Use napi-rs in a Cargo `cdylib` and ship it as `mara.node`.
- Handwritten C bindings duplicate napi-rs. A generated loader would duplicate platform selection.

---

<a id="01M9SYZKN50YK7DRZPNBHNFGW9"></a>

### Time the first Node validation in isolation

| Type | Decision |
| --- | --- |
| ID | ADR-NODE-VALIDATION-TIMING |
| Status | Accepted |
| Justifies | [REQ-NODE-LIBRARY](#01M7BF6H09NQCQTEZA4WEZAXEZ) |

- Run `library_timing` last and reserve all nextest threads for it. Other tests can run in parallel until they finish, then leave the 10 ms timer undisturbed.
- Keep the 200 ms limit on every gap from the first call through settlement. A warm-up call would hide the time the first call spends loading the addon.

---

<a id="01MAMZQRVH9SMA65HFD36BM8NH"></a>

### Offer the output file on the command line only

| Type | Decision |
| --- | --- |
| ID | ADR-OUTPUT-CLI-ONLY |
| Status | Accepted |
| Justifies | [REQ-OUTPUT-FILE](#01MAMZPKHZAHYTPSPR4G41QKMH) |

- **Decision** `--output` is an option of the CLI and no parameter of an MCP tool, the Node library or a browser. It names a file of the caller, as `--input <name>=@<file>` does, and `--format` is also the CLI's alone. The other hosts keep the operation's inputs and results.
- **Decision** The operation writes the file where it runs, also in the daemon, with the directory and umask of the client. The answer holds no rows, so its size stays bounded.
- **Decision** The write goes through a temporary file beside the target and a rename. A symbolic link stays, and the file it names is replaced. A target that is no regular file is refused, and so is a name that starts with `.mara-tmp-`, because another write could be using that temporary file.
- **Decision** The new file keeps the mode of the one it replaces, not its owner or access control list, as in a project edit. A signal that ends Mara during the write can leave the temporary file, never a partial target.
- **Rejected** An `output` parameter for MCP. Its `input` takes no file, so no call could use the result.
- **Rejected** A client that writes the rows the daemon returns. A large export would exceed the 64 MiB that a daemon message can hold.
