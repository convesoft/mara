// Compares how the Rust build and the Blood port read a command line and an MCP tool call.
//
//   dev verify blood-cli [RUST]
//
// RUST is target/debug/mara by default. It builds the port in a disposable copy, together with a
// probe that prints its tools and what it makes of a tool call, which no operation of the port
// answers yet. Every command line comes from the usage that RUST prints: each operation with too few
// and too many arguments, and each option without a value, twice, inline and with every value below.
// A refusal must have the same bytes and status. A line that Rust accepts then fails there for want
// of a project, and the port must name the same operation as not ported.
//
// `project convert` stays in Rust (ADR-PORT-CONVERSION). Rust must list it in the usage, among the
// operations of `project` and as a tool, each once, before the comparison leaves it out. The port
// must have it in none of them, and refuse it without a write in a project that Rust converts.
//
// It prints the counts of what it compared, explains each difference on stderr, and exits with 0
// only when there is none. A control changes one text of the table and must be found.
//
// @mara enforces REQ-CLI-MCP-PARITY

import { execFile, spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import readline from "node:readline";
import { copyWorkspace } from "./blood-workspace.mjs";
import { cases } from "./cases.mjs";
import { changes, checkout, snapshot, write } from "./support.mjs";

const DEADLINE = 300_000;
const PARALLEL = 8;
/** The operation that stays in Rust. */
const RUST_ONLY = "project convert";
const RUST_ONLY_TOOL = "project_convert";

/**
 * What an operation of Rust refuses after its options were accepted, before it looks for a project.
 * The port checks these with the operation.
 */
const OF_THE_OPERATION = [
  /^`<path>`: `/,
  /^`[^`]*` is (absolute|not below the project root|the project root itself)/,
  /^`[^`]*` is not an ID: /,
  /^`[^`]*` is no language name: /,
  /^`--repository` needs `--version`/,
  /^`--version` needs `--repository`/,
  /^`--allow-project`: `/,
  /^`[^`]*` is both set and cleared: /,
];

const KEY = "0a".repeat(32);
/** Values for every option. Each one is a boundary of some check. */
const VALUES = [
  "", " ", "x", "0", "1", "+1", "007", "100", "101", "-1", "18446744073709551616", "json", "human",
  "lean", "pytest", "blood", "docs//a/./b/", "/docs", "../a", ".", "a=b", "=b", "a=", "a= b", "a=b\nc",
  "Type=x", "\u00a0ID\u3000=x", " =x", "status", "a\rb", "#a\t", "--no-daemon", "a\u0001\b\f\u007f\"\\\u2028",
  "0a".repeat(20), `${KEY}.4`, `${KEY}.+4`, `${KEY}.`, `${KEY.toUpperCase()}.4`, "1.2-rc_3+b", ".1",
  "https://example.com:443/g/", "HTTP://127.0.0.1:80", "http://127.1.2.3:8080", "http://[::1]:9000",
  "http://[::ffff:127.0.0.1]", "http://localhost", "https://a..b", "https://u@h", "https://é.example",
]; // prettier-ignore

const GLOBAL_LINES = [
  [], ["--format", "json"], ["--format=json", "--project", "x"], ["--no-daemon"], ["--format", "xml"],
  ["--format"], ["--format", "json", "--format", "human"], ["--bogus", "--format", "json"],
  ["--bogus", "--format", "json", "--format", "human"], ["--bogus", "--format", "--format", "json"],
  ["--version", "--format", "json"], ["--version=1"], ["--version", "x"], ["--no-daemon=1"],
  ["--debug-stats=1"], ["-h"], ["--help"], ["--"], ["-"], [""], ["nothing"], ["project"], ["item"],
  ["query", "x"], ["--limit", "1", "item", "list"], ["item", "--limit", "1", "list"],
  ["--project", "a", "item", "--no-daemon", "list", "--format=json"], ["item list"],
]; // prettier-ignore

function run(file, args, options = {}) {
  return new Promise((resolve, reject) => {
    const settings = { timeout: DEADLINE, maxBuffer: 2 ** 28, ...options };
    const child = execFile(file, args, settings, (error, stdout, stderr) => {
      if (error && typeof error.code !== "number") reject(error);
      else resolve({ status: error?.code ?? 0, stdout, stderr });
    });
    child.stdin.end();
  });
}

/** The operations of a usage: the words, the arguments and the options of each. */
function operationsOf(usage) {
  return usage.split("\n").flatMap((line) => {
    const words = line.match(/^ {2}mara ((?:[a-z-]+ ?)+)/)?.[1].trim();
    if (!words) return [];
    const rest = line.slice("  mara ".length + words.length);
    const options = [...rest.matchAll(/\[--([\w-]+)(?: <([^>]*)>)?\]/g)];
    const positional = rest
      .replace(/\[--.*/, "")
      .trim()
      .split(" ")
      .filter(Boolean);
    return [
      { words, positional, options: options.map(([, name, value]) => ({ name, flag: !value })) },
    ];
  });
}

/** The command lines for `operation`. */
function linesOf({ words, positional, options }) {
  const start = words.split(" ");
  const full = [...start, ...positional.filter((name) => !name.startsWith("[")).map(() => "x")];
  const lines = [start, full, [...full, "y"], [...full, "y", "z"], [...full, "-x"]];
  // Every valid value that lets the operations with required options pass.
  for (const { name, flag } of options) {
    lines.push([...full, `--${name}`], [...full, `--${name}=`]);
    if (flag) lines.push([...full, `--${name}`, `--${name}`]);
    else {
      for (const value of VALUES)
        lines.push(
          [...full, `--${name}`, value],
          [...full, `--${name}=${value}`, `--${name}`, value],
        );
    }
  }
  lines.push([...full, "--format", "json", "--output", "o", "--limit", "1"]);
  lines.push([...full, "--output", "o", "--cursor", `${KEY}.1`, "--limit", "1"]);
  lines.push([...full, "--title", "t"], [...full, "--reporter", "pytest", "--candidate", "c"]);
  lines.push([...full, "--http", "--allow-origin", "http://a", "--allow-project", "missing"]);
  return lines;
}

class Comparison {
  differences = [];
  refused = 0;
  accepted = 0;
  /** Those of `accepted` that Rust refuses with the operation. */
  leftToOperation = 0;

  same(id, expected, actual) {
    if (JSON.stringify(expected) !== JSON.stringify(actual))
      this.differences.push({ id, expected, actual });
  }
}

/** Compares one command line. An argument can be bytes, which a shell passes. */
async function compareLine(result, { rust, port }, line, scratch) {
  const cwd = fs.mkdtempSync(path.join(scratch, "line-"));
  // No daemon can start: its runtime directory would lie below a file.
  const env = {
    HOME: cwd, TMPDIR: cwd, MARA_NO_DAEMON: "1",
    XDG_RUNTIME_DIR: path.join(scratch, "file"),
  }; // prettier-ignore
  const answer = (file) =>
    line.some(Buffer.isBuffer)
      ? run(
          "bash",
          ["-c", `exec "$0" ${line.map((arg) => `$'${escaped(arg)}'`).join(" ")}`, file],
          { cwd, env },
        )
      : run(file, line, { cwd, env });
  const actual = await answer(port);
  const expected = await answer(rust);
  fs.rmSync(cwd, { recursive: true });
  const code =
    expected.stdout.match(/^{"format_version":1,"error":{"code":"([^"]+)"/)?.[1] ??
    expected.stderr.match(/^mara: error\[([^\]]+)\]/)?.[1];
  const message = expected.stdout.startsWith('{"format_version":1,"error"')
    ? JSON.parse(expected.stdout).error.message
    : expected.stderr.replace(/^mara: error\[[^\]]+\]: /, "");
  const later = OF_THE_OPERATION.some((form) => form.test(message));
  if ((expected.status === 2 && code === "invalid-argument" && !later) || !namesOperation(line)) {
    result.refused += 1;
    // Only the usage names the operation that stays in Rust.
    const usage = expected.stdout.startsWith("Usage: ");
    const wanted = usage ? { ...expected, stdout: usageOfPort(expected.stdout) } : expected;
    result.same(line.map(String), wanted, actual);
    return;
  }
  result.accepted += 1;
  if (later) result.leftToOperation += 1;
  const words = namesOperation(line);
  const refusal = `this build in Blood does not run \`${words}\` yet; use the Rust build`;
  const text = actual.stdout.startsWith("{") ? JSON.parse(actual.stdout).error : actual.stderr;
  result.same(
    line.map(String),
    typeof text === "string"
      ? `mara: error[unavailable-operation]: ${refusal}\n`
      : { code: "unavailable-operation", message: refusal, diagnostics: [] },
    text,
  );
  result.same([...line.map(String), "status"], 2, actual.status);
}

const escaped = (arg) =>
  [...Buffer.from(arg)].map((byte) => `\\x${byte.toString(16).padStart(2, "0")}`).join("");

let known = [];
/** The operation that the first words of `line` name, wherever global options stand. */
function namesOperation(line) {
  const words = [];
  for (let index = 0; index < line.length; index += 1) {
    if (["--project", "--format"].includes(line[index])) index += 1;
    else if (!String(line[index]).startsWith("-")) words.push(String(line[index]));
    if (known.includes(words.join(" "))) return words.join(" ");
  }
  return undefined;
}

/** `text` of Rust without `part`, which it must hold once. */
function without(text, part) {
  const parts = text.split(part);
  if (parts.length !== 2)
    throw new Error(`Rust has ${JSON.stringify(part)} ${parts.length - 1} times in: ${text}`);
  return parts.join("");
}
const usageOfPort = (usage) => without(usage, `  mara ${RUST_ONLY} [--status <status>]\n`);

/** An MCP session with Rust that lists its tools and answers `calls`. */
async function session(rust, args, calls, scratch) {
  const cwd = fs.mkdtempSync(path.join(scratch, "mcp-"));
  const env = { HOME: cwd, TMPDIR: cwd, MARA_NO_DAEMON: "1" };
  const child = spawn(rust, ["mcp", ...args], { cwd, env, stdio: ["pipe", "pipe", "inherit"] });
  const timer = setTimeout(() => child.kill("SIGKILL"), DEADLINE);
  const lines = readline.createInterface({ input: child.stdout })[Symbol.asyncIterator]();
  let id = 0;
  const ask = async (method, params) => {
    child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", id: ++id, method, params })}\n`);
    const { value, done } = await lines.next();
    if (done) throw new Error(`${rust} mcp ended before it answered ${method}`);
    return JSON.parse(value).result;
  };
  try {
    const clientInfo = { name: "blood-cli", version: "1" };
    await ask("initialize", { protocolVersion: "2025-11-25", capabilities: {}, clientInfo });
    child.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n');
    const { tools } = await ask("tools/list", {});
    const answers = [];
    for (const [name, given] of calls)
      answers.push(await ask("tools/call", { name, arguments: given }));
    return { tools, answers };
  } finally {
    child.stdin.end();
    clearTimeout(timer);
  }
}

/** Tool calls that are wrong or right in every way that a schema allows. Keys are in byte order. */
function callsOf(tools) {
  const values = [null, "", "x", 5, 0, -1, 5.5, 18446744073709551615n, true, [], ["a=b"], [1], {}, { a: 1 }, { a: "b", c: [["d", 1]] }]; // prettier-ignore
  return tools.flatMap(({ name, inputSchema: { properties, required = [] } }) => {
    const sample = ({ type }) =>
      ({ string: "a=b", integer: 1, array: ["a=b"], object: { a: "b" } })[type];
    const base = Object.fromEntries(required.map((key) => [key, sample(properties[key])]));
    const calls = [
      {},
      base,
      { ...base, zzz: 1 },
      { ...base, output: "o" },
      { ...base, project: "p" },
    ];
    for (const key of Object.keys(properties))
      for (const value of values)
        calls.push({ ...base, [key]: typeof value === "bigint" ? Number(value) : value });
    return calls.map((call) => [name, Object.fromEntries(Object.entries(call).sort(byKey))]);
  });
}
const byKey = ([a], [b]) => Buffer.compare(Buffer.from(a), Buffer.from(b));

/**
 * The tools and the calls are private to their namespace until the MCP server of the port reads
 * them, so one file joins it, and the program has a namespace of its own.
 */
const PROBE = {
  "blood/mara/cli/probe.blood": `namespace mara.cli

/// The tools, an empty line, then one line for each of \`calls\`: the refusal, or nothing.
pub fn probe(per_call: bool, calls: str) -> str {
    let out = ""
    for tool in tools(per_call) {
        let row = std.json.object()
        row.push("name", .Str { value: tool.name.clone() })
        row.push("description", .Str { value: tool.description.clone() })
        row.push("inputSchema", tool.input_schema.clone())
        out.push("\${std.json.encode(row.finish())}\\n")
    }
    out.push("\\n")
    for line in calls.lines() {
        let at = line.find(" ") ?? 0
        let given = std.json.Value.parse(line[at + 1..].clone()) ?? .Null
        let text = if find_tool(line[..at].clone()) is .Some(operation) {
            try { let _ = tool_args(operation, given, per_call)?; "" } catch { failure => failure.json() }
        } else { "no such tool" }
        out.push("\${text}\\n")
    }
    out
}
`,
  "blood/mara/probe.blood": `namespace mara.probe

pub fn main() -> u8 needs { std.sys.Env, std.sys.Stdio } {
    let words = std.os.args()
    let calls = try { std.sys.Stdio.read_all_bytes(std.u64.MAX)?.to_str()? } catch { _ => "" }
    let written = try std.sys.Stdio.write_out(mara.cli.probe(words[0] == "per-call", calls))
    if written.is_ok() { 0 } else { 1 }
}
`,
};

/** Builds the port and the probe from a copy of the sources, after \`edit\` changed it. */
async function build(scratch, name, targets, edit = () => {}) {
  const root = path.join(scratch, name);
  copyWorkspace(checkout, root);
  for (const [file, text] of Object.entries(PROBE)) {
    if (fs.existsSync(path.join(root, file))) throw new Error(`${file} is a file of the port`);
    fs.writeFileSync(path.join(root, file), text);
  }
  edit(root);
  const env = { ...process.env, XDG_CACHE_HOME: path.join(scratch, `${name}-cache`) };
  for (const entry of targets) {
    const args = ["build", entry, "--dev", "-o", `../${entry}`];
    const { status, stdout, stderr } = await run(path.join(root, "scripts/blood"), args, {
      cwd: root,
      env,
    });
    if (status !== 0) throw new Error(`cannot build ${entry}: ${stdout}${stderr}`);
  }
  return (entry) => path.join(root, entry);
}

/** Compares the tools and what both make of the same calls. */
async function compareTools(result, rust, probe, scratch) {
  let calls = [];
  for (const [mode, args] of [
    ["per-call", []],
    ["bound", ["--project", "missing"]],
  ]) {
    if (!calls.length) calls = callsOf((await session(rust, args, [], scratch)).tools);
    calls = calls.filter(([name]) => name !== RUST_ONLY_TOOL);
    const expected = await session(rust, args, calls, scratch);
    const tools = expected.tools.filter(({ name }) => name !== RUST_ONLY_TOOL);
    if (tools.length !== expected.tools.length - 1)
      throw new Error(`Rust lists \`${RUST_ONLY_TOOL}\` not once`);
    const child = execFile(probe, [mode], { maxBuffer: 2 ** 28 });
    const output = [];
    child.stdout.on("data", (text) => output.push(text));
    const asked = [...calls, [RUST_ONLY_TOOL, {}]];
    child.stdin.end(asked.map(([name, given]) => `${name} ${JSON.stringify(given)}\n`).join(""));
    await new Promise((resolve) => child.on("close", resolve));
    // The first empty line ends the tools. An accepted call prints an empty line too.
    const printed = output.join("");
    const end = printed.indexOf("\n\n");
    const [listed, answers] = [printed.slice(0, end), printed.slice(end + 2)];
    const actual = listed.split("\n").map((line) => JSON.parse(line));
    result.same(`${mode}: number of tools`, tools.length, actual.length);
    // The order of the members counts, so the texts are compared.
    tools.forEach(({ name, description, inputSchema }, index) =>
      result.same(`${mode}: ${name}`, { name, description, inputSchema }, actual[index]),
    );
    const lines = answers.split("\n");
    result.same(`${mode}: ${RUST_ONLY_TOOL}`, "no such tool", lines[calls.length]);
    calls.forEach(([name, given], index) => {
      const { text } = expected.answers[index].content[0];
      const { code, message } = JSON.parse(text).error ?? {};
      // The words of the command line end a refusal of the operation itself.
      const refused = code === "invalid-argument" && !message.endsWith("run `mara` for the usage");
      result[refused ? "refused" : "accepted"] += 1;
      result.same(`${mode}: ${name} ${JSON.stringify(given)}`, refused ? text : "", lines[index]);
    });
  }
}

/** Asks both for `project convert` in a project of the old format. Only Rust may change it. */
async function compareConvert(result, { rust, port }, scratch) {
  const { files } = cases.find(({ id }) => id === "convert");
  /** What `file` answers to `line` in a new project, and what it changes there. */
  const answer = async (file, line) => {
    const cwd = fs.mkdtempSync(path.join(scratch, "convert-"));
    write(cwd, files);
    const before = snapshot(cwd);
    const env = { HOME: cwd, TMPDIR: cwd, MARA_NO_DAEMON: "1" };
    const answered = await run(file, line, { cwd, env });
    return { ...answered, changed: Object.keys(changes(before, snapshot(cwd))) };
  };
  const convert = RUST_ONLY.split(" ");
  // The control: Rust converts this project.
  const converted = await answer(rust, convert);
  if (converted.status !== 0 || !converted.changed.includes("docs/a.mara.md"))
    throw new Error(`Rust does not convert the project: ${converted.stderr}`);
  const message = `unknown operation \`${RUST_ONLY}\`; run \`mara\` for the usage`;
  const text = `mara: error[invalid-argument]: ${message}\n`;
  const error = { code: "invalid-argument", message, diagnostics: [] };
  const json = `${JSON.stringify({ format_version: 1, error })}\n`;
  for (const line of [convert, [...convert, "--status", "draft"], ["--project", ".", ...convert]]) {
    const human = { status: 2, stdout: "", stderr: text, changed: [] };
    result.same(line, human, await answer(port, line));
    const asJson = [...line, "--format", "json"];
    result.same(asJson, { ...human, stdout: json, stderr: "" }, await answer(port, asJson));
  }
}

async function main() {
  const rust = path.resolve(process.argv[2] ?? path.join(checkout, "target/debug/mara"));
  let temporary = process.env.TMPDIR;
  if (!temporary) {
    temporary = path.join(os.homedir(), ".tmp");
    fs.mkdirSync(temporary, { recursive: true, mode: 0o700 });
  }
  const scratch = fs.realpathSync(fs.mkdtempSync(path.join(temporary, "mara-blood-cli-")));
  try {
    fs.writeFileSync(path.join(scratch, "file"), "");
    const [built, changed] = await Promise.all([
      build(scratch, "port", ["mara.main", "mara.probe"]),
      build(scratch, "control", ["mara.probe"], (root) => {
        const file = path.join(root, "blood/mara/cli/operations.blood");
        const text = fs.readFileSync(file, "utf8");
        const other = text.replace("Records per page, 1 to 100.", "Records per page, 1 to 10.");
        if (other === text) throw new Error("the control changes nothing");
        fs.writeFileSync(file, other);
      }),
    ]);
    const cwd = scratch;
    const env = { HOME: cwd, TMPDIR: cwd, MARA_NO_DAEMON: "1" };
    const usage = (await run(rust, [], { cwd, env })).stdout;
    const wantedUsage = usageOfPort(usage);
    const operations = operationsOf(usage).filter(({ words }) => words !== RUST_ONLY);
    known = operations.map(({ words }) => words);
    if (operations.length !== usage.match(/^ {2}mara /gm).length - 1)
      throw new Error("the usage of Rust has an operation that is not read");

    const lines = new Comparison();
    lines.same("usage", wantedUsage, (await run(built("mara.main"), [], { cwd, env })).stdout);
    const bytes = Buffer.from([0x61, 0xff, 0xe2, 0x82, 0x62]);
    // Rust serves until its input ends, and starts what it is asked to start: neither is a refusal.
    const all = [
      ...GLOBAL_LINES.slice(1).filter((line) => line.join() !== "project"),
      [bytes],
      ["search", bytes],
      ["item", "list", "--type", bytes],
      ["--format", "json", bytes],
      ...operations.flatMap(linesOf),
    ];
    const pending = all.values();
    const port = built("mara.main");
    await Promise.all(
      Array.from({ length: PARALLEL }, async () => {
        for (const line of pending) await compareLine(lines, { rust, port }, line, scratch);
      }),
    );
    // The one refusal that lists operations.
    const group = await run(rust, ["project"], { cwd, env });
    const expected = { ...group, stderr: without(group.stderr, `, \`${RUST_ONLY}\``) };
    lines.same("project", expected, await run(port, ["project"], { cwd, env }));

    const convert = new Comparison();
    await compareConvert(convert, { rust, port }, scratch);

    const tools = new Comparison();
    await compareTools(tools, rust, built("mara.probe"), scratch);
    const control = new Comparison();
    await compareTools(control, rust, changed("mara.probe"), scratch);
    if (!control.differences.some(({ id }) => id === "per-call: item_list"))
      throw new Error("the control was not found");

    const differences = [...lines.differences, ...convert.differences, ...tools.differences];
    for (const { id, expected: wanted, actual } of differences.slice(0, 20))
      console.error(
        `${JSON.stringify(id)}\n  expected: ${JSON.stringify(wanted)}\n  actual:   ${JSON.stringify(actual)}`,
      );
    const count = ({ refused, accepted, leftToOperation }) => ({
      refused,
      accepted,
      leftToOperation,
    });
    const report = { operations: operations.length, lines: count(lines), calls: count(tools) };
    console.log(JSON.stringify({ ...report, differences: differences.length }));
    if (differences.length) process.exitCode = 1;
  } finally {
    fs.rmSync(scratch, { recursive: true, force: true });
  }
}

main().catch((error) => {
  console.error(`blood-cli: ${error.message}`);
  process.exitCode = 2;
});
