// Checks `mara mcp` of the Blood port beside the Rust build, on real processes over real pipes
// (docs/distribution.mara.md, ADR-PORT-MCP and ADR-PORT-CALLS).
//
//   dev verify mcp [RUST] [--only PREFIX]
//
// RUST is target/debug/mara by default. The port is built in disposable copies, in both of its
// programs. No operation of the port waits or traps, so a second copy adds mcp/probe.blood, whose
// tool `schema_list` does. Everything else in that copy is the production code. The rows:
//   debug/same/, release/same/    the same bytes to both servers. The answers must have the same bytes
//           in the same order. Only the answers of tools may come later, since calls run at once.
//           Also for servers that start without a standard stream, and for a client that closed the
//           output: whether the session fails, and whether it waits for the end of the input.
//   debug/port/, release/port/    what the port does otherwise: operations that are not ported, and
//           the note on a project of the old format.
//   debug/serving/, release/serving/    what the port promises while calls run, with the expected
//           value written here.
//   success/    the answers of a tool that succeeds, without its text.
//   rust/   what RUST does in the same cases, and where the port differs on purpose
//           (ADR-PORT-REFERENCE-DEFECTS). Kept, so a change shows.
//   control/   a build with a fault in the sources, or changed answers, which the named case must find.
// It prints one JSON array with a row {id, expected, actual} for each case, explains each mismatch on
// stderr, and exits as `dev verify cli` does. Linux only.
//
// Needs Blood, Clang, `flock`, `mkfifo` and the Rust build. Takes 60 s for 250 checks, 8 of them
// controls. `--only PREFIX` picks rows. Writes the rows to target/verify/mcp.json.
//
// @mara verifies ADR-PORT-MCP
// @mara verifies ADR-PORT-CALLS
// @mara verifies REQ-CLI-MCP-PARITY

import { execFileSync, spawn } from "node:child_process";
import { once } from "node:events";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { parseArgs } from "node:util";
import { Copy, DEBUG, RELEASE, RUST_ONLY, without } from "./blood-copy.mjs";
import { cases } from "./cases.mjs";
import {
  call,
  cancel,
  ended,
  initialize,
  line,
  meta,
  refused,
  request,
  sessions,
  VERSIONS,
} from "./mcp/sessions.mjs";
import { checkout, write } from "./support.mjs";

const DEADLINE = 20_000;
/** How many copies are built, and how many cases run, at once. */
const BUILDS = 3;
const PARALLEL = 8;
const ROWS = path.join(checkout, "target/verify/mcp.json");
const SESSION = "blood/mara/mcp/session.blood";
const SERVE = "blood/mara/mcp/serve.blood";
const OPERATIONS = "blood/mara/mcp/operations.blood";
const PROBE = "blood/mara/mcp/probe.blood";
/** Where the copy with the probe calls it. Its guide also traps in a project of the old format. */
const PROBED = [
  [
    "Outcome.of_step(mara.Steps.step(mara.CALL, call_input(call, settings.project.is_none())))",
    "probe_run(call, call_input(call, settings.project.is_none()))",
  ],
  [
    "needs { mara.Steps, mara.Memory, mara.daemon.C, std.os.Libc } {",
    "needs { mara.Steps, mara.Memory, mara.daemon.C, std.os.Libc, std.sys.Fs } {",
  ],
  [
    "    let outcome: Result<",
    "    if probe_answer(operation, given) is .Some(reply) { return reply }\n    let outcome: Result<",
  ],
  [
    "    let found: mara.Found = match input[0]",
    "    assert input[0] != 1\n    let found: mara.Found = match input[0]",
  ],
];
/** Faults in the sources: a name, the file, the text and its replacement, and the case that must find it. */
const FAULTS = [
  [
    "a handshake keeps the version asked for",
    SESSION,
    "{ s.phase = .Handshaken }",
    "{ s.phase = .Handshaken } else if requested > NEWEST_HANDSHAKE { s.phase = .Inline }",
    "a repeated handshake keeps the version given",
  ],
  [
    "a late answer takes a reused ID",
    SESSION,
    "if ticket.number < first { return false }",
    "",
    "a cancelled call does not answer for its ID",
  ],
  [
    "an operation computes outside a step",
    PROBE,
    "Outcome.of_step(mara.Steps.step(mara.CALL, input))",
    "Outcome.Done { reply: answer(input) }",
    "a trap (index) ends only its call",
  ],
  [
    "a trap keeps what its call owned",
    PROBE,
    "    std.sys.Fs.close_quiet(move owned)\n",
    "    if outcome is .Stopped { .. } { let _ = std.os.into_raw(move owned) } else { std.sys.Fs.close_quiet(move owned) }\n",
    "200 traps leave nothing behind",
  ],
  [
    "a cancellation is ignored",
    SESSION,
    "                let _ = s.pending.remove(id)\n                .Wait",
    "                .Wait",
    "a cancelled call that traps gives no answer",
  ],
  [
    "answers are awaited for longer",
    SERVE,
    "= 5 * 1_000_000_000",
    "= 10 * 1_000_000_000",
    "an answer five seconds after the end is dropped",
  ],
  [
    "an answer has its members in another order",
    "blood/mara/mcp/answer.blood",
    '        put_capabilities(mut w)\n        put_server_info(mut w, "serverInfo", release)',
    '        put_server_info(mut w, "serverInfo", release)\n        put_capabilities(mut w)',
    "same/version/2025-06-18",
  ],
];
/** How a shell starts a server without standard streams. */
const CLOSED = {
  "standard input": "<&-",
  "standard output": ">&-",
  "standard error": "2>&-",
  "all streams": "<&- >&- 2>&-",
};
/** One server process. `lines` holds its complete answers in their order. */
class Server {
  constructor([program, args, options]) {
    this.lines = [];
    this.stderr = "";
    this.status = null;
    this.waiting = new Set();
    this.child = spawn(program, args, options);
    let rest = "";
    this.child.stdout.setEncoding("utf8").on("data", (data) => {
      const parts = (rest + data).split("\n");
      rest = parts.pop();
      this.lines.push(...parts);
      this.wake();
    });
    this.child.stderr.on("data", (data) => (this.stderr += data));
    this.child.stdin.on("error", () => {});
    this.child.on("close", (code, signal) => {
      this.status = signal ?? code;
      this.wake();
    });
  }
  wake() {
    this.waiting.forEach((check) => check());
  }
  /** Waits until `done()` or the end of the process, and says whether `done()` holds. */
  until(done, limit = DEADLINE) {
    return new Promise((resolve) => {
      const finish = (value) => {
        clearTimeout(timer);
        this.waiting.delete(check);
        resolve(value);
      };
      const check = () => {
        if (done()) finish(true);
        else if (this.status !== null) finish(false);
      };
      const timer = setTimeout(() => finish(false), limit);
      this.waiting.add(check);
      check();
    });
  }
  send(...messages) {
    for (const message of messages) this.child.stdin.write(ended(message));
  }
  answer(id) {
    return this.lines.find((text) =>
      text.startsWith(`{"jsonrpc":"2.0","id":${JSON.stringify(id)},`),
    );
  }
  answered(id, limit) {
    return this.until(() => this.answer(id) !== undefined, limit);
  }
  async end() {
    this.child.stdin.end();
    if (!(await this.until(() => this.status !== null))) this.child.kill("SIGKILL");
    return this.status;
  }
}

/** What a client that has closed the output sends, and whether it first opens the session. */
const GONE = {
  "no message before the handshake": [false, "{}"],
  "a ping before the handshake": [false, request(1, "ping")],
  initialize: [false, initialize("2025-11-25", 1)],
  "server/discover": [false, request(1, "server/discover", { _meta: meta("2026-07-28") })],
  "no message": [true, "{}"],
  "a ping": [true, request(1, "ping")],
  "a ping and then no message": [true, request(1, "ping"), "{}"],
};

/** Whether the server ends while its input is open after `messages`, its status and whether it failed. */
async function withoutReader(start, [opens, ...messages], waits) {
  const server = new Server(start);
  if (opens) {
    server.send(initialize("2025-11-25"));
    await server.answered(0);
  }
  const closed = once(server.child.stdout, "close");
  server.child.stdout.destroy();
  await closed;
  server.send(...messages);
  // Only a session that goes on takes this long.
  await server.until(() => false, waits);
  const alone = server.status !== null;
  const status = await server.end();
  const failed = server.stderr.startsWith("mara: error[io-error]: the MCP session failed: ");
  return { ended: alone ? "alone" : "after its input", status, failed, silent: !server.stderr };
}

const TOOL_TEXT = /"type":"text","text":"(?:[^"\\]|\\.)*"/;

/**
 * What the server answers to `messages`, whether the session ended by itself, and its status. By
 * default the messages go one by one and all answers but those of tools keep their order. `joined` sends all of them in one write and ends the input, and
 * `fragmented` cuts the same bytes into short writes.
 */
async function transcript(start, messages, way = "paced") {
  const server = new Server(start);
  let alone = false;
  if (way === "paced") {
    for (const [index, message] of messages.entries()) {
      // The `ping` shows that the session goes on. Its answer also paces the messages.
      const same = () =>
        server.lines.filter((text) =>
          text.startsWith(`{"jsonrpc":"2.0","id":${JSON.stringify(message.id)},`),
        ).length;
      const before = same();
      server.send(message, request(`sync-${index}`, "ping"));
      if (!(await server.answered(`sync-${index}`))) break;
      // A call may end after the ping, and a later message may reuse its ID.
      if (message.method === "tools/call") await server.until(() => same() > before);
    }
    alone = server.status !== null;
  } else {
    const bytes = Buffer.concat(messages.map(ended));
    // The last message has no line end, so it is none.
    const sent = Buffer.concat([bytes, Buffer.from(line(request("unfinished", "ping")))]);
    if (way === "joined") server.child.stdin.write(sent);
    for (let at = 0, size = 1; way === "fragmented" && at < sent.length; at += size) {
      size = 1 + ((at * 7) % 61);
      server.child.stdin.write(sent.subarray(at, at + size));
      await new Promise(setImmediate);
    }
  }
  const status = await server.end();
  const ofTool = (text) => text.includes('"result":{') && TOOL_TEXT.test(text);
  // Rust writes the error for a line that is no message at once, and an answer after its handler ran.
  // Which comes first depends on how the lines arrive, unless the client waits for each answer.
  const early = (text) => way !== "paced" && !text.startsWith('{"jsonrpc":"2.0","id":');
  return {
    answers: server.lines.filter((text) => !ofTool(text) && !early(text)),
    withoutId: server.lines.filter(early),
    // Calls run at once, so their answers come in any order.
    tools: server.lines.filter(ofTool).sort(),
    ended: alone ? "alone" : "after its input",
    status,
    failed: server.stderr.startsWith("mara: error[io-error]: the MCP session failed: "),
  };
}

/** `answers` of Rust without the one tool that the port does not have (ADR-PORT-CONVERSION). */
function ofPort({ answers, ...rest }) {
  const name = RUST_ONLY.replace(" ", "_");
  const kept = answers.map((text) => {
    if (!text.includes('"tools":[{')) return text;
    const tool = JSON.parse(text).result.tools.find((each) => each.name === name);
    return without(text, `${JSON.stringify(tool)},`);
  });
  return { answers: kept, ...rest };
}

/** The code and the start of the message of an error, or the text of a tool result. */
const brief = (text) => {
  const { error, result } = JSON.parse(text ?? "{}");
  if (error)
    return [
      error.code,
      error.message.replace(/^(the (?:tool|instructions) stopped: ).+$/s, "$1..."),
    ];
  return result?.content ? result.content[0].text : (result ?? null);
};
const STOPPED = [-32603, "the tool stopped: ..."];
const TRAPS = ["assert", "index", "slice", "overflow"];

/** How many descriptors and children the process of `server` has. */
const owned = ({ child: { pid } }) => [
  fs.readdirSync(`/proc/${pid}/fd`).length,
  fs
    .readdirSync(`/proc/${pid}/task`)
    .flatMap((task) =>
      fs.readFileSync(`/proc/${pid}/task/${task}/children`, "utf8").split(" ").filter(Boolean),
    ).length,
];

/** What the transport promises while calls run, with the expected value of each. */
function serving(start, directory, legacy) {
  fs.mkdirSync(directory);
  const pipe = (name) => {
    const file = path.join(directory, name);
    execFileSync("mkfifo", [file]);
    // Open at both ends, so that readers wait until `release`.
    let descriptor = fs.openSync(file, "r+");
    const release = () => {
      if (descriptor === null) return;
      fs.closeSync(descriptor);
      descriptor = null;
      // A call that opens the pipe only now waits for its other end again.
      const timer = setInterval(() => {
        try {
          fs.closeSync(fs.openSync(file, fs.constants.O_WRONLY | fs.constants.O_NONBLOCK));
        } catch (error) {
          if (error.code !== "ENXIO") clearInterval(timer);
        }
      }, 5).unref();
    };
    return { file, release };
  };
  const open = async () => {
    const server = new Server(start);
    server.send(initialize("2025-11-25"));
    await server.answered(0);
    return server;
  };
  const order = (server) => server.lines.slice(1).map((text) => JSON.parse(text).id);
  return {
    "a repeated handshake keeps the version given": [
      ["2025-11-25", {}, 0],
      async () => {
        const server = await open();
        server.send(initialize("2099-01-01", 1), request(2, "ping"));
        await server.answered(2);
        return [
          JSON.parse(server.answer(1)).result.protocolVersion,
          brief(server.answer(2)),
          await server.end(),
        ];
      },
    ],
    "messages sent at once are answered in the order of their lines": [
      [[1, -32600, 2, 2, 3], 0],
      async () => {
        const server = await open();
        server.send(...[1, null, 2, 2, 3].map((id) => (id === null ? {} : request(id, "ping"))));
        await server.answered(3);
        const answers = server.lines.slice(1).map((text) => JSON.parse(text));
        return [answers.map(({ id, error }) => id ?? error.code), await server.end()];
      },
    ],
    "a cancelled call does not answer for its ID": [
      [["ping"], '{"tag":"new"}', 0],
      async () => {
        const server = await open();
        const [old, reused] = [pipe("late-old"), pipe("late-new")];
        server.send(
          call(7, { hold: old.file }),
          cancel(7),
          call(7, { hold: reused.file, tag: "new" }),
        );
        old.release();
        // Longer than the released call takes. The other one is still held.
        await server.answered(7, 500);
        server.send(request("ping", "ping"));
        await server.answered("ping");
        const early = order(server);
        reused.release();
        await server.answered(7);
        return [
          early,
          JSON.stringify({ tag: JSON.parse(brief(server.answer(7))).tag }),
          await server.end(),
        ];
      },
    ],
    ...Object.fromEntries(
      TRAPS.map((trap) => [
        `a trap (${trap}) ends only its call`,
        [
          [STOPPED, {}, '{"tag":2}', '{"tag":3}', 0],
          async () => {
            const server = await open();
            const held = pipe(`peer-${trap}`);
            server.send(call("peer", { hold: held.file, tag: 3 }), call(1, { trap }));
            await server.answered(1, 3000);
            server.send(request("ping", "ping"), call(2, { tag: 2 }));
            await server.answered(2, 3000);
            held.release();
            await server.answered("peer", 3000);
            const peer = brief(server.answer("peer"));
            const tagged =
              typeof peer === "string" ? JSON.stringify({ tag: JSON.parse(peer).tag }) : peer;
            return [
              brief(server.answer(1)),
              brief(server.answer("ping")),
              brief(server.answer(2)),
              tagged,
              await server.end(),
            ];
          },
        ],
      ]),
    ),
    "200 traps leave nothing behind": [
      [200, 200, [0, 0], 0],
      async () => {
        const server = await open();
        let [stopped, done] = [0, 0];
        const round = async (at) => {
          const ids = Array.from({ length: 8 }, (_, index) => `${at}-${index}`);
          server.send(
            ...ids.map((id, index) =>
              call(id, index % 2 ? { tag: id } : { trap: TRAPS[(at + index / 2) % 4] }),
            ),
          );
          await Promise.all(ids.map((id) => server.answered(id, 3000)));
          for (const [index, id] of ids.entries()) {
            const answer = brief(server.answer(id));
            if (index % 2) done += answer === JSON.stringify({ tag: id });
            else stopped += JSON.stringify(answer) === JSON.stringify(STOPPED);
          }
        };
        await round("0");
        [stopped, done] = [0, 0];
        const before = owned(server);
        for (let at = 1; at <= 50; at += 1) await round(at);
        const after = owned(server);
        return [
          stopped,
          done,
          after.map((count, index) => count - before[index]),
          await server.end(),
        ];
      },
    ],
    "a cancelled call that traps gives no answer": [
      [["ping", 2], 0],
      async () => {
        const server = await open();
        const held = pipe("trapped");
        server.send(
          call(1, { hold: held.file, trap: "assert" }),
          cancel(1),
          request("ping", "ping"),
        );
        await server.answered("ping");
        held.release();
        await server.answered(1, 500);
        server.send(call(2, {}));
        await server.answered(2);
        return [order(server), await server.end()];
      },
    ],
    "a trap after the end of the input is answered": [
      [STOPPED, 0],
      async () => {
        const server = await open();
        const held = pipe("trapped-end");
        server.send(call(1, { hold: held.file, trap: "assert" }));
        server.child.stdin.end();
        setTimeout(held.release, 300);
        const status = await server.end();
        return [brief(server.answer(1)), status];
      },
    ],
    "instructions that trap refuse only the handshake": [
      [[-32603, "the instructions stopped: ..."], {}, [], 0],
      async () => {
        const server = new Server(at(start, legacy));
        server.send(
          initialize("2025-11-25"),
          request(1, "ping"),
          request(2, "prompts/list", { _meta: meta("2026-07-28") }),
        );
        await server.answered(2);
        return [
          brief(server.answer(0)),
          brief(server.answer(1)),
          brief(server.answer(2))?.prompts,
          await server.end(),
        ];
      },
    ],
    "a held call delays nothing": [
      [["ping", 2, 1], 0],
      async () => {
        const server = await open();
        const held = pipe("busy");
        server.send(call(1, { hold: held.file }), request("ping", "ping"));
        await server.answered("ping");
        server.send(call(2, {}));
        await server.answered(2);
        held.release();
        await server.answered(1);
        return [order(server), await server.end()];
      },
    ],
    "two calls with one ID share the first answer": [
      [["ping", 1, "last"], '{"tag":"second"}', 0],
      async () => {
        const server = await open();
        const [first, second] = [pipe("one"), pipe("two")];
        server.send(
          call(1, { hold: first.file, tag: "first" }),
          call(1, { hold: second.file, tag: "second" }),
          request("ping", "ping"),
        );
        await server.answered("ping");
        second.release();
        await server.answered(1);
        first.release();
        // Longer than the other call takes.
        await server.until(() => server.lines.length > 3, 500);
        server.send(request("last", "ping"));
        await server.answered("last");
        return [
          order(server),
          JSON.stringify({ tag: JSON.parse(brief(server.answer(1))).tag }),
          await server.end(),
        ];
      },
    ],
    "a cancelled call gives no answer and its ID is free": [
      [["ping", 1, 3], '{\\"tag\\":1}', 0],
      async () => {
        const server = await open();
        const held = pipe("cancelled");
        server.send(call(1, { hold: held.file }), cancel(1, "r"), request("ping", "ping"));
        server.send(call("dropped", { hold: held.file }), cancel("dropped"));
        await server.answered("ping");
        server.send(call(1, { tag: 1 }));
        await server.answered(1);
        held.release();
        server.send(call(3, {}));
        await server.answered(3);
        const text = server.answer(1).match(/"text":"((?:[^"\\]|\\.)*)"/)[1];
        return [order(server), text, await server.end()];
      },
    ],
    "an answer after the end of the input is sent": [
      [[1], 0],
      async () => {
        const server = await open();
        const held = pipe("drained");
        server.send(call(1, { hold: held.file }));
        server.child.stdin.end();
        setTimeout(held.release, 500);
        const status = await server.end();
        return [order(server), status];
      },
    ],
    "an answer five seconds after the end is dropped": [
      [[], 0],
      async () => {
        const server = await open();
        const held = pipe("late");
        server.send(call(1, { hold: held.file }));
        server.child.stdin.end();
        setTimeout(held.release, 6000);
        const status = await server.end();
        return [order(server), status];
      },
    ],
    "a message may arrive byte by byte": [
      [["é", "next"], 0],
      async () => {
        const server = await open();
        for (const byte of Buffer.from(`${line(request("é", "ping"))}\r\n`)) {
          server.child.stdin.write(Buffer.of(byte));
          await new Promise(setImmediate);
        }
        await server.answered("é");
        server.send(request("next", "ping"));
        await server.answered("next");
        return [order(server), await server.end()];
      },
    ],
    "a client that does not read still sends": [
      [true, 40_000, 0],
      async () => {
        const server = await open();
        server.child.stdout.pause();
        const messages = Array.from(
          { length: 40_000 },
          (_, id) => `${line(request(id + 1, "ping"))}\n`,
        ).join("");
        const sent = await new Promise((resolve) => {
          const timer = setTimeout(() => resolve(false), DEADLINE);
          server.child.stdin.write(messages, () => (clearTimeout(timer), resolve(true)));
        });
        server.child.stdout.resume();
        await server.until(() => server.lines.length > 40_000);
        return [
          sent,
          order(server).filter((id, index) => id === index + 1).length,
          await server.end(),
        ];
      },
    ],
    "a client that closed its input ends the session with its output": [
      0,
      async () => {
        const server = await open();
        server.child.stdout.destroy();
        server.send(request(1, "ping"), call(2, {}), request(3, "tools/list"));
        return server.end();
      },
    ],
    "more calls than workers wait without delaying a message": [
      [true, 600, 0],
      async () => {
        const server = await open();
        const held = pipe("many");
        server.send(
          ...Array.from({ length: 600 }, (_, id) => call(id + 1, { hold: held.file })),
          request("ping", "ping"),
        );
        const early = (await server.answered("ping")) && server.lines.length === 2;
        held.release();
        await server.until(() => server.lines.length === 602);
        return [early, new Set(order(server)).size - 1, await server.end()];
      },
    ],
  };
}

/** What the Rust server does with calls that wait, and where the port is held to the contract instead. */
function recorded(rust, directory) {
  const [program, args, options] = rust;
  const project = (name, file) => {
    const root = path.join(directory, name);
    fs.mkdirSync(path.join(root, "docs"), { recursive: true });
    execFileSync(program, ["project", "init"], { ...options, cwd: root });
    if (file) fs.writeFileSync(path.join(root, "docs/a.mara.md"), file);
    return root;
  };
  const start = async (cwd) => {
    const server = new Server([program, args, { ...options, cwd }]);
    server.send(initialize("2025-11-25"));
    await server.answered(0);
    return server;
  };
  /** Holds the lock that a write of `root` waits for (`WriteLock` in crates/mara/src/write.rs). */
  const hold = async (root) => {
    const child = spawn("flock", [path.join(root, ".mara"), "sh", "-c", "echo held; read line"], {
      stdio: ["pipe", "pipe", "inherit"],
    });
    await new Promise(
      (resolve, reject) => child.stdout.once("data", resolve) && child.once("error", reject),
    );
    return () => child.stdin.end("go\n");
  };
  const create = (id, root, title) =>
    request(id, "tools/call", {
      name: "item_create",
      arguments: {
        project: root,
        type: "goal",
        path: "docs/a.mara.md",
        title,
        body: "Text.",
        field: ["status=draft"],
      },
    });
  return {
    "a repeated handshake keeps the version asked for": [
      ["2025-11-25", [-32601, "ping"], 0],
      async () => {
        const server = await start(project("repeated"));
        server.send(initialize("2099-01-01", 1));
        await server.answered(1);
        server.send(request(2, "ping"));
        await server.answered(2);
        return [
          JSON.parse(server.answer(1)).result.protocolVersion,
          brief(server.answer(2)),
          await server.end(),
        ];
      },
    ],
    "a cancelled call answers for its ID, and the new call never does": [
      ["GOAL-OLD", 1, "written", 0],
      async () => {
        const [first, second] = [project("old"), project("new")];
        const server = await start(first);
        const [releaseFirst, releaseSecond] = [await hold(first), await hold(second)];
        server.send(create(7, first, "Old"), cancel(7));
        server.send(create(7, second, "New"));
        releaseFirst();
        await server.answered(7);
        const early = JSON.parse(brief(server.answer(7))).item.id;
        releaseSecond();
        const status = await server.end();
        const written = fs.existsSync(path.join(second, "docs/a.mara.md")) ? "written" : "missing";
        return [
          early,
          server.lines.filter((text) => text.includes('"id":7,')).length,
          written,
          status,
        ];
      },
    ],
    "two calls with one ID share the first answer": [
      ["GOAL-NEW", 1, "written", 0],
      async () => {
        const [first, second] = [project("shared-old"), project("shared-new")];
        const server = await start(first);
        const [releaseFirst, releaseSecond] = [await hold(first), await hold(second)];
        server.send(create(7, first, "Old"), create(7, second, "New"));
        releaseSecond();
        await server.answered(7);
        const early = JSON.parse(brief(server.answer(7))).item.id;
        releaseFirst();
        const status = await server.end();
        const written = fs.existsSync(path.join(first, "docs/a.mara.md")) ? "written" : "missing";
        return [
          early,
          server.lines.filter((text) => text.includes('"id":7,')).length,
          written,
          status,
        ];
      },
    ],
    ...Object.fromEntries(
      [
        ["an answer after the end of the input is sent", 500, 1],
        ["an answer five seconds after the end is dropped", 6000, 0],
      ].map(([name, delay, count]) => [
        name,
        [
          [count, 0],
          async () => {
            const root = project(`end-${delay}`);
            const server = await start(root);
            const release = await hold(root);
            server.send(create(1, root, "Late"));
            server.child.stdin.end();
            setTimeout(release, delay);
            const status = await server.end();
            return [server.lines.length - 1, status];
          },
        ],
      ]),
    ),
    "a panic in a tool ends only its call": [
      [STOPPED, true, 0],
      async () => {
        const item = "| Type | Goal |\n| --- | --- |\n| ID | GOAL-A |\n| Status | Draft |\n";
        const server = await start(
          project("panic", `<a id="01M7D8DZ2663WP3A0300000001"></a>\n\n## A\n\n${item}\nEnds in é`),
        );
        server.send(
          request(1, "tools/call", { name: "item_delete", arguments: { item: "GOAL-A" } }),
        );
        await server.answered(1);
        server.send(call(2, {}));
        await server.answered(2);
        return [
          brief(server.answer(1)),
          typeof brief(server.answer(2)) === "string",
          await server.end(),
        ];
      },
    ],
  };
}

/** The same start of a server in another directory, with other arguments after `mcp`. */
const at = ([program, args, options], cwd, more = []) => [
  program,
  [...args, ...more],
  { ...options, cwd },
];

/** Projects of every kind that the instructions depend on: a directory, and the options of the server. */
function places(scratch) {
  const root = path.join(scratch, "places");
  const { files } = cases.find(({ id }) => id === "convert");
  write(root, {
    "project/.mara/config.toml": "",
    "project/deep/er/file": "",
    "both/.mara/config.toml": "",
    "both/.mara/project.toml": "",
    "neither/.mara/other": "",
    "file/.mara": "",
    "link/.mara": { link: "../project/.mara" },
    "link/below/file": "",
    linked: { link: "project" },
  });
  write(path.join(root, "legacy"), files);
  fs.mkdirSync(path.join(root, "legacy/below"));
  const odd = Buffer.concat([Buffer.from(`${root}/project/`), Buffer.of(0xff)]);
  fs.mkdirSync(odd);
  const found = {
    project: ["project"],
    below: ["project/deep/er"],
    both: ["both"],
    neither: ["neither"],
    "a file": ["file"],
    "a link": ["link"],
    "below a link": ["link/below"],
    none: ["."],
  };
  for (const [name, given] of Object.entries({
    named: "project",
    "a linked one": "linked",
    "not a project": "neither",
    below: "project/deep",
    missing: "missing",
    "of a file": "project/deep/er/file",
    "below a file": "project/deep/er/file/x",
    "with a link": "link",
    empty: "",
    "here, a project": "project/.",
  }))
    found[`--project ${name}`] = [".", ["--project", given]];
  const legacy = {
    legacy: ["legacy"],
    "below a legacy one": ["legacy/below"],
    "--project legacy": [".", ["--project", "legacy"]],
  };
  const full = (kinds) =>
    Object.fromEntries(
      Object.entries(kinds).map(([name, [cwd, more]]) => [name, [path.join(root, cwd), more]]),
    );
  return { same: full(found), legacy: full(legacy), odd };
}

const { values, positionals } = parseArgs({
  allowPositionals: true,
  options: { only: { type: "string", default: "" } },
});
if (positionals.length > 1) {
  console.error("usage: node reference/mcp.mjs [RUST] [--only PREFIX]");
  process.exit(2);
}
const reference = path.resolve(positionals[0] ?? path.join(checkout, "target/debug/mara"));
const temporary = process.env.TMPDIR || path.join(os.homedir(), ".tmp");
fs.mkdirSync(temporary, { recursive: true, mode: 0o700 });
const scratch = fs.realpathSync(fs.mkdtempSync(path.join(temporary, "mara-mcp-")));
try {
  const [project, home] = ["project", "home"].map((name) => path.join(scratch, name));
  fs.mkdirSync(project);
  fs.mkdirSync(home);
  const options = {
    cwd: project,
    env: { HOME: home, TMPDIR: home, MARA_NO_DAEMON: "1", PATH: process.env.PATH },
  };
  execFileSync(reference, ["project", "init"], options);
  const start = (program) => [program, ["mcp"], options];
  const rust = start(reference);

  // Each copy is built once, when a chosen row first needs it, and no more than BUILDS at once.
  const builds = new Map();
  let free = BUILDS;
  const turns = [];
  const built = (name, args, change = () => {}) => {
    const key = `${name} ${args[1]}`;
    if (!builds.has(key)) {
      const before = [...builds]
        .filter(([other]) => other.startsWith(`${name} `))
        .map(([, build]) => build.catch(() => {}));
      builds.set(
        key,
        (async () => {
          // Runs in one checkout take turns.
          await Promise.all(before);
          if (free) free -= 1;
          else await new Promise((resolve) => turns.push(resolve));
          try {
            // Each with a cache of its own: builds at once that share one can fail, since one replaces an
            // object that another reads.
            const copy = copies.get(name) ?? new Copy(path.join(scratch, "copies", name), "source");
            if (!copies.has(name)) change(copy);
            copies.set(name, copy);
            return start(await copy.build(args));
          } finally {
            if (turns.length) turns.shift()();
            else free += 1;
          }
        })(),
      );
    }
    return builds.get(key);
  };
  const copies = new Map();
  const probed = (copy) => {
    copy.add(PROBE, fs.readFileSync(path.join(import.meta.dirname, "mcp/probe.blood"), "utf8"));
    for (const [from, to] of PROBED) copy.edit(OPERATIONS, from, to);
  };
  const faulty =
    ([, file, from, to]) =>
    (copy) => {
      probed(copy);
      copy.edit(file, from, to);
    };

  const all = sessions();
  const wayOf = (name) => name.match(/^(joined|fragmented)\//)?.[1];
  const asked = new Map();
  const ofRust = (name) => {
    if (!asked.has(name)) asked.set(name, transcript(rust, all[name], wayOf(name)).then(ofPort));
    return asked.get(name);
  };
  const { same, legacy, odd } = places(scratch);
  const directory = () => path.join(fs.mkdtempSync(path.join(scratch, "case.")), "pipes");
  const handshake = [
    request(0, "server/discover", { _meta: meta("2026-07-28") }),
    initialize("2025-11-25", 1),
    request(2, "tools/list"),
    refused(3, { project: "." }),
  ];
  const names = Object.keys(serving(null, directory()));

  const work = [];
  const add = (id, run) => work.push([id, run]);
  // The cases that take longest come first.
  for (const fault of FAULTS)
    add(`control/${fault[0]}`, async () => {
      const program = await built(fault[0].replaceAll(" ", "-"), DEBUG, faulty(fault));
      let [expected, actual] = [];
      if (fault[4].startsWith("same/")) {
        const name = fault[4].slice("same/".length);
        [expected, actual] = [
          await ofRust(name),
          await transcript(program, all[name], wayOf(name)),
        ];
      } else {
        const [value, run] = serving(program, directory(), legacy.legacy[0])[fault[4]];
        [expected, actual] = [value, await run()];
      }
      return {
        expected: "found",
        actual: JSON.stringify(expected) === JSON.stringify(actual) ? "missed" : "found",
      };
    });
  for (const [mode, args] of Object.entries({ debug: DEBUG, release: RELEASE })) {
    for (const name of names)
      add(`${mode}/serving/${name}`, async () => {
        const [expected, run] = serving(
          await built("probe", args, probed),
          directory(),
          legacy.legacy[0],
        )[name];
        return { expected, actual: await run() };
      });
    const port = () => built("port", args);
    for (const name of Object.keys(all))
      add(`${mode}/same/${name}`, async () => ({
        expected: await ofRust(name),
        actual: await transcript(await port(), all[name], wayOf(name)),
      }));
    for (const [name, [cwd, more]] of Object.entries(same))
      add(`${mode}/same/instructions/${name}`, async () => ({
        expected: ofPort(await transcript(at(rust, cwd, more), handshake)),
        actual: await transcript(at(await port(), cwd, more), handshake),
      }));
    // Node.js cannot name this directory, so a shell enters it.
    add(`${mode}/same/instructions/below a name that is no UTF-8`, async () => {
      const entered = ([program, args, settings]) => [
        "bash",
        [
          "-c",
          `cd "$0"/$'\\xff' && exec "$@"`,
          path.dirname(odd.toString("latin1")),
          program,
          ...args,
        ],
        settings,
      ];
      return {
        expected: ofPort(await transcript(entered(rust), handshake)),
        actual: await transcript(entered(await port()), handshake),
      };
    });
    for (const [name, given] of Object.entries(GONE))
      add(`${mode}/same/closed by the client/${name}`, async () => {
        const waits = name === "a ping" ? 2000 : DEADLINE;
        return {
          expected: await withoutReader(rust, given, waits),
          actual: await withoutReader(await port(), given, waits),
        };
      });
    for (const [name, closed] of Object.entries(CLOSED)) {
      const without = ([program, args, settings]) => [
        "bash",
        ["-c", `exec "$@" ${closed}`, "bash", program, ...args],
        settings,
      ];
      add(`${mode}/same/closed/${name}`, async () => ({
        expected: ofPort(await transcript(without(rust), handshake, "joined")),
        actual: await transcript(without(await port()), handshake, "joined"),
      }));
    }
    for (const [name, [cwd, more]] of Object.entries(legacy))
      add(`${mode}/port/instructions/${name}`, async () => {
        const { answers } = await transcript(at(await port(), cwd, more), [
          initialize("2025-11-25"),
        ]);
        const { instructions } = JSON.parse(answers[0]).result;
        return {
          expected: [true, true, false],
          actual: [
            instructions.startsWith("This is a Mara 0.3.0 project"),
            instructions.includes("the Rust build's `mara project convert`"),
            instructions.includes("# Mara workflow"),
          ],
        };
      });
    add(`${mode}/port/operations`, async () => {
      const server = new Server(await port());
      server.send(
        initialize("2025-11-25"),
        call(1, {}),
        request(2, "tools/call", { name: RUST_ONLY.replace(" ", "_") }),
      );
      await Promise.all([server.answered(1), server.answered(2)]);
      const error = {
        code: "unavailable-operation",
        message: "this build in Blood does not run `schema list` yet; use the Rust build",
        diagnostics: [],
      };
      const result = {
        content: [{ type: "text", text: JSON.stringify({ format_version: 1, error }) }],
        isError: true,
      };
      return {
        expected: [
          JSON.stringify({ jsonrpc: "2.0", id: 1, result }),
          [-32602, "unknown tool `project_convert`"],
          0,
        ],
        actual: [server.answer(1), brief(server.answer(2)), await server.end()],
      };
    });
  }
  for (const version of VERSIONS)
    add(`success/${version}`, async () => {
      const messages =
        version === "2026-07-28"
          ? [call(1, {}, { _meta: meta(version) })]
          : [initialize(version), call(1, {})];
      const answers = async (program) => {
        const { tools } = await transcript(program, messages);
        return tools.map((text) => text.replace(TOOL_TEXT, '"type":"text","text":"..."'));
      };
      const [expected, actual] = [
        await answers(rust),
        await answers(await built("probe", RELEASE, probed)),
      ];
      return { expected: [1, ...expected], actual: [actual.length, ...actual] };
    });
  fs.mkdirSync(path.join(scratch, "rust"));
  for (const [name, [expected, run]] of Object.entries(recorded(rust, path.join(scratch, "rust"))))
    add(`rust/${name}`, async () => ({ expected, actual: await run() }));
  // These need no probe, so Rust must keep the same promise.
  for (const name of [
    "a message may arrive byte by byte",
    "a client that does not read still sends",
    "a client that closed its input ends the session with its output",
  ])
    add(`rust/${name}`, async () => {
      const [expected, run] = serving(rust, directory())[name];
      return { expected, actual: await run() };
    });
  add("control/two answers that change places", async () => {
    const one = await ofRust("joined/session");
    const [first, second, ...rest] = one.answers;
    return {
      expected: "found",
      actual:
        JSON.stringify(one.answers) === JSON.stringify([second, first, ...rest])
          ? "missed"
          : "found",
    };
  });

  const chosen = work.filter(([id]) => id.startsWith(values.only));
  const rows = Array.from({ length: chosen.length });
  let next = 0;
  const take = async () => {
    while (next < chosen.length) {
      const index = next++;
      const [id, run] = chosen[index];
      rows[index] = { id, ...(await run()) };
    }
  };
  const ends = await Promise.allSettled(Array.from({ length: PARALLEL }, take));
  const broken = ends.find(({ status }) => status === "rejected");
  if (broken) throw broken.reason;
  const text = `[\n${rows.map((row) => JSON.stringify(row)).join(",\n")}\n]`;
  if (!values.only) {
    fs.mkdirSync(path.dirname(ROWS), { recursive: true });
    fs.writeFileSync(ROWS, `${text}\n`);
  }
  console.log(text);
  const wrong = rows.filter((row) => JSON.stringify(row.expected) !== JSON.stringify(row.actual));
  for (const { id, expected, actual } of wrong) {
    console.error(`${id}:`);
    const [left, right] = [expected, actual].map((value) => [
      ...(value?.answers ?? []),
      ...(value?.tools ?? []),
    ]);
    const differs = left.findIndex((each, index) => each !== right[index]);
    if (differs >= 0 || right.length > left.length) {
      const index = differs < 0 ? left.length : differs;
      console.error(
        `  answer ${index} of ${left.length} and ${right.length}\n    RUST: ${left[index]?.slice(0, 400)}\n    port: ${right[index]?.slice(0, 400)}`,
      );
    }
    const short = (value) =>
      JSON.stringify(
        value?.answers
          ? { ...value, answers: value.answers.length, tools: value.tools.length }
          : value,
      );
    console.error(`  expected ${short(expected)}\n  actual   ${short(actual)}`);
  }
  console.error(`${rows.length - wrong.length} of ${rows.length} rows match`);
  process.exitCode = wrong.length || !rows.length ? 1 : 0;
} catch (error) {
  console.error(error);
  process.exitCode = 2;
} finally {
  fs.rmSync(scratch, { recursive: true, force: true });
}
