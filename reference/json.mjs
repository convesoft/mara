// Compares the JSON reader of the Blood engine with the serde_json that Mara locks
// (docs/distribution.mara.md, ADR-PORT-JSON).
//
//   dev verify json [MARA]         every input below, natively and as WebAssembly
//   dev verify json -- --growth    the instructions that each reads a document with, as it doubles
//
// The inputs are those of json/cases.py, the texts in the reader's own tests, and the messages of
// MARA, by default target/debug/mara, for the cases of reference/cases.mjs. Every expected value
// comes from serde_json, in a program built here from the versions of Cargo.lock. Both programs are
// built in a disposable directory. The controls are readers that must differ: the standard library
// of Blood, and builds of the reader with one change to its source.
//
// MARA needs its Soufflé, as a package or `souffle/cached.sh native` puts it. A reply that is lost,
// because a process ended early or a rule was not evaluated, is reported as unavailable and fails.
//
// It prints one JSON array with a row {id, expected, actual} for each check and exits as
// `dev verify cli` does. It needs Blood, Cargo and Python 3, and `perf` for --growth.
//
// @mara verifies ADR-PORT-JSON

import { execFile, spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { parseArgs } from "node:util";
import { copyWorkspace } from "./blood-workspace.mjs";
import { cases, item, LEAN_RUST, SELF } from "./cases.mjs";
import { cacheGrammars, checkout, write } from "./support.mjs";

const DEADLINE = 300_000;
const SOURCES = path.join(import.meta.dirname, "json");
const READER = "blood/engine/json/read.blood";
const READER_TESTS = "blood/engine/json/read_tests.blood";

/** Damage to the reader that the comparison must find, and a group of inputs that shows it. */
const DAMAGE = {
  "one-level-deeper": ["if depth == 127 {", "if depth == 128 {", "depth"],
  "first-of-equal-keys": ["values[n - 1] = m.value", "{}", "duplicate"],
  "nearest-float": [
    "if scale >= 0 { x = x * power(scale) } else { x = x / power(-scale) }",
    'x = std.num.parse_f64("${n}e$scale") ?? 0.0',
    "random-number",
  ],
  "column-of-invalid-text": [
    "let back = bytes.len - bad",
    "let back = bytes.len - bad + 1",
    "utf8",
  ],
  "offset-after-a-document": ["s.offset = at\n    if first", "if first", "syntax"],
};

/** Runs a command to its end, and fails with its output unless it succeeds. */
function run(file, args, options) {
  return new Promise((resolve, reject) => {
    const settings = { timeout: DEADLINE, maxBuffer: 2 ** 30, ...options };
    const child = execFile(file, args, settings, (error, stdout, stderr) => {
      if (error) reject(new Error(`${file} ${args.join(" ")}: ${stderr || error.message}`));
      else resolve({ stdout, stderr });
    });
    child.stdin.end();
  });
}

/** Waits for all of `work`, also after a failure, so that nothing still writes to the scratch files. */
async function together(work) {
  const ended = await Promise.allSettled(work);
  const failed = ended.find(({ status }) => status === "rejected");
  if (failed) throw failed.reason;
  return ended.map(({ value }) => value);
}

/** serde_json as Cargo.lock pins it, outside the workspace, whose features could change it. */
async function buildReference(scratch) {
  const root = path.join(scratch, "reference");
  const lock = fs.readFileSync(path.join(checkout, "Cargo.lock"), "utf8");
  const [, version] = lock.match(/^name = "serde_json"\nversion = "([^"]+)"$/m);
  write(root, {
    "Cargo.toml": `[package]\nname = "reader"\nversion = "0.0.0"\nedition = "2024"\n[dependencies]\nserde_json = "=${version}"\n[workspace]\n`,
    "Cargo.lock": lock,
    "src/main.rs": fs.readFileSync(path.join(SOURCES, "reader.rs")),
  });
  // Drops the other crates from the lock. The rest keep their version and checksum.
  const cargo = (...args) =>
    run("cargo", args, {
      cwd: root,
      env: { ...process.env, CARGO_TARGET_DIR: path.join(root, "target") },
    });
  await cargo("metadata", "--offline", "--format-version", "1");
  const kept = (text) =>
    text.match(/^name = .*\nversion = .*\nsource = .*\nchecksum = .*$/gm) ?? [];
  const foreign = kept(fs.readFileSync(path.join(root, "Cargo.lock"), "utf8")).filter(
    (entry) => !lock.includes(entry),
  );
  if (foreign.length) throw new Error(`not in Cargo.lock: ${foreign.join(", ")}`);
  await cargo("build", "--release", "--locked", "--offline", "--quiet");
  return path.join(root, "target/release/reader");
}

/** A copy of the Blood workspace with the trial programs, and a store of its own. */
class Trial {
  constructor(scratch, name) {
    this.root = path.join(scratch, name);
    this.env = {
      ...process.env,
      XDG_CACHE_HOME: path.join(scratch, `${name}-cache`),
      BLOOD_PKG_CACHE:
        process.env.BLOOD_PKG_CACHE ??
        path.join(process.env.XDG_CACHE_HOME || path.join(os.homedir(), ".cache"), "blood/v1/pkgs"),
    };
    copyWorkspace(checkout, this.root);
    this.edit(
      "blood/workspace.blood",
      "members: [",
      'members: ["jsontrial", "jsonmain", "jsonweb", ',
    );
    const trial = (file) => fs.readFileSync(path.join(SOURCES, file));
    const needs = (name) => `deps: [Dep { name: "${name}", caps: [] }]`;
    write(this.file("blood"), {
      "jsontrial/package.blood": `Package { name: "jsontrial", caps: [], ${needs("engine")} }\n`,
      "jsontrial/trial.blood": trial("trial.blood"),
      "jsonmain/package.blood": `Package { name: "jsonmain", caps: [.Fs, .Env, .Stdio], ${needs("jsontrial")} }\n`,
      "jsonmain/main.blood": trial("main.blood"),
      "jsonweb/package.blood": `Package { name: "jsonweb", caps: [], ${needs("jsontrial")}, ffi: Ffi { symbols: ["trial_run"] } }\n`,
      "jsonweb/web.blood": trial("web.blood"),
    });
  }

  file(name) {
    return path.join(this.root, name);
  }

  /** Replaces the only occurrence of `from`. */
  edit(name, from, to) {
    const parts = fs.readFileSync(this.file(name), "utf8").split(from);
    if (parts.length !== 2) throw new Error(`${name} does not hold ${JSON.stringify(from)} once`);
    fs.writeFileSync(this.file(name), parts.join(to));
  }

  async build(...args) {
    const output = this.file(args.at(-1));
    await run(this.file("scripts/blood"), ["build", ...args.slice(0, -1), "-o", output], {
      cwd: this.root,
      env: this.env,
    });
    return output;
  }

  native() {
    return this.build("jsonmain.main", "--release", "trial");
  }

  web() {
    return this.build(
      "jsonweb",
      "--release",
      "--target",
      "wasm32-unknown-unknown",
      "--emit",
      "cdylib",
      "trial.wasm",
    );
  }
}

/** The lines that a program prints for an input file. */
const lines = async (program, task, file) => (await run(program, [task, file])).stdout;

/** What the module prints for `text`, and what it asks of its host. */
function runWeb(file, text) {
  const module = new WebAssembly.Module(fs.readFileSync(file));
  const imports = WebAssembly.Module.imports(module);
  if (imports.length) return { imports, output: "" };
  const { exports } = new WebAssembly.Instance(module, {});
  exports.__wasm_call_ctors?.();
  let output = "";
  // In parts, so that the memory of the module stays small.
  const inputs = text.split("\n").slice(0, -1);
  for (let at = 0; at < inputs.length; at += 2000) {
    const input = Buffer.from(`${inputs.slice(at, at + 2000).join("\n")}\n`);
    const from = exports.blood_alloc(input.length, 16) >>> 0;
    if (!from) throw new Error("the module has no memory for the input");
    new Uint8Array(exports.memory.buffer).set(input, from);
    const room = 32 << 20;
    const to = exports.blood_alloc(room, 16) >>> 0;
    if (!to) throw new Error("the module has no memory for the output");
    const length = Number(exports.trial_run(from, input.length, to, room));
    if (!length || length > room) throw new Error(`the module printed ${length} bytes`);
    output += Buffer.from(exports.memory.buffer, to, length).toString("utf8");
    exports.blood_free(from, input.length);
    exports.blood_free(to, room);
  }
  return { imports, output };
}

/** The value of a string literal of Blood, or nothing when it interpolates. */
function literal(text) {
  if (/(?<!\\)\$/.test(text)) return undefined;
  return JSON.parse(
    text.replaceAll(/\\u\{(\w+)\}/g, (_, hex) =>
      JSON.stringify(String.fromCodePoint(Number.parseInt(hex, 16))).slice(1, -1),
    ),
  );
}

/** The inputs and expected texts in the tests of the reader: of `shown`, and of `streamed`. */
function ownTexts() {
  const text = fs.readFileSync(path.join(checkout, READER_TESTS), "utf8");
  const quoted = String.raw`("(?:[^"\\]|\\.)*")`;
  const found = (pattern) =>
    [...text.matchAll(new RegExp(pattern, "g"))]
      .map(([, given, want]) => [literal(given), literal(want)])
      .filter(([given, want]) => given !== undefined && want !== undefined);
  return {
    shown: [
      ...found(String.raw`\(${quoted}, ${quoted}\)`),
      ...found(String.raw`shown\(${quoted}\) == ${quoted}`),
    ],
    streamed: found(String.raw`streamed\(${quoted}\) == ${quoted}`),
  };
}

/** Reads of an item with the characters that the engine and serde_json escape differently. */
function controlCharacters() {
  const { files, steps } = cases.find(({ id }) => id === "mcp/tools");
  const opening = steps[0].mcp.filter(({ method }) => method !== "tools/list");
  const get = (node) => ({ method: "tools/call", params: { name: "get", arguments: { node } } });
  const body = 'Form\ffeed, \b, \u0001, \u001b, \u007f, "q" \\ and é 🦀 \u2028.';
  const odd = item(9, "Back\bspace", ["Goal", "ID | GOAL-ODD", "Status | Draft"], body);
  return [
    {
      id: "control-characters",
      files: { ...files, "docs/odd.mara.md": `# Odd\n\n---\n\n${odd}` },
      steps: [
        { args: ["--format", "json", "get", "GOAL-ODD"] },
        { args: ["--format", "json", "get", "no\b\f"] },
        { mcp: [...opening, get("GOAL-ODD"), get("no\b\f")] },
      ],
    },
  ];
}

/**
 * What the replies that need Soufflé must say, by the case and step, and by the answer for MCP.
 * The name of a case and its files decide each, so an error in its place is no answer.
 */
const EVALUATED = {
  "init/lean#1": "valid",
  "init/engineering#1": "valid",
  "rules/validate/json#0": "valid",
  "rules/execute/json#0": "rows",
  "rules/view/json#0": "rows",
  "rules/view/input/json#0": "rows",
  "rules/report/json#0": "failed with rows",
  "rules/report/failure#0": "failed with rows",
  "rules/gate/passed#0": "passed",
  "rules/gate/failed#0": "failed",
  "rules/gate/no-test-at-the-basic-level#0": "failed",
  // Soufflé compiles the program and names what is wrong in it.
  "rules/faults#0": "invalid: program-error, undeclared-relation",
  "rules/refused-construct#0": "invalid: program-refused",
  "rules/output#0": "rows",
  "mcp/reads#0/2": "valid",
  "mcp/reads#0/7": "rows",
};
/** The replies that must refuse, so that a refusal is told from a reply that is lost. */
const REFUSED = {
  "refuse/unknown-entry/json#0": "error unknown-entry",
  "refuse/missing-input/json#0": "error missing-input",
  "refuse/unknown-item/json#0": "error unknown-item",
  "refuse/no-project/json#0": "error no-project",
  "mcp/errors#0/2": "error -32602",
  "mcp/errors#0/3": "error invalid-argument",
  "mcp/errors#0/5": "error unknown-item",
  "mcp/errors#0/7": "error -32601",
};
/** The one reply to `--format json` that is text: the usage. */
const TEXT = new Set(["usage/json#0"]);
/** The codes of a reply for which Mara could not evaluate a rule or read code. */
const NOT_EVALUATED = new Set(["program-failed", "program-fault", "unavailable-grammar"]);
const LOST = "unavailable: ";

/**
 * Runs `mara` with `args`. With `messages` it is a server, which gets the next one after the answer
 * to the one before. Tells how it ended, also when that was at the deadline or by a signal.
 */
async function capture(mara, args, { cwd, env, messages = [], deadline = DEADLINE, seen }) {
  const child = spawn(mara, args, { cwd, env, stdio: ["pipe", "pipe", "ignore"] });
  const asked = [];
  const wanted = [];
  const chunks = [];
  let count = 0;
  let ended = false;
  let late = false;
  let wake = () => {};
  const timer = setTimeout(() => ((late = true), child.kill("SIGKILL")), deadline);
  child.stdin.on("error", () => {});
  child.stdout.on("data", (chunk) => {
    chunks.push(chunk);
    count += chunk.filter((byte) => byte === 10).length;
    seen?.(child, count);
    wake();
  });
  const closed = new Promise((resolve, reject) => {
    child.on("error", reject);
    child.on("close", (status, signal) => ((ended = true), wake(), resolve({ status, signal })));
  });
  // Awaited below. A program that does not start must not end this one before.
  closed.catch(() => {});
  let id = 0;
  for (const message of messages) {
    const { notification, ...body } = message;
    const request = notification ? {} : { id: ++id };
    asked.push(JSON.stringify({ jsonrpc: "2.0", ...request, ...body }));
    child.stdin.write(`${asked.at(-1)}\n`);
    if (notification) continue;
    wanted.push(id);
    while (count < wanted.length && !ended) await new Promise((resolve) => (wake = resolve));
    if (ended) break;
  }
  child.stdin.end();
  const end = await closed.finally(() => clearTimeout(timer));
  // Each request that the process ended before is wanted too.
  const requests = messages.filter(({ notification }) => !notification).length;
  while (wanted.length < requests) wanted.push(++id);
  return {
    ...end,
    late: late && deadline,
    asked,
    wanted,
    output: Buffer.concat(chunks).toString(),
  };
}

/** The replies in a capture by name, each as its JSON or as the reason why there is none. */
function repliesOf(name, { status, signal, late, wanted, output }) {
  const lines = output.split("\n");
  const rest = lines.pop();
  let lost;
  if (late) lost = `no answer in ${late} ms`;
  else if (signal) lost = `ended by ${signal}`;
  else if (rest || !lines.length) lost = "the output is cut";
  const parsed = (text) => {
    try {
      return { reply: JSON.parse(text) };
    } catch {
      return { lost: "no JSON" };
    }
  };
  if (!wanted.length) return { [name]: lost ? { lost } : parsed(output) };
  if (status) lost ??= `ended with ${status}`;
  const answered = lines.map(parsed);
  const replies = wanted.map((id) => {
    const found = answered.filter(({ reply }) => reply?.id === id);
    const missing = { lost: lost ?? `${found.length} answers` };
    return [`${name}/${id}`, found.length === 1 ? found[0] : missing];
  });
  // A server that fails after its last answer fails too.
  if (lost) replies.push([`${name}/end`, { lost }]);
  return Object.fromEntries(replies);
}

/** What a reply says, in the words of `EVALUATED` and `REFUSED`. */
function said({ lost, reply }) {
  if (lost) return LOST + lost;
  // A tool answers with a page of the engine as its text.
  const text = reply.result?.content?.[0]?.text;
  const page = text === undefined ? reply : JSON.parse(text);
  const codes = [...new Set((page.error ?? page).diagnostics?.map(({ code }) => code))].sort();
  const failure = [page.error?.code, ...codes].find((code) => NOT_EVALUATED.has(code));
  if (failure) return LOST + failure;
  if (page.error) return `error ${page.error.code}`;
  if (page.valid !== undefined) return page.valid ? "valid" : `invalid: ${codes.join(", ")}`;
  const rows = page.rows_written || page.rows?.length ? "rows" : "no rows";
  if (page.gate) return page.gate.outcome;
  if (page.report) return `${page.report.outcome} with ${rows}`;
  return page.rows || page.rows_written !== undefined ? rows : "another answer";
}

/**
 * The JSON that `mara` and its client exchange over MCP and that its commands print for `selected`,
 * and what each reply says.
 */
async function messages(root, mara, selected) {
  fs.mkdirSync(root);
  // The grammar that the cases with test results pin, without which their gate is unavailable.
  const home = path.join(root, "home");
  const fixtures = path.join(checkout, "crates/mara/tests/fixtures/grammars");
  if (cacheGrammars(LEAN_RUST[".mara/config.toml"], fixtures, [home]) !== 1)
    throw new Error("found no grammar pin in the cases");
  const found = { asked: [], answered: [], blocks: [], printed: [] };
  const replies = {};
  const todo = [...selected];
  const observe = async ({ id, files, steps }) => {
    const base = fs.mkdtempSync(path.join(root, "case-"));
    const project = path.join(base, "project");
    // Some cases start without any file.
    fs.mkdirSync(project);
    write(project, files);
    const env = { PATH: "/usr/bin:/bin", HOME: home, TMPDIR: base, MARA_NO_DAEMON: "1" };
    for (const [index, step] of steps.entries()) {
      const cwd = path.join(project, step.cwd ?? ".");
      const name = `${id}#${index}`.replaceAll(/\s/g, "_");
      const keep = (kind, texts) =>
        texts.forEach(
          (text, at) => text && found[kind].push([`${kind}/${name}/${at}`, Buffer.from(text)]),
        );
      if (step.mcp) {
        const seen = await capture(mara, ["mcp"], { cwd, env, messages: step.mcp });
        const answers = repliesOf(name, seen);
        Object.assign(replies, answers);
        keep("asked", seen.asked);
        keep("answered", seen.output.split("\n"));
        keep(
          "blocks",
          Object.values(answers).flatMap(({ reply }) =>
            (reply?.result?.content ?? []).map(({ text }) => text),
          ),
        );
      } else {
        const json = step.args.includes("json");
        const seen = await capture(mara, step.args, { cwd, env });
        // The steps for people are no input, but a later step needs what they wrote.
        if (json) keep("printed", [seen.output]);
        if (json && !TEXT.has(name)) Object.assign(replies, repliesOf(name, seen));
      }
    }
    fs.rmSync(base, { recursive: true });
  };
  await together(
    Array.from({ length: 4 }, async () => {
      while (todo.length) await observe(todo.shift());
    }),
  );
  return { found, said: Object.fromEntries(Object.entries(replies).map(([k, v]) => [k, said(v)])) };
}

const CASES = [...cases.filter(({ files }) => files !== SELF), ...controlCharacters()];
const NO_REPLY = `${LOST}no such reply`;
/** Of `said`, the replies that `wanted` names. */
const chosen = (wanted, says) =>
  Object.fromEntries(Object.keys(wanted).map((name) => [name, says[name] ?? NO_REPLY]));

/** The rows about the replies of `mara`, and the controls that lose some of them. */
async function checkReplies(scratch, mara, says, row) {
  row("replies/evaluated", EVALUATED, chosen(EVALUATED, says));
  row("replies/refused", REFUSED, chosen(REFUSED, says));
  const lost = Object.entries(says).filter(([, text]) => text.startsWith(LOST));
  row("replies/unavailable", {}, Object.fromEntries(lost));
  // A new case of rules must say what it expects. The list of the entries evaluates none.
  const rules = Object.keys(says).filter((name) => /^rules\/(?!list\/)/.test(name));
  row(
    "replies/unlisted",
    [],
    rules.filter((name) => !(name in EVALUATED)),
  );

  // The same executable without its Soufflé.
  const alone = path.join(scratch, "unpaired/bin/mara");
  fs.mkdirSync(path.dirname(alone), { recursive: true });
  fs.copyFileSync(mara, alone, fs.constants.COPYFILE_FICLONE);
  const needing = CASES.filter(({ id }) => /^(init|rules|refuse|mcp)\//.test(id));
  const unpaired = (await messages(path.join(scratch, "unpaired/cases"), alone, needing)).said;
  const isLost = (text) => text.startsWith(LOST);
  row(
    "control/without-souffle",
    { answered: [], refused: REFUSED },
    {
      answered: Object.entries(chosen(EVALUATED, unpaired)).filter(([, text]) => !isLost(text)),
      refused: chosen(REFUSED, unpaired),
    },
  );

  // Processes that end before they answer: at a deadline, by a signal, and with an answer gone.
  const { files, steps } = cases.find(({ id }) => id === "mcp/reads");
  const cwd = path.join(scratch, "interrupted");
  write(cwd, files);
  const env = { PATH: "/usr/bin:/bin", HOME: cwd, TMPDIR: cwd, MARA_NO_DAEMON: "1" };
  const options = { cwd, env, messages: steps[0].mcp };
  const all = (seen) => Object.values(repliesOf("x", seen)).map(said);
  // The deadline has passed when the server gets its first message.
  const late = await capture(mara, ["mcp"], { ...options, deadline: 1 });
  const requests = steps[0].mcp.filter(({ notification }) => !notification).length;
  // One more than the requests: the end of the server.
  row("control/deadline", Array(requests + 1).fill(`${LOST}no answer in 1 ms`), all(late));
  const seen = (child, count) => count === 2 && child.kill("SIGTERM");
  const stopped = all(await capture(mara, ["mcp"], { ...options, seen }));
  row(
    "control/signal",
    { replies: requests + 1, kept: 2, last: `${LOST}ended by SIGTERM` },
    {
      replies: stopped.length,
      kept: stopped.filter((text) => !text.startsWith(`${LOST}ended by`)).length,
      last: stopped.at(-1),
    },
  );
  const whole = await capture(mara, ["mcp"], options);
  const output = whole.output.split("\n").toSpliced(3, 1).join("\n");
  row(
    "control/missing-answer",
    { whole: [], cut: [`x/4 ${LOST}0 answers`] },
    Object.fromEntries(
      Object.entries({ whole, cut: { ...whole, output } }).map(([name, value]) => [
        name,
        Object.entries(repliesOf("x", value))
          .filter(([, { lost: reason }]) => reason)
          .map(([key, reply]) => `${key} ${said(reply)}`),
      ]),
    ),
  );
}

const inputLines = (inputs) =>
  inputs.map(([id, bytes]) => `${id}\t${Buffer.from(bytes).toString("hex")}\n`).join("");

/** The answers by input and kind. */
function answers(output) {
  const found = new Map();
  for (const line of output.split("\n")) {
    const [id, kind, ...rest] = line.split(" ");
    if (id) found.set(`${id} ${kind}`, rest.join(" "));
  }
  return found;
}

/** The answers that differ, by the group of the input. */
function differences(expected, actual, about = () => true) {
  const found = {};
  for (const key of new Set([...expected.keys(), ...actual.keys()])) {
    if (!about(key) || expected.get(key) === actual.get(key)) continue;
    const group = key.split("/")[0];
    (found[group] ??= []).push(key);
  }
  return found;
}

const counted = (groups) =>
  Object.fromEntries(Object.entries(groups).map(([group, keys]) => [group, keys.length]));

async function compare(scratch, mara, row) {
  const trial = new Trial(scratch, "trial");
  const damaged = Object.entries(DAMAGE).map(([name, [from, to, group]]) => {
    const copy = new Trial(scratch, name);
    copy.edit(READER, from, to);
    return { name, group, copy };
  });
  const cased = run("python3", ["-I", path.join(SOURCES, "cases.py"), checkout]);
  const building = [
    buildReference(scratch),
    trial.native(),
    cased,
    messages(path.join(scratch, "messages"), mara, CASES),
  ];
  // The controls build two at a time, each in a store of its own.
  const queue = [...damaged];
  const controls = async () => {
    for (let next = queue.shift(); next; next = queue.shift())
      next.program = await next.copy.native();
  };
  const [[reference, program, generated, { found: real, said: says }]] = await together([
    together(building),
    controls(),
    controls(),
  ]);
  const [module] = await together([trial.web(), checkReplies(scratch, mara, says, row)]);

  const own = ownTexts();
  const texts = [
    ...own.shown.map(([given], index) => [`own-shown/${index}`, given]),
    ...own.streamed.map(([given], index) => [`own-streamed/${index}`, given]),
  ];
  const sent = Object.values(real).flat();
  const input = generated.stdout + inputLines([...texts, ...sent]);
  const file = path.join(scratch, "inputs.tsv");
  fs.writeFileSync(file, input);
  const engine = path.join(scratch, "engine.tsv");
  fs.writeFileSync(
    engine,
    inputLines([...real.blocks, ...real.printed].filter(([, bytes]) => /\\u000[8c]/.test(bytes))),
  );
  const envelopes = path.join(scratch, "envelopes.tsv");
  fs.writeFileSync(envelopes, inputLines([...real.asked, ...real.answered]));

  const [expected, actual, std, strict, again, engineAgain, ...broken] = await together([
    lines(reference, "read", file),
    lines(program, "read", file),
    lines(program, "std", file),
    lines(program, "strict", file),
    lines(program, "envelope", envelopes),
    lines(program, "envelope", engine),
    ...damaged.map(({ program: damagedProgram }) => lines(damagedProgram, "read", file)),
  ]);
  const want = answers(expected);
  const groups = {};
  for (const line of input.split("\n"))
    if (line) groups[line.split("/")[0]] = (groups[line.split("/")[0]] ?? 0) + 1;
  console.error(
    `${input.split("\n").length - 1} inputs: ${JSON.stringify(groups)}; ${want.size} answers of serde_json`,
  );

  // Every group must have inputs, so that none is compared by its absence.
  const kinds = [...Object.keys(real), "own-shown", "own-streamed"];
  row(
    "inputs/every-kind",
    kinds,
    kinds.filter((kind) => groups[kind] > 0),
  );
  const explain = (found) => {
    for (const key of Object.values(found).flat().slice(0, 5))
      console.error(`${key}\n  expected: ${want.get(key)?.slice(0, 300)}`);
    return counted(found);
  };
  row(
    "read/native",
    { answers: want.size, differ: {} },
    { answers: answers(actual).size, differ: explain(differences(want, answers(actual))) },
  );
  const web = runWeb(module, input);
  row(
    "read/wasm",
    { imports: [], answers: want.size, differ: {} },
    {
      imports: web.imports,
      answers: answers(web.output).size,
      differ: explain(differences(want, answers(web.output))),
    },
  );

  // The expected texts in the tests are serde_json's.
  const wrong = [];
  own.shown.forEach(([given, text], index) => {
    const id = `own-shown/${index}`;
    if ((want.get(`${id} value`) ?? want.get(`${id} error`)) !== text) wrong.push(given);
  });
  own.streamed.forEach(([given, text], index) => {
    // The tests stop at the first fault.
    const all = want.get(`own-streamed/${index} stream`);
    if (!all.startsWith(text) || (!text.includes(": ") && all !== text)) wrong.push(given);
  });
  row("tests/texts-of-serde", [], wrong);

  // The standard library writes a message of Mara with the bytes of serde_json.
  const written = again.split("\n").filter(Boolean);
  row(
    "write/envelopes",
    { some: true, differ: [] },
    { some: written.length > 0, differ: written.filter((line) => !line.endsWith(" true")) },
  );

  // The control: it does not write the text of the engine, which is why that has its own writer.
  const others = engineAgain.split("\n").filter(Boolean);
  row(
    "control/engine-text",
    { some: true, same: [] },
    { some: others.length > 0, same: others.filter((line) => line.endsWith(" true")) },
  );

  // The controls that read.
  // The standard library words its refusals in its own way, so only what it refuses counts.
  const accepted = (output) =>
    new Map([...answers(output)].map(([key, text]) => [key, key.endsWith(" error") ? "" : text]));
  const read = accepted(expected);
  const plain = (key) => !key.endsWith(" stream");
  for (const [name, output] of Object.entries({ std, strict })) {
    const found = differences(read, accepted(output), plain);
    console.error(`control ${name}: ${JSON.stringify(counted(found))}`);
    row(`control/${name}`, true, Object.keys(found).length > 0);
  }
  damaged.forEach(({ name, group }, index) => {
    const found = differences(want, answers(broken[index]));
    console.error(`control ${name}: ${JSON.stringify(counted(found))}`);
    row(`control/${name}`, true, group in found);
  });
}

/** Documents of `n` parts that a reader could take more than linear work for. */
const count = (n, part) => Array.from({ length: n }, (_, index) => part(index)).join(",");
const SHAPES = {
  "members in reverse order": (n) =>
    `{${count(n, (i) => `"k${String(n - i).padStart(8, "0")}":${i}`)}}`,
  "members in random order": (n) =>
    `{${count(n, (i) => `"k${String((i * 7919) % n).padStart(8, "0")}":${i}`)}}`,
  "one repeated key": (n) => `{${count(n, (i) => `"k":${i}`)}}`,
  "escapes in one string": (n) => `"${"\\u00e9\\b".repeat(n)}"`,
  "lines before a fault": (n) => `[\n${"1,\n".repeat(n)}x`,
  floats: (n) => `[${count(n, (i) => `${i}.37e-3`)}]`,
  "lists of 100 levels": (n) => `[${count(n / 100, () => "[".repeat(100) + "]".repeat(100))}]`,
};
const SIZES = [100_000, 200_000, 400_000, 800_000];
/** Sorting takes n log n steps, which is 2.12 at these sizes. */
const LARGEST_STEP = 2.4;

/** The instructions of a program in user space, without those it needs for an empty document. */
async function instructions(program, file) {
  const args = ["stat", "-x,", "-e", "instructions:u", "--", program, "work", file];
  const { stderr } = await run("perf", args, { env: { ...process.env, LC_ALL: "C" } });
  const found = Number(stderr.match(/^(\d+),/m)?.[1]);
  if (!found) throw new Error(`perf counted no instructions: ${stderr}`);
  return found;
}

async function growth(scratch, row) {
  const trial = new Trial(scratch, "trial");
  const [serde, blood] = await together([buildReference(scratch), trial.native()]);
  const writeInput = (name, text) => {
    const file = path.join(scratch, name);
    fs.writeFileSync(file, `x\t${Buffer.from(text).toString("hex")}\n`);
    return file;
  };
  await together(
    Object.entries(SHAPES).map(async ([shape, make], index) => {
      const files = SIZES.map((n) => writeInput(`shape-${index}-${n}`, make(n)));
      // The same bytes in a string that needs no work give what the program spends around the reader.
      const blanks = SIZES.map((n) =>
        writeInput(`blank-${index}-${n}`, " ".repeat(Buffer.byteLength(make(n)))),
      );
      for (const [name, program] of Object.entries({ serde, blood })) {
        const counts = [];
        for (const [at, file] of files.entries())
          counts.push(
            (await instructions(program, file)) - (await instructions(program, blanks[at])),
          );
        const steps = counts.slice(1).map((value, at) => value / counts[at]);
        console.error(
          `${shape}, ${name}: ${counts.map((value) => (value / 1e6).toFixed(1)).join(" ")} M, ratios ${steps.map((step) => step.toFixed(2)).join(" ")}`,
        );
        if (name === "blood")
          row(
            `growth/${shape}`,
            true,
            steps.every((step) => step < LARGEST_STEP),
          );
      }
    }),
  );
}

async function main() {
  const { values, positionals } = parseArgs({
    allowPositionals: true,
    options: { growth: { type: "boolean" } },
  });
  if (positionals.length > (values.growth ? 0 : 1))
    throw new Error("name one executable, or --growth");
  const mara = path.resolve(checkout, positionals[0] ?? "target/debug/mara");
  if (!values.growth) fs.accessSync(mara, fs.constants.X_OK);
  const temporary = process.env.TMPDIR || path.join(os.homedir(), ".tmp");
  fs.mkdirSync(temporary, { recursive: true, mode: 0o700 });
  const scratch = fs.realpathSync(fs.mkdtempSync(path.join(temporary, "mara-json-")));
  const rows = [];
  const row = (id, expected, actual) => rows.push({ id, expected, actual });
  try {
    if (values.growth) await growth(scratch, row);
    else await compare(scratch, mara, row);
  } finally {
    fs.rmSync(scratch, { recursive: true, force: true });
  }
  const file = path.join(checkout, `target/verify/json${values.growth ? "-growth" : ""}.json`);
  const text = `[\n${rows.map((entry) => JSON.stringify(entry)).join(",\n")}\n]`;
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, `${text}\n`);
  console.log(text);
  const failed = rows.filter(
    ({ expected, actual }) => JSON.stringify(expected) !== JSON.stringify(actual),
  );
  for (const { id } of failed) console.error(`failed: ${id}`);
  console.error(`${rows.length - failed.length} of ${rows.length} checks pass; rows in ${file}`);
  if (failed.length) process.exitCode = 1;
}

main().catch((error) => {
  console.error(`json: ${error.message}`);
  process.exitCode = 2;
});
