// Compares how Blood and Rust read the configuration, the schema, include patterns and repository URLs
// (docs/distribution.mara.md, ADR-PORT-TOOLS), as a native program and as a WebAssembly module without
// imports.
//
//   dev verify toml [SEED [COUNT]]
//
// Both read the same records of reference/toml/records.mjs and print every value with its span, what the
// configuration and the schema hold, and each diagnostic with its line and words. Every byte must agree: no
// difference is allowed for, in wording either. Then each of the planted faults must show in a part of the
// same records. SEED gives other random records and COUNT their number. It prints one JSON array with a row
// {id, expected, actual} for each check and exits as `dev verify cli` does. It needs Blood, Clang, `wasm-ld`
// and Cargo.
//
// Needs Blood, Clang, `wasm-ld`, Git and Cargo. Takes 50 s for 53 checks on about 70,000 records,
// by default. Rows in `target/verify/toml.json`.
//
// @mara verifies ADR-PORT-TOOLS

import fs from "node:fs";
import path from "node:path";
import { Worker, isMainThread, parentPort, workerData } from "node:worker_threads";
import { Copy, run, verify } from "./blood-copy.mjs";
import { checkout } from "./support.mjs";
import { groups } from "./toml/records.mjs";

const TARGET = path.join(checkout, "target/verify");
const USAGE = "usage: dev verify toml [SEED [COUNT]]";
const COUNT = 40_000;
/** The records go to the programs in so many parts, two at once with three processes or threads each. */
const PARTS = 8;
/** How many records of each group the planted faults are looked for in, and the size of those all taken. */
const SAMPLE = 1000;
const SMALL = 100;
/** Copies of the workspace that take the planted faults, side by side. */
const PLANTERS = 3;

/** Each must change an answer: a name, a file below blood/, its text and what replaces it. */
const FAULTS = [
  // What the reader remembers of the tables it made.
  [
    "a-dotted-key-leaves-no-mark",
    "tomlread/tree",
    "if dotted { d.tables[next].dotted = true }",
    "",
  ],
  [
    "a-later-header-keeps-the-first-span",
    "tomlread/tree",
    "d.tables[parent].entries[i].value.at = at",
    "",
  ],
  [
    "a-header-extends-any-array",
    "tomlread/tree",
    "if d.arrays[id].of_tables { d.arrays[id].items.push(move member); return }",
    "d.arrays[id].items.push(move member)\n        return",
  ],
  // One key of a table that just grew its index.
  ["the-index-misses-a-key", "tomlread/tree", "count + 1 >= INDEXED {", "count + 1 > INDEXED {"],
  ["one-level-deeper", "tomlread/lexer", "DEPTH: u64 = 80", "DEPTH: u64 = 81"],
  ["a-surrogate-is-text", "tomlread/scalar", "value >= 0xD800", "value >= 0xD801"],
  ["a-line-starts-late", "engine/toml_file", "start <= offset", "start < offset"],
  [
    "problems-of-a-line-lose-their-order",
    "engine/toml_file",
    "a.line.cmp(b.line)",
    "if a.line == b.line { b.message.cmp(a.message) } else { a.line.cmp(b.line) }",
  ],
  ["a-character-is-a-byte", "engine/pattern", "n += char_length(name[n])", "n += 1"],
  [
    "languages-come-by-name",
    "engine/config",
    "a, b => table.entries[a].key_at.start.cmp(table.entries[b].key_at.start)",
    "a, b => a.cmp(b)",
  ],
  [
    "a-test-query-outlives-its-grammar",
    "engine/config",
    "if grammar is .None { tests = .None }",
    "",
  ],
  ["an-hour-and-a-second", "engine/rules", "seconds <= MAX", "seconds <= 1 + MAX"],
  [
    "a-taken-name-is-free-for-another-kind",
    "engine/rules",
    "for kind in kinds {\n        let .Some(held)",
    "for kind in kinds {\n        names = std.BTreeMap.new()\n        let .Some(held)",
  ],
  [
    "a-later-relation-can-be-an-inverse",
    "engine/schema",
    "(earlier.is_some() || relations.get(name.name).is_some())",
    "earlier.is_some()",
  ],
  [
    "the-last-run-of-zeros-is-short",
    "engine/repository",
    "if run > longest {",
    "if run >= longest {",
  ],
  ["one-word-of-a-message", "engine/schema", "lists no target type", "lists no target types"],
];

/** A record as the programs read it: a kind, a length in four bytes, and the contents. */
function encoded(records) {
  return Buffer.concat(
    records.flatMap(({ kind, bytes }) => {
      const head = Buffer.alloc(5, kind);
      head.writeUInt32LE(bytes.length, 1);
      return [head, bytes];
    }),
  );
}

/** One answer for each of `count` records, as Latin-1 text. None when there are more, fewer or other bytes. */
function answersOf(bytes, count) {
  const answers = bytes.toString("latin1").split("\xff");
  return answers.pop() === "" && answers.length === count ? answers : [];
}

async function ask(program, input) {
  const options = { encoding: "buffer", maxBuffer: 2 ** 30 };
  const { status, stdout, stderr } = await run(program, [], options, input);
  if (status !== 0) throw new Error(`${program} exits with ${status}: ${stderr}`);
  return stdout;
}

/** The answer of the WebAssembly module, which gets no import, in this thread. */
function askModule({ module, input, size }) {
  const { exports } = new WebAssembly.Instance(module, {});
  exports.__wasm_call_ctors?.();
  const from = exports.blood_alloc(input.length + 1, 16) >>> 0;
  const to = exports.blood_alloc(size, 16) >>> 0;
  if (!from || !to) throw new Error("the WebAssembly module has no memory");
  new Uint8Array(exports.memory.buffer).set(input, from);
  const length = Number(exports.tomlprobe_run(from, input.length, to, size));
  if (length > size) throw new Error(`the WebAssembly module answers with ${length} bytes`);
  return Uint8Array.from(new Uint8Array(exports.memory.buffer, to, length));
}

const askInThread = (module, input, size) =>
  new Promise((resolve, reject) => {
    const worker = new Worker(import.meta.filename, { workerData: { module, input, size } });
    worker.on("message", (answer) => resolve(Buffer.from(answer)));
    worker.on("error", reject);
    worker.on("exit", (code) => reject(new Error(`the WebAssembly thread ends with ${code}`)));
  });

/** Runs `work` on each item, `width` at a time. */
async function sideBySide(items, width, work) {
  const rest = [...items];
  const next = async () => {
    for (let item = rest.shift(); item !== undefined; item = rest.shift()) await work(item);
  };
  await Promise.all(Array.from({ length: width }, next));
}

/** Builds oracle.rs with the engine of this checkout and the crates of its lock file. */
async function buildOracle() {
  const lock = fs.readFileSync(path.join(checkout, "Cargo.lock"), "utf8");
  const versions = [...lock.matchAll(/^name = "toml"\nversion = "([^"+]+)/gm)];
  if (versions.length !== 1) throw new Error(`Cargo.lock holds ${versions.length} of toml`);
  // Always in the same place, so that a second run compiles nothing.
  const root = path.join(TARGET, "toml-oracle");
  const engine = JSON.stringify(path.join(checkout, "crates/mara-engine"));
  const manifest = `[package]
name = "tomlprobe-oracle"
edition = "2024"

[dependencies]
mara-engine = { path = ${engine} }
toml = { version = "=${versions[0][1]}", default-features = false, features = ["std", "parse"] }

[workspace]

[profile.dev]
opt-level = 1
`;
  const source = fs.readFileSync(path.join(checkout, "reference/toml/oracle.rs"), "utf8");
  fs.mkdirSync(path.join(root, "src"), { recursive: true });
  const files = { "Cargo.toml": manifest, "Cargo.lock": lock, "src/main.rs": source };
  for (const [name, text] of Object.entries(files)) {
    const file = path.join(root, name);
    // Cargo removes from the copied lock what this program does not need.
    if (name === "Cargo.lock" || !fs.existsSync(file) || fs.readFileSync(file, "utf8") !== text)
      fs.writeFileSync(file, text);
  }
  const target = path.join(TARGET, "toml-target");
  const env = { ...process.env, CARGO_TARGET_DIR: target };
  const { status, stderr } = await run("cargo", ["build", "--quiet", "--jobs", "3"], {
    cwd: root,
    env,
  });
  if (status !== 0) throw new Error(`cargo build: ${stderr}`);
  return path.join(target, "debug/tomlprobe-oracle");
}

/** Puts the programs of reference/toml/ into a copy of the workspace. */
function addProbes(copy) {
  const names = ["tomlprobe", "tomlprobe_host", "tomlprobe_web"];
  for (const name of names)
    fs.cpSync(path.join(checkout, "reference/toml", name), copy.file(`blood/${name}`), {
      recursive: true,
    });
  const added = names.map((name) => `"${name}", `).join("");
  copy.edit("blood/workspace.blood", "members: [", `members: [${added}`);
}
const buildNative = (copy) =>
  copy.build(["build", "tomlprobe_host.main", "--release", "-o", "../tomlprobe.native"]);

/** What differs between two answers, for a reader: the first lines that do. */
function explain(id, { bytes }, wanted, given = "") {
  const decoded = (text = "nothing") => Buffer.from(text, "latin1").toString("utf8").slice(0, 400);
  const [one, other] = [wanted.split("\n"), given.split("\n")];
  const line = one.findIndex((each, index) => each !== other[index]);
  const at = line < 0 ? one.length : line;
  console.error(
    `${id}: ${JSON.stringify(bytes.toString("utf8").slice(0, 600))}\n  Rust:  ${decoded(one[at])}\n  Blood: ${decoded(other[at])}`,
  );
}

const DIAGNOSTIC = /^\.mara\/(config|schema)\.toml:\d+/gm;

/** Compares both builds with Rust on all records, and says what the generators reached. */
async function compare(copy, all, oracle, native, module) {
  const rows = new Map();
  for (const { name, records } of all)
    for (const build of ["native", "wasm"])
      rows.set(`answers/${name}-${build}`, { records: records.length, different: 0, given: 0 });
  // Files with no problem and with several, without which the values or the order would go unchecked.
  const reached = { configurations: [0, 0], schemas: [0, 0] };
  const flat = all.flatMap(({ name, records }) => records.map((record) => ({ ...record, name })));
  await sideBySide([...Array(PARTS).keys()], 2, async (part) => {
    const records = flat.filter((_, index) => index % PARTS === part);
    const input = encoded(records);
    const [rust, blood] = await Promise.all([ask(oracle, input), ask(native, input)]);
    const wasm = await askInThread(module, input, rust.length + 65536);
    const wanted = answersOf(rust, records.length);
    if (!wanted.length) throw new Error("Rust does not answer each record once");
    for (const [build, answer] of Object.entries({ native: blood, wasm })) {
      const given = answersOf(answer, records.length);
      records.forEach((record, index) => {
        const id = `answers/${record.name}-${build}`;
        const row = rows.get(id);
        if (given[index] !== undefined) row.given += 1;
        if (wanted[index] === given[index]) return;
        row.different += 1;
        if (row.different <= 2) explain(id, record, wanted[index], given[index]);
      });
    }
    records.forEach(({ name }, index) => {
      if (!Object.hasOwn(reached, name)) return;
      const kind = name === "schemas" ? "schema" : "config";
      const found = [...wanted[index].matchAll(DIAGNOSTIC)].filter((each) => each[1] === kind);
      if (found.length === 0) reached[name][0] += 1;
      if (found.length > 3) reached[name][1] += 1;
    });
  });
  for (const [id, { records, different, given }] of rows)
    copy.row(id, { records, different: 0 }, { records: given, different });
  for (const [name, [valid, several]] of Object.entries(reached)) {
    console.error(`${name}: ${valid} without a problem, ${several} with more than three`);
    copy.row(
      `reached/${name}`,
      { valid: true, several: true },
      { valid: valid > 0, several: several > 0 },
    );
  }
}

/** Plants every fault in turn in one of a few copies, and looks for it in a part of the records. */
async function plant(copy, all, planters, oracle) {
  const sample = all.flatMap(({ records }) => {
    const step = Math.max(1, Math.floor(records.length / SAMPLE));
    return records.filter(({ bytes }, index) => bytes.length <= SMALL || index % step === 0);
  });
  const input = encoded(sample);
  const wanted = answersOf(await ask(oracle, input), sample.length);
  if (!wanted.length) throw new Error("Rust does not answer each record once");
  // The control: an answer or a byte too many, and an answer too few, are no answers.
  const whole = Buffer.from(`${wanted.join("\xff")}\xff`, "latin1");
  const extra = (text) => Buffer.concat([whole, Buffer.from(text, "latin1")]);
  const framed = [
    whole,
    extra("x\xff"),
    extra("x"),
    whole.subarray(0, whole.lastIndexOf(0xff, -2) + 1),
  ];
  copy.row(
    "control/framing",
    [sample.length, 0, 0, 0],
    framed.map((bytes) => answersOf(bytes, sample.length).length),
  );
  const changed = async (program) => {
    const given = answersOf(await ask(program, input), sample.length);
    return wanted.filter((answer, index) => answer !== given[index]).length;
  };
  const rest = [...FAULTS];
  await sideBySide(planters, PLANTERS, async (planter) => {
    // Without a fault the same copy, build and records show no difference.
    copy.row(`faults/none-${planter.root.at(-1)}`, 0, await changed(await buildNative(planter)));
    for (let fault = rest.shift(); fault; fault = rest.shift()) {
      const [name, file, from, to] = fault;
      const restore = planter.edit(`blood/${file}.blood`, from, to);
      const count = await changed(await buildNative(planter));
      restore();
      console.error(`${name}: ${count} of ${sample.length} answers change`);
      copy.row(`faults/${name}`, { found: true }, { found: count > 0 });
    }
  });
}

/** A malformed argument is an error of the caller, not a comparison of some other records. */
async function checkArguments(copy) {
  const wrong = [
    ["x"],
    [""],
    ["-1"],
    ["1.5"],
    ["1234567890"],
    ["1", "x"],
    ["1", "0"],
    ["1", "2", "3"],
  ];
  await Promise.all(
    wrong.map(async (args) => {
      const { status, stdout, stderr } = await run(process.execPath, [
        import.meta.filename,
        ...args,
      ]);
      copy.row(
        `arguments/refuses ${JSON.stringify(args)}`,
        { status: 2, stdout: "", says: true },
        { status, stdout, says: stderr.includes(USAGE) },
      );
    }),
  );
}

const checkAll = (seed, count) =>
  async function toml(copy) {
    const all = groups(seed, count).map(({ name, kind, records }) => ({
      name,
      records: records.map((record) => ({ kind: kind.charCodeAt(0), bytes: Buffer.from(record) })),
    }));
    await checkArguments(copy);
    const planters = Array.from(
      { length: PLANTERS },
      (_, at) => new Copy(copy.scratch, `planter-${at}`),
    );
    for (const each of [copy, ...planters]) addProbes(each);
    const web = ["build", "tomlprobe_web", "--release", "--target", "wasm32-unknown-unknown"];
    // The first build of each copy is the long one.
    const [oracle, [native, wasm]] = await Promise.all([
      buildOracle(),
      (async () => [
        await buildNative(copy),
        await copy.build([...web, "--emit", "cdylib", "-o", "../tomlprobe.wasm"]),
      ])(),
      ...planters.map(buildNative),
    ]);
    const module = new WebAssembly.Module(fs.readFileSync(wasm));
    copy.row("wasm/imports", [], WebAssembly.Module.imports(module));
    await compare(copy, all, oracle, native, module);
    await plant(copy, all, planters, oracle);
    copy.rows.sort((a, b) => (a.id < b.id ? -1 : 1));
  };

if (isMainThread) {
  const [seed = "1", count = String(COUNT), ...more] = process.argv.slice(2);
  if (more.length || !/^\d{1,9}$/.test(seed) || !/^[1-9]\d{0,6}$/.test(count)) {
    console.error(USAGE);
    process.exitCode = 2;
  } else await verify("toml", [checkAll(Number(seed), Number(count))]);
} else parentPort.postMessage(askModule(workerData));
