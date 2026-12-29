// Compares how blood/cmark/ and `engine.document` read Markdown with pulldown-cmark and with document.rs of
// the Rust engine (docs/distribution.mara.md, ADR-PORT-SPANS), as a native program and as a WebAssembly
// module without imports.
//
//   dev verify markdown [SEED [COUNT]]
//
// For each document, both sides print every event with its byte range, every definition and everything that
// Mara keeps of the document: items, rows, links, words, references, footnotes, problems. The documents are
// the examples of CommonMark, every Markdown file of this repository and of the pinned release, those of
// reference/cases.mjs, every scalar value beside each delimiter, some that are hard to read in linear time,
// and COUNT generated ones. A missing, cut or extra reply fails. Each planted fault must show in the
// generated documents, or in a growth test if it only costs time. SEED, a number, gives other generated
// documents. It prints one JSON array with a row {id, expected, actual} for each check and exits as
// `dev verify cli` does.
//
// Needs Blood, Clang, `wasm-ld`, Cargo and the Git history back to that release. Takes 60 s for 50
// checks: 214,882 documents, 200,000 of them generated, 16 planted faults and 8 that only cost time. Rows in
// `target/verify/markdown.json`.
//
// @mara verifies ADR-PORT-SPANS
// @mara verifies ADR-PORT-PARITY

import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { Worker } from "node:worker_threads";
import { Copy, run, verify } from "./blood-copy.mjs";
import {
  committed,
  endings,
  examples,
  HANDMADE,
  hostile,
  references,
  released,
  tables,
} from "./markdown/corpora.mjs";
import { generated } from "./markdown/generate.mjs";
import { checkout } from "./support.mjs";

const TARGET = path.join(checkout, "target/verify");
const SOURCES = path.join(checkout, "reference/markdown");
const PROBES = ["docprobe", "docprobe_host", "docprobe_web"];
const NATIVE = ["build", "docprobe_host.main", "--release", "-o", "../docprobe"];
const WEB =
  `build docprobe_web --release --target wasm32-unknown-unknown --emit cdylib -o ../docprobe.wasm`.split(
    " ",
  );
/** How many processes and threads work at once, the most that this check may take of a machine. */
const AT_ONCE = 8;
/** Of the generated documents, how many one process answers, and how many each planted fault gets. */
const PART = 20_000;
const FAULT_COUNT = 40_000;
const USAGE = "usage: dev verify markdown [SEED [COUNT]], numbers of at most nine digits";

/** Each must show in the generated documents: a name, a file, its text and what replaces it. */
const FAULTS = [
  [
    "tabs reach every fourth column",
    "cmark/scan",
    "let width = 4 - (l.ix - l.tab) % 4",
    "let width: u64 = 4",
  ],
  [
    "a list with a blank line is loose",
    "cmark/block",
    "{ p.tree.nodes[up].x = false; p.last_blank = false }",
    "{ p.last_blank = false }",
  ],
  [
    "emphasis obeys the rule of three",
    "cmark/inline",
    "(n + r.whole) % 3 != 0 || n % 3 == 0",
    "(n + r.whole) % 3 != 0",
  ],
  [
    "an item interrupts a lazy line",
    "cmark/scan",
    "if !current || in_table(t) { return true }",
    "if in_table(t) { return true }",
  ],
  [
    "an escaped backtick shortens its run",
    "cmark/inline",
    "p.tree.nodes[at].n - 1 } else",
    "p.tree.nodes[at].n } else",
  ],
  ["strikethrough needs runs of one length", "cmark/inline", " || (c == '~' && n != r.whole)", ""],
  [
    "CDATA ends at two brackets",
    "cmark/scan",
    "run_of(b, i, ']')\n        i += n\n        if n > 0",
    "run_of(b, i, ']')\n        i += n\n        if n > 1",
  ],
  [
    "a pipe in the code of a cell is escaped",
    "cmark/inline",
    "} else if table && b[i] == '\\\\' && is_at(b, i + 1, '|') {",
    "} else if false {",
  ],
  [
    "the first definition of a label counts",
    "cmark/block",
    "if !p.defs.contains(key) { ",
    "if true { ",
  ],
  [
    "a footnote label folds",
    "cmark/block",
    "p.notes.insert(textnorm.label_key(label))",
    "p.notes.insert(textnorm.lower(label))",
  ],
  [
    "a setext line ends a definition",
    "cmark/block",
    "(interrupts(t, b, line.ix, current) || setext(b, line.ix).1 > 0)",
    "interrupts(t, b, line.ix, current)",
  ],
  [
    "a CRLF ends one line",
    "engine/document/lines",
    "(byte == '\\r' && !text.matches_at(i + 1, \"\\n\"))",
    "byte == '\\r'",
  ],
  [
    "a word after an escape keeps its offset",
    "engine/document/prose",
    "run = Run { from: i, to: i, start: at,",
    "run = Run { from: i, to: i, start: at - 1,",
  ],
  ["a code span of spaces keeps them", "cmark/inline", "if !spaces && text[0]", "if text[0]"],
  [
    "the later definitions of a note count",
    "engine/document/document",
    ".matches += 1",
    ".matches += 0",
  ],
  [
    "the range of a collapsed reference is whole",
    "engine/document/document",
    "{ event.at.end += 2 }",
    "{ event.at.end += 0 }",
  ],
];

/** What keeps the work linear. Without it, the growth test of that name must fail. */
const SLOW_FAULTS = [
  [
    "empty lines pass open lists at once",
    "engine.document.document_parse_deep_lines",
    "cmark/tree",
    "if line.spaces == 0 && at_eol(b, line) {\n            let next",
    "if false {\n            let next",
  ],
  [
    "a failed search for an opener counts",
    "engine.document.document_parse_emphasis",
    "cmark/inline",
    "raise_floor(mut i, c, n, both)\n    .None",
    ".None",
  ],
  [
    "empty lines after another pass open lists at once",
    "engine.document.document_parse_deep_lines",
    "cmark/tree",
    "if eol && t.nodes[at].y && line.spaces == 0 { return count }",
    "",
  ],
  [
    "a comment without an end is looked for once",
    "engine.document.document_parse_code_and_html",
    "cmark/scan",
    "g.comment = i\n",
    "",
  ],
  [
    "notes that nest pass the white space after them once",
    "engine.document.document_parse_nested_notes",
    "engine/document/document",
    "if at.end() < r.blank.start() || at.end() > r.blank.end() {",
    "if true {",
  ],
  [
    "a backtick ends the search for one after a fence",
    "cmark.cmark_each_lone_cr_fences",
    "cmark/scan",
    "if b[i] == '`' { return 0 }\n            i += 1\n        }",
    "i += 1\n        }\n        for j in at + n..i { if b[j] == '`' { return 0 } }",
  ],
  // Copies, each of which is a single step.
  [
    "a fence copies no text",
    "cmark.cmark_each_lone_cr_fences_bytes",
    "cmark/scan",
    "    if b[at] == '`' {\n        let i = at + n\n",
    "    if b[at] == '`' {\n        let copy = b.to_vec()\n        let i = std.num.min(at + n, copy.len())\n",
  ],
  [
    "a note copies no text",
    "engine.document.document_parse_nested_notes_bytes",
    "engine/document/document",
    "    r.blank.start()\n}",
    "    let copy = text.clone()\n    std.num.min(r.blank.start(), copy.len())\n}",
  ],
];

let working = 0;
const waiting = [];
/** Runs `work` once fewer than `AT_ONCE` others do. */
async function limited(work) {
  if (working >= AT_ONCE) await new Promise((resolve) => waiting.push(resolve));
  else working += 1;
  try {
    return await work();
  } finally {
    const next = waiting.shift();
    if (next) next();
    else working -= 1;
  }
}

/** Waits for all of `work`, also when some of it fails, because the copies go once a group ends. */
async function all(work) {
  const ended = await Promise.allSettled(work);
  const broken = ended.find(({ status }) => status === "rejected");
  if (broken) throw broken.reason;
  return ended.map(({ value }) => value);
}

/** Where Cargo keeps the source of the locked pulldown-cmark. */
function parserSource() {
  const args = ["metadata", "--format-version", "1", "--locked", "--offline"];
  const text = execFileSync("cargo", args, { cwd: checkout, maxBuffer: 2 ** 28 });
  const found = JSON.parse(text).packages.filter(({ name }) => name === "pulldown-cmark");
  if (found.length !== 1) throw new Error(`Cargo.lock holds ${found.length} of pulldown-cmark`);
  return path.dirname(found[0].manifest_path);
}

/** Builds oracle.rs beside copies of document.rs and its modules, with the crates of the lock file. */
async function buildOracle() {
  const lock = fs.readFileSync(path.join(checkout, "Cargo.lock"), "utf8");
  const locked = (name) => {
    const versions = [...lock.matchAll(new RegExp(`name = "${name}"\\nversion = "(.+)"`, "g"))];
    if (versions.length !== 1) throw new Error(`Cargo.lock holds ${versions.length} of ${name}`);
    return versions[0][1];
  };
  // Always in the same place, so that a second run compiles nothing.
  const root = path.join(TARGET, "markdown-oracle");
  const engine = path.join(checkout, "crates/mara-engine");
  const files = {
    "Cargo.toml": `[package]
name = "docprobe-oracle"
edition = "2024"

[dependencies]
mara-engine = { path = ${JSON.stringify(engine)} }
pulldown-cmark = { version = "=${locked("pulldown-cmark")}", default-features = false }
unicase = "=${locked("unicase")}"

[workspace]
`,
    "Cargo.lock": lock,
    "src/main.rs": fs.readFileSync(path.join(SOURCES, "oracle.rs"), "utf8"),
  };
  for (const name of ["document.rs", "document/html.rs", "document/region.rs"])
    files[`src/${name}`] = fs.readFileSync(path.join(engine, "src", name), "utf8");
  for (const [name, text] of Object.entries(files)) {
    const file = path.join(root, name);
    fs.mkdirSync(path.dirname(file), { recursive: true });
    // Cargo removes from the copied lock what this program does not need.
    if (name === "Cargo.lock" || !fs.existsSync(file) || fs.readFileSync(file, "utf8") !== text)
      fs.writeFileSync(file, text);
  }
  const target = path.join(TARGET, "markdown-target");
  const env = { ...process.env, CARGO_TARGET_DIR: target };
  const args = ["build", "--release", "--quiet", "--jobs", String(AT_ONCE)];
  const { status, stderr } = await limited(() => run("cargo", args, { cwd: root, env }));
  if (status !== 0) throw new Error(`cargo build: ${stderr}`);
  return path.join(target, "release/docprobe-oracle");
}

/** Builds the probes in `copy`: the native one, or both. */
async function buildProbes(copy, commands) {
  for (const name of PROBES)
    fs.cpSync(path.join(SOURCES, name), copy.file(`blood/${name}`), { recursive: true });
  const added = PROBES.map((name) => `"${name}", `).join("");
  copy.edit("blood/workspace.blood", "members: [", `members: [${added}`);
  const built = [];
  for (const command of commands) built.push(await limited(() => copy.build(command)));
  return built;
}

/** Documents as the probes read them: each after its length in four bytes. */
const packed = (documents) =>
  Buffer.concat(
    documents.flatMap((document) => {
      const bytes = Buffer.from(document);
      const size = Buffer.alloc(4);
      size.writeUInt32LE(bytes.length);
      return [size, bytes];
    }),
  );

/** Asks the program `file` about packed documents. */
const askProgram = (file) => (input, full) =>
  limited(async () => {
    const args = full ? ["full"] : [];
    const { status, stdout, stderr } = await run(file, args, { encoding: "buffer" }, input);
    if (status !== 0) throw new Error(`${file} ends with ${status}: ${stderr}`);
    return stdout;
  });

/** Asks the module, which gets no import. */
const askModule = (module) => (input, full, count) =>
  limited(
    () =>
      new Promise((resolve, reject) => {
        const size = full ? 64 << 20 : DIGEST * count;
        const worker = new Worker(path.join(SOURCES, "module.mjs"), {
          workerData: { module, input, full, size },
        });
        worker.on("message", (answer) => resolve(Buffer.from(answer)));
        worker.on("error", reject);
      }),
  );

/** The bytes of the digest of one document. */
const DIGEST = 8;

/**
 * The digests in the output of `program`, one for each of `count` documents. They have one length and no
 * end, so `answersOf` cannot read them. As there, an output that was cut or holds another number of digests
 * is an error and never a difference.
 */
function digestsOf(program, bytes, count) {
  if (bytes.length !== DIGEST * count)
    throw new Error(`${program} answers ${count} documents with ${bytes.length} bytes`);
  return Array.from({ length: count }, (_, at) => bytes.subarray(DIGEST * at, DIGEST * (at + 1)));
}

/** The places of the documents whose digests differ. */
function differing(wanted, program, bytes, count) {
  const given = digestsOf(program, bytes, count);
  return digestsOf("Rust", wanted, count).flatMap((digest, at) =>
    digest.equals(given[at]) ? [] : [at],
  );
}

/** What a port must give for `count` documents: as many replies as Rust, and equal ones. */
const same = (count) => ({ replies: count, different: 0 });

/** The control: a missing, cut, changed or extra reply is a mismatch, on both sides. */
function checkReplies(copy, whole, count) {
  const changed = Buffer.from(whole);
  changed[changed.length - 1] ^= 1;
  const answers = {
    whole,
    missing: whole.subarray(0, -DIGEST),
    cut: whole.subarray(0, -1),
    changed,
    longer: Buffer.concat([whole, whole.subarray(0, 1)]),
    extra: Buffer.concat([whole, whole.subarray(0, DIGEST)]),
  };
  const passes = (wanted, given) => {
    try {
      return differing(wanted, "the control", given, count).length === 0;
    } catch {
      return false;
    }
  };
  const names = Object.keys(answers);
  copy.row(
    "control/replies",
    { port: ["whole"], rust: ["whole"] },
    {
      port: names.filter((name) => passes(whole, answers[name])),
      rust: names.filter((name) => passes(answers[name], whole)),
    },
  );
}

/** Shows the first line on which two answers to `document` differ. */
async function explain(id, document, rust, port) {
  const [wanted, given] = (
    await Promise.all([rust, port].map((ask) => ask(packed([document]), true, 1)))
  ).map((answer) => answer.subarray(4).toString("utf8").split("\n"));
  const line = wanted.findIndex((each, index) => each !== given[index]);
  const source = JSON.stringify(Buffer.from(document).toString("utf8").slice(0, 2000));
  console.error(`${id}: ${source}\n  Rust:  ${wanted[line]}\n  Blood: ${given[line]}`);
}

/** Compares the answers to `documents`, and says how many each port gives and how many differ. */
async function compare(copy, id, documents, rust, ports) {
  const input = packed(documents);
  const count = documents.length;
  const asked = Object.entries(ports).map(async ([name, ask]) => [
    name,
    ask,
    await ask(input, false, count),
  ]);
  const wanted = rust(input, false, count);
  const counts = {};
  for (const [name, ask, given] of await all([...asked, wanted]).then((given) =>
    given.slice(0, -1),
  )) {
    const found = differing(await wanted, name, given, count);
    // The shortest one says most.
    const shortest = found.toSorted((a, b) => documents[a].length - documents[b].length)[0];
    if (found.length) await explain(`${id}-${name}`, documents[shortest], rust, ask);
    counts[name] = { replies: count, different: found.length };
  }
  return counts;
}

async function checkDocuments(copy, { oracle, parser, samples, seed, count }) {
  const [rust, [program, wasm]] = await all([oracle, buildProbes(copy, [NATIVE, WEB])]);
  const module = new WebAssembly.Module(fs.readFileSync(wasm));
  copy.row("wasm/imports", [], WebAssembly.Module.imports(module));
  const ports = { native: askProgram(program), wasm: askModule(module) };

  const { specification, own } = samples;
  copy.row("documents/commonmark-examples", 652, specification.length);
  const replies = await askProgram(rust)(packed(specification), false);
  checkReplies(copy, replies, specification.length);
  const every = tables(parser);
  copy.row("documents/character-references", 2125, every.names);
  const corpora = {
    commonmark: endings(specification.map((text) => Buffer.from(text))),
    "pulldown-cmark": endings(own.map((text) => Buffer.from(text))),
    committed: endings(committed()),
    released: endings(released()),
    references: endings(references()),
    handmade: endings(HANDMADE.map((text) => Buffer.from(text))),
    tables: every.documents,
    hostile: hostile(),
  };
  const checks = Object.entries(corpora).map(async ([name, documents]) => {
    if (!documents.length) throw new Error(`there is no document for ${name}`);
    const counts = await compare(copy, name, documents, askProgram(rust), ports);
    copy.row(
      `answers/${name}`,
      { native: same(documents.length), wasm: same(documents.length) },
      counts,
    );
  });
  // Only as many parts at once as there is work for, so that few documents are in memory.
  const total = { native: same(0), wasm: same(0) };
  let part = 0;
  const lane = async () => {
    while (part * PART < count) {
      const from = part;
      part += 1;
      const size = Math.min(PART, count - from * PART);
      const documents = generated(seed * 1000 + from, size, [...specification, ...own]);
      const counts = await compare(copy, "generated", documents, askProgram(rust), ports);
      for (const [name, sum] of Object.entries(total)) {
        sum.replies += counts[name].replies;
        sum.different += counts[name].different;
      }
    }
  };
  await all([...checks, lane(), lane(), lane()]);
  copy.row("answers/generated", { native: same(count), wasm: same(count) }, total);
}

/**
 * A copy with a cache of its own: builds at once that share one can fail, since one replaces an object that
 * another reads.
 */
const alone = (copy, name) => new Copy(path.join(copy.scratch, name), "first");

async function checkFaults(copy, { oracle, samples, seed }) {
  const documents = generated(seed * 1000, FAULT_COUNT, [...samples.specification, ...samples.own]);
  const input = packed(documents);
  const wanted = oracle.then((rust) => askProgram(rust)(input, false));
  await all(
    FAULTS.map(async ([name, file, from, to]) => {
      const damaged = alone(copy, name);
      damaged.edit(`blood/${file}.blood`, from, to);
      const [program] = await buildProbes(damaged, [NATIVE]);
      let found;
      try {
        const given = await askProgram(program)(input, false);
        found = differing(await wanted, program, given, documents.length).length;
        if (found) console.error(`${name}: ${found} documents differ`);
      } catch (error) {
        // A fault may also stop the reader. The reader without a fault answered the same documents.
        if (!error.message.includes("blood trap:")) throw error;
        found = 1;
        console.error(`${name}: ${error.message.split("\n")[0].split("/").at(-1)}`);
      }
      copy.row(`faults/${name}`, { found: true }, { found: found > 0 });
    }),
  );
}

/** Runs the growth tests as they are, then each against the fault that it must find. */
async function checkGrowth(copy) {
  const run = async (from, name) => {
    const test = `${name}_growth_per_doubling`;
    const { status, executed, failed, refused } = await limited(() => from.test([test]));
    return { status, executed, failed, refused };
  };
  const tests = [...new Set(SLOW_FAULTS.map(([, test]) => test))];
  const intact = async () => {
    const whole = { status: 0, executed: 1, failed: 0, refused: 0 };
    // One after the other, since they share a cache.
    for (const test of tests) copy.row(`growth/${test}`, whole, await run(copy, test));
  };
  await all([
    intact(),
    ...SLOW_FAULTS.map(async ([name, test, file, from, to]) => {
      const damaged = alone(copy, name);
      damaged.edit(`blood/${file}.blood`, from, to);
      const broken = { status: 1, executed: 1, failed: 1, refused: 0 };
      copy.row(`growth/${name}`, broken, await run(damaged, test));
    }),
  ]);
}

/** A malformed argument is an error of the caller, not a comparison with some other documents. */
async function checkArguments(copy) {
  for (const args of [
    ["x"],
    [""],
    ["-1"],
    ["1.5"],
    ["1234567890"],
    ["1", "x"],
    ["1", "0"],
    ["1", "2", "3"],
  ]) {
    const { status, stdout, stderr } = await run(
      process.execPath,
      [import.meta.filename, ...args],
      {},
    );
    copy.row(
      `arguments/refuses ${JSON.stringify(args)}`,
      { status: 2, stdout: "", says: true },
      { status, stdout, says: stderr.includes("usage:") },
    );
  }
}

async function main() {
  const [seed = "1", count = "200000", ...more] = process.argv.slice(2);
  if (
    more.length ||
    ![seed, count].every((given) => /^\d{1,9}$/.test(given)) ||
    Number(count) === 0
  )
    throw new Error(USAGE);
  const parser = parserSource();
  const oracle = buildOracle();
  const given = {
    oracle,
    parser,
    samples: examples(parser),
    seed: Number(seed),
    count: Number(count),
  };
  await verify("markdown", [
    function documents(copy) {
      return checkDocuments(copy, given);
    },
    function faults(copy) {
      return checkFaults(copy, given);
    },
    function growth(copy) {
      return checkGrowth(copy);
    },
    function args(copy) {
      return checkArguments(copy);
    },
  ]);
}

main().catch((error) => {
  console.error(`markdown: ${error.message}`);
  process.exitCode = 2;
});
