// Checks the MCP server of the Blood port on real processes: blood/mcp_fixture serves the production
// session and transport with operations that echo, wait and trap, built as Mara will be, from
// disposable copies of the sources.
//
//   dev exec node reference/mcp.mjs REFERENCE [--only PREFIX]
//
// REFERENCE is a `mara` executable of the Rust build. The rows:
//   same/   the same lines to both servers. The text of a tool result is not compared.
//   rust/   what REFERENCE does where the port differs on purpose (ADR-PORT-REFERENCE-DEFECTS), and
//           what a real panic in one of its tools leaves (ADR-PORT-CALLS). Kept, so a change shows.
//   debug/, release/   what the port promises, on each build, with the expected value written here.
//   fault/  a build with a fault in the sources, which the named case must find.
// It prints one JSON array with a row {id, expected, actual} for each case, explains each mismatch
// on stderr, and exits with 0 only when every row matches, 1 on a mismatch and 2 on a broken setup.
// Linux only.
//
// @mara verifies ADR-PORT-MCP
// @mara verifies ADR-PORT-CALLS

import { execFile, execFileSync, spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { parseArgs, promisify } from "node:util";
import { copyWorkspace } from "./blood-workspace.mjs";
import { checkout } from "./support.mjs";

const DEADLINE = 20_000;
const VERSION = "io.modelcontextprotocol/protocolVersion";
const CAPABILITIES = "io.modelcontextprotocol/clientCapabilities";
const SESSION = "blood/mara/mcp/session.blood";
const SERVE = "blood/mara/mcp/serve.blood";
/** Faults in the sources: a name, the file, the text and its replacement, and the case that must find it. */
const FAULTS = [
  ["a handshake keeps the version asked for", SESSION, "{ s.phase = .Handshaken }", "{ s.phase = .Handshaken } else if requested > NEWEST_HANDSHAKE { s.phase = .Inline }", "a repeated handshake keeps the version given"],
  ["a late answer takes a reused ID", SESSION, "if ticket.number < first { return false }", "", "a cancelled call does not answer for its ID"],
  ["an operation computes outside a step", "blood/mcp_fixture/operations.blood", "mara.mcp.Outcome.of_step(Steps.step(RUN, std.bytes.of_str(std.json.encode(call.arguments))))", "mara.mcp.Outcome.Done { reply: answer(std.bytes.of_str(std.json.encode(call.arguments))) }", "a trap (index) ends only its call"],
  ["a trap keeps what its call owned", "blood/mcp_fixture/operations.blood", "        std.sys.Fs.close_quiet(move owned)\n", "        if outcome is .Stopped { .. } { let _ = std.os.into_raw(move owned) } else { std.sys.Fs.close_quiet(move owned) }\n", "200 traps leave nothing behind"],
  ["a cancellation is ignored", SESSION, "                let _ = s.pending.remove(id)\n                .Wait", "                .Wait", "a cancelled call that traps gives no answer"],
  ["answers are awaited for longer", SERVE, "= 5 * 1_000_000_000", "= 10 * 1_000_000_000", "an answer five seconds after the end is dropped"],
];
const VERSIONS = ["2024-11-05", "2025-03-26", "2025-06-18", "2025-11-25", "2026-07-28"];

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
    for (const check of [...this.waiting]) check();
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
    for (const message of messages) this.child.stdin.write(`${line(message)}\n`);
  }
  answer(id) {
    return this.lines.find((text) => text.startsWith(`{"jsonrpc":"2.0","id":${JSON.stringify(id)},`));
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

const line = (message) => (typeof message === "string" ? message : JSON.stringify(message));
const request = (id, method, params) => ({ jsonrpc: "2.0", id, method, params });
const client = { name: "check", version: "1" };
const initialize = (protocolVersion, id = 0) =>
  request(id, "initialize", { protocolVersion, capabilities: {}, clientInfo: client });
const meta = (version, capabilities = {}) => ({ [VERSION]: version, [CAPABILITIES]: capabilities });
const call = (id, args, extra) => request(id, "tools/call", { name: "schema_list", arguments: args, ...extra });
const cancel = (requestId, reason) => ({ jsonrpc: "2.0", method: "notifications/cancelled", params: { requestId, reason } });

/** The answers to `messages` in a fixed order, whether the session ended by itself, and its status. */
async function transcript(start, messages) {
  const server = new Server(start);
  for (const [index, message] of messages.entries()) {
    // The `ping` shows that the session goes on. Its answer also paces the messages.
    server.send(message, request(`sync-${index}`, "ping"));
    if (!(await server.answered(`sync-${index}`))) break;
  }
  const alone = server.status !== null;
  const status = await server.end();
  return {
    // Answers to requests that run at once come in any order. The text of a tool is not the session's.
    answers: server.lines
      .map((text) => text.replace(/"type":"text","text":"(?:[^"\\]|\\.)*"/, '"type":"text","text":"..."'))
      .sort(),
    ended: alone ? "alone" : "after its input",
    status,
    failed: server.stderr.startsWith("mara: error[io-error]: the MCP session failed: "),
  };
}

/** Requests whose forms the typed readers of rmcp accept, and values that can take a field's place. */
const ODD = [null, true, 0, -1, 1.5, "", "x", [], [null], [{}], {}, { a: 1 }, { a: {} }, { a: "b" }];
const FORMS = [
  ["initialize", { protocolVersion: "2025-11-25", capabilities: { experimental: { a: {} }, extensions: { a: {} }, roots: { listChanged: true }, sampling: { tools: {}, context: {} }, elicitation: { form: { schemaValidation: true }, url: {} } }, clientInfo: { name: "c", title: "t", version: "1", description: "d", icons: [{ src: "s", mimeType: "m", sizes: ["1x1"], theme: "dark" }], websiteUrl: "w" } }],
  ["tools/call", { name: "schema_list", arguments: {}, inputResponses: {}, requestState: "s", _meta: { progressToken: 1 } }],
  ["completion/complete", { ref: { type: "ref/prompt", name: "p", title: "t" }, argument: { name: "a", value: "v" }, context: { arguments: { a: "b" } } }],
  ["completion/complete", { ref: { type: "ref/resource", uri: "u" }, argument: { name: "a", value: "v" } }],
  ["tools/list", { cursor: "c", _meta: {} }],
  ["prompts/list", { _meta: meta("2026-07-28", { roots: { listChanged: true }, elicitation: { form: {} } }) }],
  ["server/discover", { _meta: meta("2026-07-28") }],
];

/** Other encodings that serde may accept: a variant as an object, by its number or in a list. */
const ENCODINGS = [
  ...['{"light":null}', '{"dark":{}}', '{"light":1}', '{"light":[]}', '{"light":null,"dark":null}', "0"].map((theme) => ["initialize", `{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"c","version":"1","icons":[{"src":"s","theme":${theme}}]}}`]),
  ...['[0,"u"]', '[1,"p",null]', '[1,"p"]', '["ref/prompt","p",null,1]', '{"type":1,"name":"p"}', '{"type":0,"name":"p"}', '{"type":2,"uri":"u"}', '{"type":1.0,"name":"p"}', '{"type":-0,"uri":"u"}', '{"type":"ref/prompt","name":"p","uri":"u","uri":"u"}', '{"type":"ref/prompt","type":"ref/prompt","name":"p"}', '{"type":"ref/resource","uri":"u","name":1}'].map((ref) => ["completion/complete", `{"ref":${ref},"argument":{"name":"a","value":"v"}}`]),
];

/** Every document that differs from `value` in one place: another value, a list, or a field twice. */
function* variants(value) {
  for (const other of ODD) yield JSON.stringify(other);
  if (Array.isArray(value)) {
    for (const [index, item] of value.entries())
      for (const inner of variants(item))
        yield `[${value.map((each, at) => (at === index ? inner : JSON.stringify(each))).join()}]`;
  } else if (value && typeof value === "object") {
    const fields = Object.entries(value).map(([key, item]) => [JSON.stringify(key), JSON.stringify(item)]);
    const object = (list) => `{${list.map(([key, text]) => `${key}:${text}`).join()}}`;
    yield `[${fields.map(([, text]) => text).join()}]`;
    yield object([...fields, ['"other"', "1"]]);
    for (const [index, [key, text]] of fields.entries()) {
      yield object(fields.filter((_, at) => at !== index));
      yield object([...fields, [key, text]]);
      for (const inner of variants(Object.values(value)[index]))
        yield object(fields.map((field, at) => (at === index ? [key, inner] : field)));
    }
  }
}

const envelopes = [
  ...["null", "0", "1.0", "-0", "-0.0", "1e2", "1.5", "true", "[]", "{}", '""', '"a\\u0000\\b\\f\\u007f\\ud83d\\ude00/"', "9223372036854775807", "9223372036854775808", "-9223372036854775808", "-9223372036854775809", "9007199254740991.0", "9007199254740992.0", "1e400"].map((id) => `{"jsonrpc":"2.0","id":${id},"method":"ping"}`),
  ...["", ',"params":null', ',"params":{}', ',"params":[]', ',"params":1', ',"params":{"_meta":null}', ',"params":{"_meta":[]}', ',"params":{"_meta":{},"_meta":{}}', ',"params":{},"params":{}', ',"result":{}', ',"error":{}', ',"other":1,"other":2'].flatMap((rest) => ["ping", "tools/list", "resources/list", "resources/templates/list", "no/such"].map((method) => `{"jsonrpc":"2.0","id":7,"method":"${method}"${rest}}`)),
  ...["", ',"params":[]', ',"params":{}', ',"id":null'].flatMap((rest) => ["ping", "tools/list", "textDocument/didOpen", "notifications/initialized", "notifications/cancelled", "notifications/none", "tasks/list", "roots/list"].map((method) => `{"jsonrpc":"2.0","method":"${method}"${rest}}`)),
  ..."prompts/get resources/read resources/subscribe resources/unsubscribe logging/setLevel tasks/get tasks/list tasks/cancel tasks/result subscriptions/listen elicitation/create sampling/createMessage roots/list".split(" ").flatMap((method) => [request(8, method), request(8, method, { name: "n", uri: "file:///u", level: "info", taskId: "t" })]),
  ...['"id":1,"result":{}', '"id":null,"result":{}', '"result":{}', '"id":1,"result":null', '"id":1,"error":{"code":1,"message":"m"}', '"error":{"code":1,"message":"m"}', '"id":null,"error":{"code":1,"message":"m","data":1}', '"id":1,"error":{"code":2147483648,"message":"m"}', '"id":1,"error":{"code":1}', '"id":1,"error":[1,"m",null]', '"id":1,"error":{"code":-0,"message":"m"}', '"id":1,"error":{"code":1.0,"message":"m"}', '"id":1,"error":{"code":1,"code":1,"message":"m"}', '"id":1.5,"error":{"code":1,"message":"m"}', '"id":1,"result":{},"error":{"code":1,"message":"m"}', '"id":1', '"id":1,"method":1', '"id":1,"id":1,"method":"ping"', '"id":1,"method":"ping","method":"ping"'].map((rest) => `{"jsonrpc":"2.0",${rest}}`),
  "", " ", "\r", "{", "}", "nul", "null", "1", "[]", "[1", "1 2", '{"jsonrpc":"2.0","id":1,"method":"ping"} {', '{"jsonrpc":"2.0","id":1,"method":"ping"}\r', ' \t{"jsonrpc":"2.0","id":1,"method":"ping"} ', '\ufeff{"jsonrpc":"2.0","id":1,"method":"ping"}', '[{"jsonrpc":"2.0","id":1,"method":"ping"}]', '{"id":1,"method":"ping"}', '{"jsonrpc":2,"id":1,"method":"ping"}', '{"jsonrpc":"2.0","jsonrpc":"2.0","id":1,"method":"ping"}', '{"\\u006asonrpc":"2.0","id":1,"m\\u0065thod":"pi\\u006eg"}', '{"jsonrpc":"2.0","id":1,"method":"ping","params":{"a":"\\ud800"}}',
  `{"jsonrpc":"2.0","id":1,"method":"ping","params":{"a":${"[".repeat(120)}${"]".repeat(120)}}}`,
  `{"jsonrpc":"2.0","id":1,"method":"ping","params":{"a":${"[".repeat(130)}${"]".repeat(130)}}}`,
];

/** Sessions for both servers: a name and the lines to send. */
function sessions() {
  const found = {};
  for (const version of [...VERSIONS, "1999-01-01", ""])
    found[`version/${version || "empty"}`] = [
      initialize(version),
      { jsonrpc: "2.0", method: "notifications/initialized" },
      request(1, "tools/list"),
      call(2, {}),
      call(3, { fail: 1 }),
      request(4, "tools/call", { name: "none" }),
    ];
  for (const version of [...VERSIONS, "2099-01-01"])
    found[`inline/${version}`] = [
      ...["server/discover", "tools/list", "prompts/list", "ping", "none"].map((method, id) => request(id, method, { _meta: meta(version) })),
      call(9, {}, { _meta: meta(version) }),
      request(10, "prompts/list"),
      request(11, "prompts/list", { _meta: meta("2025-11-25") }),
      request(12, "completion/complete", { ...FORMS[3][1], _meta: meta(version) }),
      initialize("2025-06-18"),
      request(13, "prompts/list"),
    ];
  const opened = [initialize("2025-11-25")];
  found.metadata = [
    ...opened,
    ...[...VERSIONS, "2099-01-01", 1].flatMap((version, index) =>
      ["ping", "prompts/list", "server/discover", "none"].flatMap((method, at) => [
        request(index * 100 + at, method, { _meta: meta(version) }),
        request(index * 100 + at + 50, method, { _meta: { [VERSION]: version } }),
      ])),
  ];
  for (const [name, message] of Object.entries({
    notification: { jsonrpc: "2.0", method: "notifications/initialized" },
    cancellation: cancel(1),
    foreign: '{"jsonrpc":"2.0","method":"textDocument/didOpen"}',
    result: '{"jsonrpc":"2.0","id":1,"result":{}}',
    error: '{"jsonrpc":"2.0","error":{"code":1,"message":"m"}}',
  }))
    found[`first/${name}`] = [message, ...opened];
  found["first/none"] = [];
  // Only requests: anything else that is a message would end these sessions.
  found["first/requests"] = [...envelopes.filter((each) => /"id".*"method":"[a-z]+\/?[a-zA-Z]*"/.test(line(each))), ...opened];
  for (let at = 0; at < envelopes.length; at += 40) found[`envelopes/${at}`] = [...opened, ...envelopes.slice(at, at + 40)];
  for (const [form, [method, params]] of FORMS.entries()) {
    const texts = [...new Set(variants(params))];
    // In a session that is open, the Rust server takes over an unknown version that a client asks for
    // (see `rust/`), so these begin sessions of their own, where both servers agree.
    const unknown = texts.filter((text) => text.includes('"protocolVersion":"x"'));
    for (const [index, text] of unknown.entries())
      found[`forms/${form}-${method}/unknown version ${index}`] = [`{"jsonrpc":"2.0","id":0,"method":"${method}","params":${text}}`, request(1, "tools/list")];
    const lines = texts.filter((text) => !unknown.includes(text)).map((text, id) => `{"jsonrpc":"2.0","id":${id},"method":"${method}","params":${text}}`);
    for (let at = 0; at < lines.length; at += 80)
      found[`forms/${form}-${method}/${at}`] = [...(method === "initialize" ? [] : opened), ...lines.slice(at, at + 80)];
  }
  found["forms/encodings"] = [...opened, ...ENCODINGS.map(([method, params], id) => `{"jsonrpc":"2.0","id":${id},"method":"${method}","params":${params}}`)];
  const cancels = [...new Set(variants({ requestId: 1, reason: "r" }))].map((text) => `{"jsonrpc":"2.0","method":"notifications/cancelled","params":${text}}`);
  found["forms/cancelled"] = [...opened, ...cancels];
  const limit = 16 * 1024 * 1024;
  const sized = (id, bytes) => {
    const [head, tail] = [`{"jsonrpc":"2.0","id":${id},"method":"ping","params":{"a":"`, '"}}'];
    return head + "a".repeat(bytes - head.length - tail.length) + tail;
  };
  found["limit/line"] = [...opened, sized(1, limit - 1), sized(2, limit), sized(3, limit + 100_000)];
  return found;
}

/** The code and the start of the message of an error, or the text of a tool result. */
const brief = (text) => {
  const { error, result } = JSON.parse(text ?? "{}");
  if (error) return [error.code, error.message.replace(/^(the (?:tool|instructions) stopped: ).+$/s, "$1...")];
  return result?.content ? result.content[0].text : (result ?? null);
};
const STOPPED = [-32603, "the tool stopped: ..."];
const TRAPS = ["assert", "index", "slice", "overflow"];

/** How many descriptors and children the process of `server` has. */
const owned = ({ child: { pid } }) => [
  fs.readdirSync(`/proc/${pid}/fd`).length,
  fs.readdirSync(`/proc/${pid}/task`).flatMap((task) => fs.readFileSync(`/proc/${pid}/task/${task}/children`, "utf8").split(" ").filter(Boolean)).length,
];

/** What the transport promises while calls run, with the expected value of each. */
function serving(blood, directory) {
  const start = blood();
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
    "a repeated handshake keeps the version given": [["2025-11-25", {}, 0], async () => {
      const server = await open();
      server.send(initialize("2099-01-01", 1), request(2, "ping"));
      await server.answered(2);
      return [JSON.parse(server.answer(1)).result.protocolVersion, brief(server.answer(2)), await server.end()];
    }],
    "a cancelled call does not answer for its ID": [[["ping"], '{"tag":"new"}', 0], async () => {
      const server = await open();
      const [old, reused] = [pipe("late-old"), pipe("late-new")];
      server.send(call(7, { hold: old.file }), cancel(7), call(7, { hold: reused.file, tag: "new" }));
      old.release();
      // Longer than the released call takes. The other one is still held.
      await server.answered(7, 500);
      server.send(request("ping", "ping"));
      await server.answered("ping");
      const early = order(server);
      reused.release();
      await server.answered(7);
      return [early, JSON.stringify({ tag: JSON.parse(brief(server.answer(7))).tag }), await server.end()];
    }],
    ...Object.fromEntries(TRAPS.map((trap) => [`a trap (${trap}) ends only its call`, [[STOPPED, {}, '{"tag":2}', '{"tag":3}', 0], async () => {
      const server = await open();
      const held = pipe(`peer-${trap}`);
      server.send(call("peer", { hold: held.file, tag: 3 }), call(1, { trap }));
      await server.answered(1, 3000);
      server.send(request("ping", "ping"), call(2, { tag: 2 }));
      await server.answered(2, 3000);
      held.release();
      await server.answered("peer", 3000);
      const peer = brief(server.answer("peer"));
      const tagged = typeof peer === "string" ? JSON.stringify({ tag: JSON.parse(peer).tag }) : peer;
      return [brief(server.answer(1)), brief(server.answer("ping")), brief(server.answer(2)), tagged, await server.end()];
    }]])),
    "200 traps leave nothing behind": [[200, 200, [0, 0], 0], async () => {
      const server = await open();
      let [stopped, done] = [0, 0];
      const round = async (at) => {
        const ids = Array.from({ length: 8 }, (_, index) => `${at}-${index}`);
        server.send(...ids.map((id, index) => call(id, index % 2 ? { tag: id } : { trap: TRAPS[(at + index / 2) % 4] })));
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
      return [stopped, done, after.map((count, index) => count - before[index]), await server.end()];
    }],
    "a cancelled call that traps gives no answer": [[["ping", 2], 0], async () => {
      const server = await open();
      const held = pipe("trapped");
      server.send(call(1, { hold: held.file, trap: "assert" }), cancel(1), request("ping", "ping"));
      await server.answered("ping");
      held.release();
      await server.answered(1, 500);
      server.send(call(2, {}));
      await server.answered(2);
      return [order(server), await server.end()];
    }],
    "a trap after the end of the input is answered": [[STOPPED, 0], async () => {
      const server = await open();
      const held = pipe("trapped-end");
      server.send(call(1, { hold: held.file, trap: "assert" }));
      server.child.stdin.end();
      setTimeout(held.release, 300);
      const status = await server.end();
      return [brief(server.answer(1)), status];
    }],
    "instructions that trap refuse only the handshake": [[[-32603, "the instructions stopped: ..."], {}, [], 0], async () => {
      const server = new Server(blood({ instructions: "trap" }));
      server.send(initialize("2025-11-25"), request(1, "ping"), request(2, "prompts/list", { _meta: meta("2026-07-28") }));
      await server.answered(2);
      return [brief(server.answer(0)), brief(server.answer(1)), brief(server.answer(2))?.prompts, await server.end()];
    }],
    "a held call delays nothing": [[["ping", 2, 1], 0], async () => {
      const server = await open();
      const held = pipe("busy");
      server.send(call(1, { hold: held.file }), request("ping", "ping"));
      await server.answered("ping");
      server.send(call(2, {}));
      await server.answered(2);
      held.release();
      await server.answered(1);
      return [order(server), await server.end()];
    }],
    "a cancelled call gives no answer and its ID is free": [[["ping", 1, 3], '{\\"tag\\":1}', 0], async () => {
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
    }],
    "an answer after the end of the input is sent": [[[1], 0], async () => {
      const server = await open();
      const held = pipe("drained");
      server.send(call(1, { hold: held.file }));
      server.child.stdin.end();
      setTimeout(held.release, 500);
      const status = await server.end();
      return [order(server), status];
    }],
    "an answer five seconds after the end is dropped": [[[], 0], async () => {
      const server = await open();
      const held = pipe("late");
      server.send(call(1, { hold: held.file }));
      server.child.stdin.end();
      setTimeout(held.release, 6000);
      const status = await server.end();
      return [order(server), status];
    }],
    "a message may arrive byte by byte": [[["é", "next"], 0], async () => {
      const server = await open();
      for (const byte of Buffer.from(`${line(request("é", "ping"))}\r\n`)) {
        server.child.stdin.write(Buffer.of(byte));
        await new Promise(setImmediate);
      }
      await server.answered("é");
      server.send(request("next", "ping"));
      await server.answered("next");
      return [order(server), await server.end()];
    }],
    "a client that does not read still sends": [[true, 40_000, 0], async () => {
      const server = await open();
      server.child.stdout.pause();
      const messages = Array.from({ length: 40_000 }, (_, id) => `${line(request(id + 1, "ping"))}\n`).join("");
      const sent = await new Promise((resolve) => {
        const timer = setTimeout(() => resolve(false), DEADLINE);
        server.child.stdin.write(messages, () => (clearTimeout(timer), resolve(true)));
      });
      server.child.stdout.resume();
      await server.until(() => server.lines.length > 40_000);
      return [sent, order(server).filter((id, index) => id === index + 1).length, await server.end()];
    }],
    "a client that closed its input ends the session with its output": [0, async () => {
      const server = await open();
      server.child.stdout.destroy();
      server.send(request(1, "ping"), call(2, {}), request(3, "tools/list"));
      return server.end();
    }],
    "more calls than workers wait without delaying a message": [[true, 600, 0], async () => {
      const server = await open();
      const held = pipe("many");
      server.send(...Array.from({ length: 600 }, (_, id) => call(id + 1, { hold: held.file })), request("ping", "ping"));
      const early = (await server.answered("ping")) && server.lines.length === 2;
      held.release();
      await server.until(() => server.lines.length === 602);
      return [early, new Set(order(server)).size - 1, await server.end()];
    }],
  };
}

/** What the Rust server does in the three places where the port is held to the contract instead. */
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
    const child = spawn("flock", [path.join(root, ".mara"), "sh", "-c", "echo held; read line"], { stdio: ["pipe", "pipe", "inherit"] });
    await new Promise((resolve, reject) => child.stdout.once("data", resolve) && child.once("error", reject));
    return () => child.stdin.end("go\n");
  };
  const create = (id, root, title) => request(id, "tools/call", { name: "item_create", arguments: { project: root, type: "goal", path: "docs/a.mara.md", title, body: "Text.", field: ["status=draft"] } });
  return {
    "a repeated handshake keeps the version asked for": [["2025-11-25", [-32601, "ping"], 0], async () => {
      const server = await start(project("repeated"));
      server.send(initialize("2099-01-01", 1));
      await server.answered(1);
      server.send(request(2, "ping"));
      await server.answered(2);
      return [JSON.parse(server.answer(1)).result.protocolVersion, brief(server.answer(2)), await server.end()];
    }],
    "a cancelled call answers for its ID, and the new call never does": [["GOAL-OLD", 1, "written", 0], async () => {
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
      return [early, server.lines.filter((text) => text.includes('"id":7,')).length, written, status];
    }],
    "a panic in a tool ends only its call": [[STOPPED, true, 0], async () => {
      const item = "| Type | Goal |\n| --- | --- |\n| ID | GOAL-A |\n| Status | Draft |\n";
      const server = await start(project("panic", `<a id="01M7D8DZ2663WP3A0300000001"></a>\n\n## A\n\n${item}\nEnds in é`));
      server.send(request(1, "tools/call", { name: "item_delete", arguments: { item: "GOAL-A" } }));
      await server.answered(1);
      server.send(call(2, {}));
      await server.answered(2);
      return [brief(server.answer(1)), typeof brief(server.answer(2)) === "string", await server.end()];
    }],
  };
}

/** Builds the fixture from a copy of the sources, with a fault if one is given, and returns it. */
async function build(root, mode, fault) {
  copyWorkspace(checkout, root);
  if (fault) {
    const [name, file, from, to] = fault;
    const text = fs.readFileSync(path.join(root, file), "utf8");
    if (text.split(from).length !== 2) throw new Error(`the fault "${name}" fits ${file} no longer`);
    fs.writeFileSync(path.join(root, file), text.replace(from, () => to));
  }
  const env = { ...process.env, XDG_CACHE_HOME: path.join(root, "cache") };
  env.BLOOD_PKG_CACHE ??= path.join(process.env.XDG_CACHE_HOME || path.join(os.homedir(), ".cache"), "blood/v1/pkgs");
  const run = (file, args) => promisify(execFile)(file, args, { cwd: root, env, timeout: 240_000, maxBuffer: 2 ** 28 }).catch((error) => {
    throw new Error(`${file} ${args.join(" ")}: ${error.stdout}${error.stderr}`);
  });
  const [library, header, program] = ["mcp_fixture.a", "mcp_fixture.h", "mcp_fixture"].map((name) => path.join(root, name));
  await run(path.join(root, "scripts/blood"), ["build", "mcp_fixture", mode, "--emit", "staticlib", "--emit-header", header, "-o", library]);
  await run(process.env.BLOOD_CC || "clang", ["-O1", `-I${root}`, path.join(root, "blood/mcp_fixture/host.c"), library, "-lm", "-ldl", "-lpthread", "-o", program]);
  return program;
}

const { values, positionals } = parseArgs({ allowPositionals: true, options: { only: { type: "string", default: "" } } });
if (positionals.length !== 1) {
  console.error("usage: node reference/mcp.mjs REFERENCE [--only PREFIX]");
  process.exit(2);
}
const reference = path.resolve(positionals[0]);
const scratch = fs.mkdtempSync(path.join(process.env.TMPDIR || path.join(os.homedir(), ".tmp"), "mara-mcp."));
try {
  const [project, home] = ["project", "home"].map((name) => path.join(scratch, name));
  fs.mkdirSync(project);
  fs.mkdirSync(home);
  const options = { cwd: project, env: { HOME: home, MARA_NO_DAEMON: "1", PATH: process.env.PATH } };
  execFileSync(reference, ["project", "init"], options);
  const rust = [reference, ["mcp"], options];

  const asked = new Server(rust);
  asked.send(initialize("2025-11-25"), request(1, "tools/list"));
  if (!(await asked.answered(1))) throw new Error(`the reference does not answer: ${asked.stderr}`);
  const { serverInfo, instructions } = JSON.parse(asked.answer(0)).result;
  const { tools } = JSON.parse(asked.answer(1)).result;
  await asked.end();
  const port = (program) => (changed) => [program, [JSON.stringify({ release: serverInfo.version, instructions, tools, ...changed })], options];

  // Each build is made once, when a chosen row first needs it. `run` gives the row's two values.
  const builds = new Map();
  const built = (name, mode, fault) => {
    if (!builds.has(name)) builds.set(name, build(path.join(scratch, name), mode, fault).then(port));
    return builds.get(name);
  };
  const work = [];
  for (const mode of ["debug", "release"]) {
    const program = () => built(mode, mode === "debug" ? "--dev" : "--release");
    const cases = serving(() => null, path.join(scratch, `${mode}-names`));
    for (const name of Object.keys(cases))
      work.push([`${mode}/${name}`, async () => {
        const [expected, run] = serving(await program(), fs.mkdtempSync(path.join(scratch, "case.")) + "/pipes")[name];
        return { expected, actual: await run() };
      }]);
  }
  for (const [name, messages] of Object.entries(sessions()))
    work.push([`same/${name}`, async () => ({ expected: await transcript(rust, messages), actual: await transcript((await built("release", "--release"))(), messages) })]);
  fs.mkdirSync(path.join(scratch, "rust"));
  for (const [name, [expected, run]] of Object.entries(recorded(rust, path.join(scratch, "rust"))))
    work.push([`rust/${name}`, async () => ({ expected, actual: await run() })]);
  for (const [index, fault] of FAULTS.entries())
    work.push([`fault/${fault[0]}`, async () => {
      const program = await built(`fault-${index}`, "--dev", fault);
      const [expected, run] = serving(program, fs.mkdtempSync(path.join(scratch, "case.")) + "/pipes")[fault[4]];
      const actual = await run();
      console.error(`fault "${fault[0]}": ${JSON.stringify(actual)} instead of ${JSON.stringify(expected)}`);
      return { expected: false, actual: JSON.stringify(expected) === JSON.stringify(actual) };
    }]);
  // A server of another version must not pass for the same.
  work.push(["fault/another version", async () => {
    const lines = [initialize("2025-11-25")];
    const [one, other] = [await transcript(rust, lines), await transcript((await built("release", "--release"))({ release: "0.0.0" }), lines)];
    return { expected: false, actual: JSON.stringify(one) === JSON.stringify(other) };
  }]);

  const chosen = work.filter(([id]) => id.startsWith(values.only));
  const rows = new Array(chosen.length);
  let next = 0;
  const take = async () => {
    while (next < chosen.length) {
      const index = next++;
      const [id, run] = chosen[index];
      const began = performance.now();
      rows[index] = { id, ...(await run()) };
      const seconds = (performance.now() - began) / 1000;
      if (seconds > 8) console.error(`${id} took ${seconds.toFixed(1)} s`);
    }
  };
  await Promise.all(Array.from({ length: 6 }, take));
  console.log(JSON.stringify(rows));
  const wrong = rows.filter((row) => JSON.stringify(row.expected) !== JSON.stringify(row.actual));
  for (const { id, expected, actual } of wrong) {
    console.error(`${id}:`);
    const [left, right] = [expected, actual].map((value) => value?.answers ?? []);
    for (const text of left.filter((each) => !right.includes(each))) console.error(`  only REFERENCE: ${text.slice(0, 300)}`);
    for (const text of right.filter((each) => !left.includes(each))) console.error(`  only CANDIDATE: ${text.slice(0, 300)}`);
    const short = (value) => JSON.stringify(value?.answers ? { ...value, answers: value.answers.length } : value);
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
