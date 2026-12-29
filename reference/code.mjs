// Compares how Blood and Rust read the markers, declarations and tests of code files
// (docs/distribution.mara.md, ADR-PORT-TOOLS), as a native program and as a WebAssembly module without
// imports.
//
//   dev verify code [SEED [COUNT]]
//
// The Rust program first runs every pinned grammar on the files of this repository, on the examples of the
// tests of code markers and on edited ones, and copies the nodes and captures. Blood must make the same
// syntax of them, and then the same markers, owners, declarations, tests and modules. Both also read the
// generated records of reference/code/records.mjs, with ranges that no grammar gives, and projects with
// their links, problems and a rename. Every byte must agree. Then each of the planted faults must show in a
// part of the same records, and each planted slowdown in the growth tests of blood/engine/. The scan of nested
// declarations also keeps the bound that Rust sets for its elapsed time, in a native release build. SEED gives
// other random records and COUNT their number. It prints one JSON array with a row {id, expected, actual} for
// each check and exits as `dev verify cli` does.
//
// Needs Blood, Clang, `wasm-ld`, Git and Cargo. Takes 60 s for 148 checks on about 47,000 records, by
// default. Rows in `target/verify/code.json`.
//
// @mara verifies ADR-PORT-TOOLS

import fs from "node:fs";
import path from "node:path";
import { Worker, isMainThread, parentPort, workerData } from "node:worker_threads";
import { Copy, answersOf, checkFraming, run, verify } from "./blood-copy.mjs";
import { groups, parts, sources, sourcesRecord } from "./code/records.mjs";
import { checkout } from "./support.mjs";

const TARGET = path.join(checkout, "target/verify");
const USAGE = "usage: dev verify code [SEED [COUNT]]";
const COUNT = 40_000;
/** The records go to the programs in so many parts, two at once with three processes or threads each. */
const PARTS = 8;
/** How many records of each group the planted faults are looked for in, none longer than LONG. */
const SAMPLE = 1500;
const LONG = 20_000;
/** Copies of the workspace that take the planted faults, side by side. */
const PLANTERS = 3;

/** Each must change an answer: a name, a file of blood/engine/, its text and what replaces it. */
const FAULTS = [
  // Which of several nodes at one place counts.
  ["equal-nodes-both-declare", "outline", "found.dedup_by({ a, b => a.range == b.range })", ""],
  ["the-inner-one-comes-first", "outline", "b.end.cmp(a.end)", "a.end.cmp(b.end)"],
  [
    "a-child-outlives-its-parent",
    "outline",
    "range.end = std.num.min(range.end, declarations[parent - 1].range.end)",
    "",
  ],
  ["the-inner-one-takes-the-attributes", "outline", "&& !attributed.contains(below)", ""],
  // What is remembered from earlier nodes.
  [
    "an-ancestor-is-jumped-over",
    "outline",
    "if node.jump == 0 || holds(node.jump - 1)",
    "if node.jump == 0",
  ],
  [
    "a-short-node-uncovers-a-long-one",
    "outline",
    "std.num.max(cover.inside, cover.ranges[cover.next].end)",
    "cover.ranges[cover.next].end",
  ],
  ["a-line-inherits-its-tests", "outline", "occurrences.clear()", ""],
  // Places in the text.
  ["a-form-feed-is-text", "outline", "b == '\\x0c' || ", ""],
  [
    "a-comment-of-the-same-column-stays",
    "outline",
    "{ index => comments[index].column > column }",
    "{ index => comments[index].column >= column }",
  ],
  [
    "a-marker-ends-before-its-comment",
    "code",
    "maras[next] + MARA.len > comment.end",
    "maras[next] + MARA.len >= comment.end",
  ],
  // Words of a marker.
  [
    "a-carriage-return-is-of-the-id",
    "code",
    "if contents[at - 1] != '\\r' { text_end = at }",
    "text_end = at",
  ],
  ["a-star-closes-no-comment", "code", "shared: 1 }", "shared: 0 }"],
  ["the-first-prefix-counts", "code", "prefix.len() >= (longest ?? 0)", "longest.is_none()"],
  // Bodies of tests.
  ["a-close-counts-twice", "captures", "close <= start", "close < start"],
  ["a-body-goes-on-at-its-indent", "captures", "text - start <= indent", "text - start < indent"],
  // Links.
  [
    "an-item-is-linked-twice",
    "code_links",
    "held.is_empty() || held[held.len() - 1] != index",
    "true",
  ],
  [
    "problems-keep-their-order",
    "code_links",
    "fallbacks.sort_by({ a, b => a.line.cmp(b.line) })",
    "",
  ],
  [
    "a-rename-decodes-the-file",
    "code_links",
    "contents.push_bytes(bytes[copied..at])",
    "contents.push_str(std.text.from_utf8_lossy(bytes[copied..at].to_vec()))",
  ],
  ["a-layer-key-forgets-the-paths", "code_links", "key.bytes(file.path)", ""],
  ["one-word-of-a-message", "code_links", "does not lead from code;", "leads not from code;"],
];

/** The growth tests of the engine. */
const GROWTH = "engine.code.code_files_growth_per_doubling";
const GROWTH_BYTES = "engine.code.code_files_bytes_growth_per_doubling";
const NESTED = "engine.code.nested declarations end in work proportional to the file";
const NESTED_BYTES = "engine.code.nested declarations end in bytes proportional to the file";
/** The same scan by the clock, in a file that only the copies of this check have. */
const ELAPSED = "engine.code.nested declarations end in time proportional to the file";
const ELAPSED_FILE = "engine/elapsed_tests.blood";
/** What the assertion of growth says in all of them, and no other one there. */
const GREW = /^(assertion_failed: |blood failure: assert failed in [^\n]*\n)".*: \d+ after \d+/;

/** Each gives the same answers with more work, in the form of FAULTS, and then the tests that must fail. */
const SLOW = [
  [
    "ancestors-one-by-one",
    "outline",
    "if node.jump == 0 || holds(node.jump - 1) { node.parent } else { node.jump }",
    "node.parent",
    [GROWTH],
  ],
  [
    "a-line-is-read-for-each-marker",
    "code",
    "if mara < from { mara = std.bytes.find(contents, from, count, MARA) }",
    "mara = std.bytes.find(contents, starts[line - 1], count, MARA)\n            if mara < from { mara = std.bytes.find(contents, from, count, MARA) }\n            for i in starts[line - 1]..from { if contents[i] == 0 { break } }",
    [GROWTH],
  ],
  [
    // One step for many bytes, so that the test ends within the steps that Blood gives it.
    "blank-space-is-walked-for-each-declaration",
    "outline",
    "    if inside == 0 || comments[inside - 1].after < range.end {",
    "    if inside > 0 {\n        let at = comments[inside - 1].start\n        while at < comments[inside - 1].after { at += 150 }\n    }\n    if inside == 0 || comments[inside - 1].after < range.end {",
    [NESTED],
  ],
  [
    // One step for the whole copy, so that only its bytes and its time show it.
    "the-lines-are-copied-for-each-declaration",
    "outline",
    "first_line: page.line(range.start)\n            last_line",
    "first_line: if syntax.comments.is_empty() { page.line(range.start) } else { line_at(page.starts.clone(), range.start) }\n            last_line",
    [GROWTH_BYTES, NESTED_BYTES],
    [ELAPSED],
  ],
];
/** The control: an engine that stops in every test has not grown. */
const STOPS = ["outline", "    let at = item\n", "    let at = item + 1_000_000\n"];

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

/** What ends each answer, a byte that no text holds. */
const END = "\xff";

async function ask(program, input, args = [], env = process.env) {
  const options = { encoding: "buffer", maxBuffer: 2 ** 30, env };
  const { status, stdout, stderr } = await run(program, args, options, input);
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
  const length = Number(exports.codeprobe_run(from, input.length, to, size));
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

/** The functions of grammar.rs that no crate exports, from their first lines to their ends. */
function privateFunctions() {
  const source = fs.readFileSync(path.join(checkout, "crates/mara/src/grammar.rs"), "utf8");
  return ["starts_line", "extend", "body_end"]
    .map((name) => {
      const found = source.match(new RegExp(`^fn ${name}\\([^]*?^}\\n`, "m"));
      if (!found) throw new Error(`crates/mara/src/grammar.rs has no ${name}`);
      return `pub ${found[0]}`;
    })
    .join("\n");
}

/** Builds oracle.rs with the crates of this checkout and those of its lock file. */
async function buildOracle() {
  const lock = fs.readFileSync(path.join(checkout, "Cargo.lock"), "utf8");
  // Always in the same place, so that a second run compiles nothing.
  const root = path.join(TARGET, "code-oracle");
  const crate = (name) => JSON.stringify(path.join(checkout, "crates", name));
  // The profile of the workspace, whose builds of other crates are then used again.
  const manifest = `[package]
name = "codeprobe-oracle"
edition = "2024"

[dependencies]
mara = { path = ${crate("mara")} }
mara-engine = { path = ${crate("mara-engine")} }
tree-sitter = { version = "0.27.0", features = ["wasm"] }

[workspace]

[profile.dev]
debug = "line-tables-only"

[profile.dev.package."*"]
opt-level = 1
`;
  const files = {
    "Cargo.toml": manifest,
    "Cargo.lock": lock,
    "src/main.rs": fs.readFileSync(path.join(checkout, "reference/code/oracle.rs"), "utf8"),
    "src/private.rs": privateFunctions(),
  };
  fs.mkdirSync(path.join(root, "src"), { recursive: true });
  for (const [name, text] of Object.entries(files)) {
    const file = path.join(root, name);
    // Cargo removes from the copied lock what this program does not need.
    if (name === "Cargo.lock" || !fs.existsSync(file) || fs.readFileSync(file, "utf8") !== text)
      fs.writeFileSync(file, text);
  }
  const target = path.join(checkout, "target");
  const { status, stderr } = await run("cargo", ["build", "--quiet", "--jobs", "4"], {
    cwd: root,
    env: { ...process.env, CARGO_TARGET_DIR: target },
    timeout: 1_800_000,
  });
  if (status !== 0) throw new Error(`cargo build: ${stderr}`);
  return path.join(target, "debug/codeprobe-oracle");
}

/** Has the Rust program read sources with the grammars: `{ records, found }`, with the answers in `records`. */
async function readSources(copy, oracle, seed, count) {
  const all = sources(seed, count);
  // A busy machine must not end a parse that has a limit of its own.
  const env = {
    ...process.env,
    XDG_CACHE_HOME: path.join(copy.scratch, "grammars"),
    MARA_TEST_GRAMMAR_LOAD_MS: "120000",
    MARA_TEST_GRAMMAR_BUDGET_MS: "120000",
  };
  const answers = parts(await ask(oracle, sourcesRecord(all), ["events"], env));
  const records = [];
  const found = [];
  let at = 0;
  for (const { language, groups } of all)
    for (const [group, files] of Object.entries(groups))
      for (const _ of files) {
        const [bytes, wanted, syntax] = answers.slice(at, (at += 3));
        records.push({
          name: `${group}-${language}`,
          kind: "c".charCodeAt(0),
          bytes,
          wanted: wanted.toString("latin1"),
        });
        if (group !== "files") found.push(syntax);
      }
  if (at !== answers.length) throw new Error(`${answers.length} answers for ${at / 3} files`);
  return { records, found };
}

/** Puts the programs of reference/code/ into a copy of the workspace. */
function addProbes(copy) {
  const names = ["codeprobe", "codeprobe_host", "codeprobe_web"];
  for (const name of names)
    fs.cpSync(path.join(checkout, "reference/code", name), copy.file(`blood/${name}`), {
      recursive: true,
    });
  const added = names.map((name) => `"${name}", `).join("");
  copy.edit("blood/workspace.blood", "members: [", `members: [${added}`);
}
const buildNative = (copy) =>
  copy.build(["build", "codeprobe_host.main", "--release", "-o", "../codeprobe.native"]);

/** What differs between two answers, for a reader: the first lines that do. */
function explain(id, { bytes }, wanted, given = "") {
  const decoded = (text = "nothing") => Buffer.from(text, "latin1").toString("utf8").slice(0, 400);
  const [one, other] = [wanted.split("\n"), given.split("\n")];
  const line = one.findIndex((each, index) => each !== other[index]);
  const at = line < 0 ? one.length : line;
  console.error(
    `${id}: ${JSON.stringify(bytes.toString("latin1").slice(0, 1500))}\n  Rust:  ${decoded(one[at])}\n  Blood: ${decoded(other[at])}`,
  );
}

/** The answers of Rust to `records`, of which the real files have theirs. */
async function answersOfRust(oracle, records) {
  const asked = records.filter(({ wanted }) => wanted === undefined);
  const answers = answersOf("Rust", await ask(oracle, encoded(asked)), END, asked.length);
  return records.map(({ wanted }) => wanted ?? answers.shift());
}

/** Lines that some answers must have, without which a part of the scan would go unchecked. */
const REACHED = {
  "an owner": /^marker .* \d+ is/m,
  "a file's marker": /^marker .* - is/m,
  "a malformed marker": /^marker \d+ (line \d+|-|\d+) is/m,
  "a second occurrence": /^test \d+ to \d+ 2 /m,
  "a nested suite": /^test .*\[[^\]]+::/m,
  "a module's file": /^file \d+ \d+\[/m,
  "a link to two items": /^link .*\[\d+, \d+/m,
  "a target that is not allowed": /disallowed-target/,
  "a refused rename": /^refused /m,
  "a renamed file that is no UTF-8": /^renames .*\] (?:..)*?f[ef]/m,
};

/** Compares both builds with Rust on all records, and says what the records reached. */
async function compare(copy, all, oracle, native, module) {
  const rows = new Map();
  for (const { name } of all)
    for (const build of ["native", "wasm"]) {
      const id = `answers/${name}-${build}`;
      if (!rows.has(id)) rows.set(id, { records: 0, different: 0 });
      rows.get(id).records += 1;
    }
  const reached = Object.fromEntries(Object.keys(REACHED).map((name) => [name, 0]));
  const tests = new Set();
  await sideBySide([...Array(PARTS).keys()], 2, async (part) => {
    const records = all.filter((_, index) => index % PARTS === part);
    const input = encoded(records);
    const [wanted, blood] = await Promise.all([answersOfRust(oracle, records), ask(native, input)]);
    const size = wanted.reduce((sum, answer) => sum + answer.length + 1, 65536);
    const wasm = await askInThread(module, input, size);
    for (const [build, answer] of Object.entries({ native: blood, wasm })) {
      const given = answersOf(build, answer, END, records.length);
      records.forEach((record, index) => {
        const id = `answers/${record.name}-${build}`;
        const row = rows.get(id);
        if (wanted[index] === given[index]) return;
        row.different += 1;
        if (row.different <= 2) explain(id, record, wanted[index], given[index]);
      });
    }
    wanted.forEach((answer, index) => {
      for (const [name, line] of Object.entries(REACHED)) if (line.test(answer)) reached[name] += 1;
      if (/^test \d/m.test(answer)) tests.add(records[index].name);
    });
  });
  for (const [id, { records, different }] of rows)
    copy.row(id, { records, different: 0 }, { records, different });
  for (const [name, count] of Object.entries(reached)) {
    console.error(`${name}: ${count} answers`);
    copy.row(`reached/${name}`, { reached: true }, { reached: count > 0 });
  }
  for (const { language, tests: query } of sources(0, 0))
    if (query)
      copy.row(
        `reached/a test in ${language}`,
        true,
        tests.has(`examples-${language}`) || tests.has(`files-${language}`),
      );
}

/** Plants every fault in turn in one of a few copies, and looks for it in a part of the records. */
async function plant(copy, all, planters, oracle) {
  const byName = Map.groupBy(all, ({ name }) => name);
  const sample = [...byName.values()].flatMap((records) => {
    const step = Math.max(1, Math.floor(records.length / SAMPLE));
    return records.filter(({ bytes }, index) => index % step === 0 && bytes.length <= LONG);
  });
  const input = encoded(sample);
  const wanted = await answersOfRust(oracle, sample);
  const whole = Buffer.from(wanted.map((answer) => answer + END).join(""), "latin1");
  checkFraming(copy, whole, END, sample.length);
  const changed = async (program) => {
    // A fault that leaves an answer out is not found by the answers that are missing.
    const given = answersOf(program, await ask(program, input), END, sample.length);
    return wanted.filter((answer, index) => answer !== given[index]).length;
  };
  const rest = [...FAULTS];
  await sideBySide([...planters.entries()], PLANTERS, async ([index, planter]) => {
    // Without a fault the same copy, build and records show no difference.
    copy.row(`faults/none-${index}`, 0, await changed(await buildNative(planter)));
    for (let fault = rest.shift(); fault; fault = rest.shift()) {
      const [name, file, from, to] = fault;
      const restore = planter.edit(`blood/engine/${file}.blood`, from, to);
      const count = await changed(await buildNative(planter));
      restore();
      console.error(`${name}: ${count} of ${sample.length} answers change`);
      copy.row(`faults/${name}`, { found: true }, { found: count > 0 });
    }
  });
}

/** Work that grows faster than the file, which no answer shows, must fail the growth tests, or that of time. */
async function checkScaling(copy) {
  const measure = async (own, targets) => {
    const { status, choices } = await own.test(targets);
    const failed = choices.filter(({ observation }) => observation?.stop !== "Complete");
    const grew = failed.filter(({ observation }) => GREW.test(observation?.detail));
    return {
      status,
      ran: choices.length,
      failed: failed.length,
      grew: grew.map((each) => each.name).sort(),
    };
  };
  const found = (ran, grew) => ({ status: 1, ran, failed: grew.length, grew });
  const passed = (ran) => ({ status: 0, ran, failed: 0, grew: [] });
  const stopped = (ran) => ({ status: 1, ran, failed: ran, grew: [] });
  const cases = [
    ["code", undefined, passed(4), passed(1)],
    ["control-stops", STOPS, stopped(4), stopped(1)],
    ...SLOW.map(([name, file, from, to, tests, elapsed]) => [
      name,
      [file, from, to],
      found(4, tests),
      elapsed && found(1, elapsed),
    ]),
  ];
  await sideBySide(cases, PLANTERS, async ([name, edit, expected, elapsed]) => {
    // Each with a cache of its own, as the planters.
    const own = new Copy(path.join(copy.scratch, `scaling-${name}`), "first");
    if (edit) own.edit(`blood/engine/${edit[0]}.blood`, edit[1], edit[2]);
    copy.row(`scaling/${name}`, expected, await measure(own, ["engine/code_growth_tests.blood"]));
    if (!elapsed) return;
    own.add(
      `blood/${ELAPSED_FILE}`,
      fs.readFileSync(path.join(checkout, "reference/code/elapsed_tests.blood"), "utf8"),
    );
    const native = ["--engine", "native", "--release", ELAPSED_FILE];
    copy.row(`elapsed/${name}`, elapsed, await measure(own, native));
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
  await sideBySide(wrong, 4, async (args) => {
    const { status, stdout, stderr } = await run(process.execPath, [import.meta.filename, ...args]);
    copy.row(
      `arguments/refuses ${JSON.stringify(args)}`,
      { status: 2, stdout: "", says: true },
      { status, stdout, says: stderr.includes(USAGE) },
    );
  });
}

const checkAll = (seed, count) =>
  async function code(copy) {
    await checkArguments(copy);
    const planters = Array.from(
      { length: PLANTERS },
      // Each with a cache of its own: builds at once that share one can fail, since one replaces an
      // object that another reads.
      (_, at) => new Copy(path.join(copy.scratch, `planter-${at}`), "first"),
    );
    for (const each of [copy, ...planters]) addProbes(each);
    const web = ["build", "codeprobe_web", "--release", "--target", "wasm32-unknown-unknown"];
    // The first build of each copy is the long one.
    const [[oracle, real], [native, wasm]] = await Promise.all([
      (async () => {
        const oracle = await buildOracle();
        return [oracle, await readSources(copy, oracle, seed, Math.ceil(count / 10))];
      })(),
      (async () => [
        await buildNative(copy),
        await copy.build([...web, "--emit", "cdylib", "-o", "../codeprobe.wasm"]),
      ])(),
      ...planters.map(buildNative),
    ]);
    const generated = groups(seed, count, real.found).flatMap(({ name, kind, records }) =>
      records.map((bytes) => ({ name, kind: kind.charCodeAt(0), bytes })),
    );
    const all = [...real.records, ...generated];
    const module = new WebAssembly.Module(fs.readFileSync(wasm));
    copy.row("wasm/imports", [], WebAssembly.Module.imports(module));
    await compare(copy, all, oracle, native, module);
    await Promise.all([plant(copy, all, planters, oracle), checkScaling(copy)]);
    copy.rows.sort((a, b) => (a.id < b.id ? -1 : 1));
  };

if (isMainThread) {
  const [seed = "1", count = String(COUNT), ...more] = process.argv.slice(2);
  if (more.length || !/^\d{1,9}$/.test(seed) || !/^[1-9]\d{0,6}$/.test(count)) {
    console.error(USAGE);
    process.exitCode = 2;
  } else await verify("code", [checkAll(Number(seed), Number(count))]);
} else parentPort.postMessage(askModule(workerData));
