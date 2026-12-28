# Daemon

Run `mara daemon status` to see which projects this build has open. For a single check without starting or contacting a daemon, run `mara --no-daemon project validate`. If an edit fails with `daemon-lost`, [inspect the files before retrying](authoring/writes.mara.md#write-procedure).

## Lifecycle

- Each Mara build has its own lock and socket in the runtime directory (`mara/`, mode 0700, in `XDG_RUNTIME_DIR`, or `/run/user/<uid>` when it is unset, on Linux; in `TMPDIR` on macOS). A build is its version with the path, size and modification time of its executable ([ADR-DAEMON-PER-VERSION](#01M7CMW6Z9MMB1705N02S9CCYG)). The lock ensures one instance per build when several clients start it at once; the socket path, with its terminating NUL, fits `sun_path`: 108 bytes on Linux, 104 on macOS.
- When that base names no directory, or the socket path would pass the limit, every call runs in direct mode.
- The base must be absolute, a directory and no symbolic link, owned by the user with mode exactly 0700, special bits included, or every call runs in direct mode too. `mara/` must be the same, or the `daemon` operations fail with `io-error` naming it; nothing in it is changed or followed.
- The lock is `<key>.lock` and the socket `<key>.sock`, `<key>` being the first 16 hexadecimal digits of the BLAKE3 hash of the build. The lock is a regular file of mode exactly 0600, whatever the umask: it is created under its own name, with the process ID and a number the process never gives twice, given mode 0600 and then linked into place, so it never appears with another. It is opened without following a link, and one of another mode or owner is refused, never repaired. The daemon holds it with `flock` until it exits and writes its process ID into it. The socket is bound with mode 0600, whatever the umask, and a client refuses one of another mode or owner. Only the holder of the lock removes a stale socket, and only a socket; a start that fails after binding its socket removes it.
- A client connects only to the daemon of its own build. Daemons of different builds run side by side. A Node client's build is that of the `mara` binary of its native package as it was when the addon first needed it, which it starts as its daemon ([Node library and typed clients](hosts.mara.md#node-library-and-typed-clients)).
- Clients send every document operation to the daemon except `project init` and `project convert`, which run in the calling process, as `prime` does.
- A client that finds no daemon of its build starts `mara daemon start`, with its project as `--project`, detached from its standard streams, and serves its request in-process. The start runs in the client's working directory and in a process group of its own, with the client's `--project` made absolute when it has one; the client does not wait for it, and a start that fails does not fail the request. A daemon opens the session of the project that `--project` names or that holds its working directory, if any, as soon as it starts, and derives it in the background ([Sessions, watching and concurrency](#sessions-watching-and-concurrency)).
- A client falls back to direct mode only before it dispatches a request. A dispatched request is never replayed on another backend: when the daemon ends before answering, the request fails with `daemon-lost` ([Operations](hosts.mara.md#operations)).
- A client connects without blocking: while the daemon's queue of connections is full it tries again for at most 2 s, then serves its request in-process and starts no daemon. It hands the request over within 10 s in all, or serves it in-process.
- While it runs an operation request, the daemon sends the client a heartbeat frame (`working` true) every second. A client waits as long as frames come; after 15 s without one the request fails with `daemon-lost`, so a long request is never cut off and a daemon that stopped or hangs never holds a client for longer.
- A request is dispatched once its frame is written in full. A daemon that refuses a request, because it stops, serves another build or finds the request malformed, ran nothing, and the client serves the request in-process. A client whose runtime directory or socket fails the checks above serves its request in-process and starts no daemon.
- Every file and directory that a request served by the daemon creates, a rule evaluation's private directory and the files Soufflé writes included, gets the mode that the client's umask gives it in direct mode; an existing file keeps its mode, as in direct mode. On Linux, where a directory has a default access control list, that list sets the mode of a new entry and no umask applies, also as in direct mode. A file written whole is first created exclusively and opened as an existing file only when that finds one, so a symbolic link to nothing there, or a file removed between the two opens, fails the write with not-found and nothing is created. The daemon never changes its own umask, which the requests it serves at once share. A client reads its umask without changing it, from `Umask:` of `/proc/self/status` on Linux. Where that file cannot be read or has no such line (Linux before 4.7, no `/proc`) and on macOS, which offers no other read, it sets the umask and sets it back, so a file another thread of the client's process creates in between gets its mode bits less 077; a client embedded in another program, the Node addon, never does, and serves such a request in-process ([Node library and typed clients](hosts.mara.md#node-library-and-typed-clients)). Rule evaluations run in the client's temporary directory.
- The daemon exits when its last session is dropped ([Idle sessions (draft)](#idle-sessions-draft)), or after the idle period when it opened none, unless it listens for browsers ([Browser listener](#browser-listener)). Without a session, the idle period is that of [Idle sessions (draft)](#idle-sessions-draft), counted from its start or its last request; `status` and `stop` requests count as none, so a client watching the daemon does not keep it alive.
- A client runs in direct mode, neither connecting to a daemon nor starting one, when `CI` is set to a non-empty value, `MARA_NO_DAEMON` is `1` or the direct-mode flag `--no-daemon` is given; `mara mcp --no-daemon` serves every call in-process.
- `mara daemon status | start | stop` give explicit control. `status` prints whether the daemon of the client's build runs, its process ID, the root of each open session, and how many operation requests it has run and answered since it started, counted before each answer is sent. `start` and `stop` exit 0 also when there is nothing to do; `stop` returns once the daemon has exited. `CI` and `MARA_NO_DAEMON` do not affect them. Without a runtime directory, `start` fails with `io-error`, and `status` and `stop` report that no daemon runs.
- `status --format json` prints `running`, `pid`, `sessions`, `served`, the count of operation requests, `port` and `token` of its listener for browsers ([Browser listener](#browser-listener)), `socket`, `lock` and `unavailable`, the reason no daemon can run, or null for each that does not apply.
- `daemon start` takes the lock and forks the daemon, which keeps it, starts a new session (`setsid`), points its standard streams at `/dev/null`, closes every other descriptor it inherited but the socket of its listener for browsers ([Browser listener](#browser-listener)), and listens; `start` then returns. While another process holds the lock, `start` waits up to 10 s for a daemon of its build to answer, then fails with `io-error` naming the lock.
- `mara daemon stop` and SIGTERM, SIGINT or SIGHUP let the writes the daemon runs finish, end its other requests, and then end the daemon. It takes no new request meanwhile. It answers `stop` before it begins to stop, so the answer always comes before the process exits; a client whose connection closes after it asked for the stop reports the daemon stopped. Its rule evaluations end through their own cancellation, each killing its Soufflé child and removing its private directory before the daemon exits; a request ended so fails with `daemon-lost`, and one with `--output` then writes no file. An evaluation is counted before it checks for the stop, and the daemon sets the stop before it reads the count: so either the daemon waits for the evaluation, or the evaluation sees the stop before it creates its private directory and creates none.

## Sessions, watching and concurrency

- One session per canonical project root. Git worktrees are separate projects.
- Every request checks the inputs on disk, whatever the watcher delivered. Watching only moves the derivation out of the request. Requests are told apart by an identity of their own, never by their time: a clock that stands still or steps back makes no input look checked.
- Watch mode is on by default. The daemon watches only directories that contain inputs ([Project inputs](engine.mara.md#project-inputs)): those the last inventory listed, `.mara` and the schema's directory; inotify watch limits are per user. A directory that only code files can be in is listed only by a request that lists the code files, so it is watched from such a request to the next derivation that lists none; a background derivation reads no code, so its watch saves no work of a request.
- Watching leaves gaps, which requests close by checking the inputs on disk: the watcher misses a change in a directory before its watch is added, and a directory replaced between its lookup and its watch is watched again only at the next sync. A watch replaced while another sync of the same root runs can also be left unreleased (mara-es7j9r).
- It debounces bursts such as a branch checkout and re-derives in the background: 50 ms after the last change of a burst, at most 500 ms after its first. A watcher overflow or error triggers a full rescan: every session re-derives, which checks every input.
- Readers take the current snapshot without locks. A request holds the session's inputs only while it checks and derives them, so a check waits only for a check in progress, and then keeps what its own check found: an edit is computed and checked against those contents, whatever later requests find. Writers queue per project and take the project's write lock ([Write procedure](authoring/writes.mara.md#write-procedure)): that lock is the queue, as for writers of other processes; there is no global lock.
- A file that `--input` names ([Inputs a request supplies](rules/index.mara.md#inputs-a-request-supplies)) is no input of the session: every request that names it reads it, and the session keeps nothing of it, so its answer reflects the file as it is. Decided by the orchestrator on the maintainer's behalf on 2026-11-21 (mara-p27z9t).
- Caches live in memory. A session keeps the findings of the built-in checks with the snapshot they checked, so a request on the same snapshot runs no check step; decided during the rewrite on 2026-11-21 (mara-p27z9t). A session keeps the outcomes of its evaluations by key ([Evaluation limits and errors](rules/evaluation.mara.md#evaluation-limits-and-errors)): a request whose evaluation an earlier request of the session ran with the same key runs no program. Only rows and compile errors are kept, never a stop at a limit, a runtime fault or a fault of the host, which may depend on the machine at the time. An outcome is kept for the Soufflé executable that gave it, known by its path, size and modification time as a daemon's build is ([Lifecycle](#lifecycle)), so a Soufflé replaced by one of another path, size or modification time evaluates again, and one with all three the same does not; decided by the orchestrator on the maintainer's behalf on 2026-11-21. A session keeps the outcomes of its runs in provenance mode (`query report`) under the same rules, apart from evaluations, by key, the Soufflé executable's path, size and modification time, and the rows explained: a report reads a kept run of its key and Soufflé that explained the rows it chooses from that run's rows, and judges its outcome from those rows itself: a report with other inputs, or of another item or entry that chooses other rows, runs; one that differs only in its page options, or whose entry of the same program chooses the same rows, does not. Only a run whose every chosen row has the explanation, or the reason it has none, that the exchange gave, and that then ended on its own with a successful exit, at no limit and with nothing more on its standard error, is kept, or a compile error; never one that left a row unexplained at the time limit, an abort, a stray or invalid reply or past 16 MiB of replies, nor one stopped at a limit or failed after its last reply, whose response still keeps its proofs ([Evaluation limits and errors](rules/evaluation.mara.md#evaluation-limits-and-errors)). A stray reply that comes after every chosen row was explained leaves the run kept. The rest of what an explanation depends on is in the key (the facts with their locations, the supplied inputs, the program, the limits) or fixed by the daemon's build (the bounds on a proof). Decided during the rewrite on 2026-11-21 (mara-6za81b). A session keeps at most 64 MiB of outcomes of both kinds, each estimated at 256 bytes plus its rows, and its rows explained and explanations, the oldest dropped first; the numbers are provisional. An evaluation runs without holding the store, so no request waits for another's evaluation, and two requests at once may each run it.

## Idle sessions (draft)

- A session is dropped, with its snapshot and watches, after 30 minutes without a request. The number is provisional.
- The period runs from the start or end of the session's last request, or from its opening; a session that serves a request is not dropped. The daemon exits once it has dropped its last session and serves no request.
- A connected native client does not keep a session or the daemon alive. Its next call starts a daemon again ([REQ-FIRST-CALL-IN-PROCESS](#01M7BF6GQK5GM340Z7CP4C83B8)).

## Browser listener

- The listener is off unless `mara daemon start --http --allow-origin <origin> --allow-project <path>` starts it. Both options repeat, and no wildcard origin is accepted.
- The command prints the port and a token generated for that daemon run. `mara daemon status` prints them again; the JSON forms of both carry them as `port` and `token`.
- Nothing is persisted, and a daemon started on demand never listens on HTTP.
- A daemon that listens for browsers runs until `mara daemon stop`, because a browser cannot start one. Its idle sessions are still dropped.
- `--http` needs both options, and neither is accepted without it. An `--allow-project` path is resolved from the working directory to its canonical root when the daemon starts; one that names no directory is rejected with `invalid-argument`. An allowed origin has a form a browser sends, or is rejected with `invalid-argument`: `http://` or `https://`, then a non-empty host and an optional `:port`; no `/`, `?`, `#`, `@`, `*`, whitespace, control character or ASCII uppercase letter after the scheme; a port of 1 to 5 decimal digits naming 1 to 65535, without a leading zero and not the scheme's default; a host that starts with `[` ends with `]` and is an IPv6 address. `null` is rejected. Nothing else of the host is checked, a final dot included: a request's `Origin` is compared byte for byte, so an origin no browser sends only never matches. Decided by the orchestrator on 2026-11-25 (mara-fkkcad).
- The operating system assigns the port. The token holds at least 128 bits from the operating system's random generator.
- A request carries the token as `Authorization: Bearer <token>` and names its project root. It is refused unless the token matches, compared in constant time, its one `Origin` header equals an allowed origin byte for byte, and the project's canonical root is that of an `--allow-project` path. Token and origin are checked before the path is used, and the project before anything in it is read. A refusal opens no session, and has the same status and body whatever the path names.
- A response to an allowed origin carries `Access-Control-Allow-Origin` with that origin and `Vary: Origin`; a preflight from an allowed origin is answered without a token. A response to any other origin carries no `Access-Control-*` header.
- The listener and the browser workspace use the same operation table as native clients. Both reject [document operations that run only in the native client](#lifecycle) with `unavailable-operation` before checking their arguments.
- `mara daemon start --http …` while a daemon of the build runs prints that daemon's port and token and exits 0 when it listens with the same origins and projects, and otherwise fails with `daemon-running` and changes nothing.

## Browser protocol

- Version 1 of the requests and answers between browsers and the listener. A request is HTTP/1.0 or HTTP/1.1, one per connection; every response is HTTP/1.1 and carries `Connection: close` and `Cache-Control: no-store`.
- Each connection has a thread of its own, so the thread that accepts connections never waits for one. Each read and write of a connection has a limit of 10 s; the whole request has none.
- A request is `POST /operation` with `Origin`, `Authorization: Bearer <token>` and a JSON body of at most 64 MiB framed by `Content-Length`; `Transfer-Encoding` is refused. A preflight, `OPTIONS` at any path, from an allowed origin is answered 204 with `Access-Control-Allow-Methods: POST`, `Access-Control-Allow-Headers: Authorization, Content-Type` and `Access-Control-Max-Age: 600`.
- The body is the operation request of the native protocol ([Lifecycle](#lifecycle)) without the client's build and process values. Any other field, `build`, `cwd`, `umask` and `temp_dir` included, makes the request malformed.

| Field | Value |
| --- | --- |
| `version` | 1 |
| `request` | `operation` |
| `project` | The project root, an absolute path |
| `words` | The operation's words, such as `["item", "list"]` |
| `arguments` | Its positional arguments as strings; `[]` when left out |
| `options` | `[name, value]` pairs of strings for options the operation declares. Omission means `[]`. Use the `project`, `json` and `supplied` fields instead of the CLI options `project`, `format` and `input` |
| `supplied` | Only operations that declare [inputs](rules/index.mara.md#inputs-a-request-supplies) accept a nonempty list. Each pair holds a name and exactly one value, `[name, {"inline": text}]` or `[name, {"rows": [...]}]`. Omission means `[]` |
| `json` | Whether `text` is the JSON form; `true` when left out |

- The daemon runs the request as a native operation request whose working directory and project are the project's canonical root, with the umask and temporary directory of the `daemon start --http` that started it. A browser therefore names no file of the daemon's: no `--input <name>=@<file>` and no `--output <file>`, and every path an option names is resolved from the root.
- The checks run in this order. The first that fails answers, and nothing after it is checked, nor any file of a project read; bytes that the client sent past the failed part may be read and dropped. Refusals of the origin, the token and the project have the code `refused` and a message that names the check, never a value of the request.

| Step | Check | Refusal |
| --- | --- | --- |
| 1 | The head is HTTP/1.x, at most 64 KiB and 64 headers | 400 `malformed-request` |
| 2 | One `Origin` header, an allowed origin | 403 `refused` |
| 3 | One `Authorization` header with the token | 401 `refused` |
| 4 | `POST /operation` | 404 `unknown-request` |
| 5 | The body: exactly its `Content-Length` of bytes, JSON, fields, `version` and `request` | 400 `malformed-request` |
| 6 | `project`: absolute, and its canonical root that of an `--allow-project` path | 403 `refused` |
| 7 | `words`, `arguments`, `options` and `supplied`, checked as the daemon checks a native request | 400 `malformed-request` |

- A refusal's body is `{"version": 1, "error": <code>, "message": <text>}`. A daemon that stops closes the listener within 100 ms and before it exits, so a connection after `mara daemon stop` returns is refused. On a connection that it accepted before, a preflight, the refusals of steps 1 to 6, step 7's refusals of the words and of the form of `arguments`, `options` and `supplied`, and the answer of an operation that a browser cannot run are still sent while it stops; a request that passes them is refused with 503 `stopping` before the daemon checks its arguments as a native request's. A read that the daemon admitted before the stop ends without an answer, and so does any request when the daemon exits first; a write's answer is sent before the daemon exits.
- An answer is status 200 with the native operation answer: `version` 1, `pid`, `text` (a JSON string holding what the CLI prints, so the JSON object of [Operations](hosts.mara.md#operations) when `json`), `failed`, `status` (the CLI's exit status) and `work`, the session's work counts ([Measure work and scaling](performance.mara.md#measure-work-and-scaling)). An operation of Mara that a browser cannot run answers so with `unavailable-operation` and no work; words that name no operation are malformed.

## Requirements

---

<a id="01M7BF6GQK5GM340Z7CP4C83B8"></a>

### The first call never waits for the daemon

| Type | Requirement |
| --- | --- |
| ID | REQ-FIRST-CALL-IN-PROCESS |
| Status | Accepted |
| Contributes to | [GOAL-FAST-AT-SCALE](product.mara.md#01M7BF6H5JHS6GZ8CMB98MBTMM) |

A CLI, MCP or Node client that finds no daemon starts one in the background and runs its current request in-process. Later calls use the daemon.

---

<a id="01M7BF6GQSA67MYWBHWA6VYA3E"></a>

### Stale state is never returned as current

| Type | Requirement |
| --- | --- |
| ID | REQ-NEVER-STALE |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

Every request checks the declared inputs on disk. When one has changed, the response waits for the rebuild.

---

<a id="01M7BF6GR0N9J4C8Z5QQ4CSCB7"></a>

### Browsers reach the daemon only when authorized

| Type | Requirement |
| --- | --- |
| ID | REQ-BROWSER-ACCESS-AUTHORIZED |
| Status | Accepted |
| Contributes to | [GOAL-ONE-SOURCE](product.mara.md#01M7BF6H538WCKRHK34YZGH46D) |

The daemon serves browsers over loopback HTTP only, and only requests that carry the session token, come from an allowed origin and target an allowed project.

---

## Decisions

---

<a id="01M7JN4DSHNXYNDSQB08G5PPBF"></a>

### Shorten the idle period in debug builds only

| Type | Decision |
| --- | --- |
| ID | ADR-TEST-IDLE-PERIOD |
| Status | Accepted |
| Enforcement | Structural |

- Only debug builds read `MARA_TEST_IDLE_SECONDS`. The release binary must omit the variable so users always get the configured idle behavior.
- A public idle option would expose a test control. Inspection alone cannot exercise session expiry.

---

<a id="01M7BF6GS1109M3YV9WHTT4XTK"></a>

### Keep caches in memory

| Type | Decision |
| --- | --- |
| ID | ADR-MEMORY-ONLY-CACHES |
| Status | Accepted |
| Justifies | [REQ-WORK-FOLLOWS-CHANGE](performance.mara.md#01M7BF6H3A6YQ43351V9YSV3SQ) |

- **Decision** Keep caches in memory. Rebuilding the document and code indexes takes milliseconds to seconds after a restart.
- **Rejected** A persistent cache on disk.

---

<a id="01M7BF6GS99YFG0VNDCJ1QQRCB"></a>

### Start the daemon on demand and watch by default

| Type | Decision |
| --- | --- |
| ID | ADR-ON-DEMAND-DAEMON |
| Status | Accepted |
| Justifies | [REQ-FIRST-CALL-IN-PROCESS](#01M7BF6GQK5GM340Z7CP4C83B8) |

- **Decision** Clients start the daemon in the background; it watches declared inputs, so the next request is already warm, and exits when idle.
- If a lookup finds no `mara/`, the client treats the daemon as absent for that call. A second lookup could see a directory that startup just created and turn the earlier miss into an error.
- **Rejected** Explicit start only, as in 0.4.0-alpha.1. The CLI never started a daemon, so most calls ran cold.

---

<a id="01M7CMW6Z9MMB1705N02S9CCYG"></a>

### Run one daemon per Mara version

| Type | Decision |
| --- | --- |
| ID | ADR-DAEMON-PER-VERSION |
| Status | Accepted |
| Justifies | [REQ-FIRST-CALL-IN-PROCESS](#01M7BF6GQK5GM340Z7CP4C83B8) |

- Use a lock and socket per build so pinned versions and worktrees can coexist.
- A single daemon forces clients of different versions to restart it. The version alone cannot distinguish local builds.

---

<a id="01M7CQ57T4TYP96W06VB9P2W96"></a>

### Enable browser access only by flags on `daemon start`

| Type | Decision |
| --- | --- |
| ID | ADR-HTTP-BY-FLAG |
| Status | Accepted |
| Justifies | [REQ-BROWSER-ACCESS-AUTHORIZED](#01M7BF6GR0N9J4C8Z5QQ4CSCB7) |

- **Decision** The user turns the listener on and names origins and projects when starting the daemon. Nothing is persisted.
- **Rejected** Allowed origins in the project configuration. A cloned repository could grant a web origin access to itself.

---

<a id="01M893WJ3J77672SERBF6GFCSS"></a>

### Parse requests of browsers with `httparse` on `std::net`

| Type | Decision |
| --- | --- |
| ID | ADR-HTTPARSE-LISTENER |
| Status | Accepted |
| Justifies | [REQ-BROWSER-ACCESS-AUTHORIZED](#01M7BF6GR0N9J4C8Z5QQ4CSCB7) |

- Parse loopback HTTP/1.1 with `httparse` on `std::net` sockets.
- Handwritten header parsing risks disagreements with browsers. A full HTTP server adds unused connection management.

---

<a id="01MAYYPFHQWBGWX8CY11MWR072"></a>

### Read browser requests in Blood as `httparse` does

| Type | Decision |
| --- | --- |
| ID | ADR-PORT-HTTP-HEAD |
| Status | Accepted |
| Justifies | [REQ-BROWSER-ACCESS-AUTHORIZED](#01M7BF6GR0N9J4C8Z5QQ4CSCB7) |

- **Decision** Port the request line and header parsing of `httparse` 1.10.1 to a pure Blood reader. Give it the bytes from one read at a time. Keep header values as bytes and return any bytes already read past the blank line. Rust keeps [its existing reader](#01M893WJ3J77672SERBF6GFCSS).
- **Decision** Keep the limits of 64 KiB and 64 headers. Compare each fragment with Rust, including the read on which Mara accepts the head, refuses it or closes without answering. Check every field and the remaining bytes before using the reader in the [optional listener](#01M7CQ57T4TYP96W06VB9P2W96). The listener keeps its existing timeouts, authorization checks and order of refusal.
- **Why** The reader agreed with Rust on 39,882 inputs in memory. Blood’s `pkg/http` and an independent parser both disagreed with Rust on where a request ended or whether to accept it.
