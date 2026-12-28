// Compares blood/textnorm/ with Mara's Rust code and with the files of Unicode (docs/distribution.mara.md,
// ADR-PORT-TEXT), as a native program and as a WebAssembly module without imports.
//
//   dev verify unicode [SEED]
//
// The tests in blood/textnorm/ prove single cases. This asks both builds and Rust about every scalar
// value in several contexts, the records of Unicode, Mara's own documents and random texts, and
// checks that the generated tables are those of the pinned data. Each planted fault must fail those
// tests. SEED, a number, gives other random texts. It prints one JSON array with a row
// {id, expected, actual} for each check and exits as `dev verify cli` does. It needs Blood, Clang,
// `wasm-ld` and Cargo. The first run downloads the files of Unicode.
//
// @mara verifies ADR-PORT-TEXT

import { spawn } from "node:child_process";
import { once } from "node:events";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { generate, readDatabase, rowsOf, sequence } from "../scripts/unicode-tables.mjs";
import { copyWorkspace } from "./blood-workspace.mjs";
import { checkout, git } from "./support.mjs";

const DEADLINE = 300_000;
const TARGET = path.join(checkout, "target/verify");
const ROWS = path.join(TARGET, "unicode.json");
const PROBES = ["textprobe", "textprobe_host", "textprobe_web"];
const WORK_TEST = "textnorm.the work grows in step with the text";

/** Each must fail the tests of `textnorm`: a name, a file, its text and what replaces it. */
const FAULTS = [
  ["sigma-ignores-what-follows", "textnorm", "after_cased && !cased_from(s, i)", "after_cased"],
  [
    "ignorable-scalars-end-a-word",
    "textnorm",
    "if !within(CASE_IGNORABLE, d.c) { after_cased",
    "if d.c != 0 { after_cased",
  ],
  ["composes-past-a-blocking-mark", "textnorm", "from == to || last < class", "from <= to"],
  ["marks-stay-unordered", "textnorm", "{ unordered = true }", "{ unordered = false }"],
  ["facts-are-not-composed", "textnorm", "{ nfc(lower(s)) }", "{ lower(s) }"],
  [
    "words-have-simple-lowercase",
    "words",
    "lower(s[word.start..word.end])",
    "s[word.start..word.end].lower()",
  ],
];

const rows = [];
/** Records a check and explains a mismatch. */
function row(id, expected, actual) {
  rows.push({ id, expected, actual });
  if (JSON.stringify(expected) !== JSON.stringify(actual))
    console.error(
      `${id}\n  expected: ${JSON.stringify(expected)}\n  actual:   ${JSON.stringify(actual)}`,
    );
}

/** Runs `file` to its end with the file `input` as stdin, and returns its status and output. */
async function run(file, args, { input = "/dev/null", ...options } = {}) {
  const stdin = fs.openSync(input);
  const child = spawn(file, args, {
    timeout: DEADLINE,
    stdio: [stdin, "pipe", "pipe"],
    ...options,
  });
  fs.closeSync(stdin);
  const [out, err] = [[], []];
  child.stdout.on("data", (chunk) => out.push(chunk));
  child.stderr.on("data", (chunk) => err.push(chunk));
  const [status] = await once(child, "close");
  return { status, stdout: Buffer.concat(out), stderr: Buffer.concat(err).toString() };
}

async function succeed(...command) {
  const { status, stdout, stderr } = await run(...command);
  if (status !== 0) throw new Error(`${command[0]} ${command[1].join(" ")}: ${stderr || stdout}`);
  return stdout;
}

/** A copy of the Blood workspace with a store of its own. */
class Copy {
  constructor(scratch, name) {
    this.root = path.join(scratch, name);
    copyWorkspace(checkout, this.root);
    const cache = process.env.XDG_CACHE_HOME || path.join(os.homedir(), ".cache");
    this.env = { ...process.env, XDG_CACHE_HOME: path.join(scratch, `${name}-cache`) };
    this.env.BLOOD_PKG_CACHE ??= path.join(cache, "blood/v1/pkgs");
  }

  file(name) {
    return path.join(this.root, name);
  }

  /** Replaces the only occurrence of `from`. */
  edit(name, from, to) {
    const before = fs.readFileSync(this.file(name), "utf8");
    if (before.split(from).length !== 2)
      throw new Error(`${name} does not hold ${JSON.stringify(from)} once`);
    fs.writeFileSync(
      this.file(name),
      before.replace(from, () => to),
    );
  }

  build(args) {
    return succeed(this.file("scripts/blood"), ["build", ...args], { env: this.env });
  }

  /** What the tests of `textnorm` say: the exit status, how many ran, and those that failed. */
  async test() {
    const args = ["--json", "test", "textnorm"];
    const { status, stdout, stderr } = await run(this.file("scripts/blood"), args, {
      env: this.env,
    });
    let report;
    try {
      report = JSON.parse(stdout);
    } catch {
      throw new Error(`scripts/blood --json test printed no JSON: ${stdout}${stderr}`);
    }
    const failed = report.choices.filter(({ observation }) => observation?.stop !== "Complete");
    return { status, refused: report.refused, failed: failed.map(({ name }) => name) };
  }
}

/** Builds the Rust program with the engine of this checkout and the crates of its lock file. */
async function buildOracle() {
  const lock = fs.readFileSync(path.join(checkout, "Cargo.lock"), "utf8");
  const locked = (name) => {
    const versions = [...lock.matchAll(new RegExp(`name = "${name}"\\nversion = "(.+)"`, "g"))];
    if (versions.length !== 1) throw new Error(`Cargo.lock holds ${versions.length} of ${name}`);
    return `${name} = "=${versions[0][1]}"`;
  };
  // Always in the same place, so that a second run compiles nothing.
  const root = path.join(TARGET, "unicode-oracle");
  fs.mkdirSync(path.join(root, "src"), { recursive: true });
  const engine = JSON.stringify(path.join(checkout, "crates/mara-engine"));
  const manifest = `[package]
name = "textprobe-oracle"
edition = "2024"

[dependencies]
mara-engine = { path = ${engine} }
${locked("unicase")}
${locked("unicode-normalization")}

[workspace]
`;
  const files = { "Cargo.toml": manifest, "Cargo.lock": lock };
  files["src/main.rs"] = fs.readFileSync(path.join(checkout, "reference/unicode/oracle.rs"));
  for (const [name, text] of Object.entries(files)) {
    const file = path.join(root, name);
    // Cargo removes from the copied lock what this program does not need.
    if (
      name === "Cargo.lock" ||
      !fs.existsSync(file) ||
      !fs.readFileSync(file).equals(Buffer.from(text))
    )
      fs.writeFileSync(file, text);
  }
  const target = path.join(TARGET, "unicode-target");
  await succeed("cargo", ["build", "--quiet"], {
    cwd: root,
    env: { ...process.env, CARGO_TARGET_DIR: target },
  });
  return path.join(target, "debug/textprobe-oracle");
}

/** Texts that exercise one rule each, beside those of the tests in blood/textnorm/. */
const EXAMPLES = [
  ["", "Hello, WORLD-wide 42x ÄBC _x_ façade", "E\u0301COLE", "École", " die\t STRASSE ", "ΐ", "ΐ"],
  ["straße", "STRASSE", "ẞ", "ﬃ", "ǰ", "ŉ", "ᾳ", "ᾼ", "ῼ", "İstanbul", "ıI", "\u{1df95}", "ς", "Σ"],
  ["ΌΣΟΣ ΣΑΣ Σ ΣΣ ΣΣΣ", "ΟΔΥΣΣΕΎΣ.", "ΑΣ'", "ΑΣ'Α", "ΑΣ.Β", "ΑΣ-Β", "Α\u0301Σ\u0301", "Σ\u0345"],
  ["Α\u00adΣ\u00ad", "Α\u200dΣ\u200dΑ", "'Σ", "1Σ", "ʰΣ", "ⅠΣ", "ⓐΣ", "中Σ", "x²₃½ⅷ٣", "a\0B"],
  ["\u00a0x\u00a0", "\u3000x\u2003", "\vx\v", "\x1cx\x1c", "\x85x\x85", "\u200bx\u200b", "\ufeffx"],
  ["\u2028x\u2029", " \u00a0 ", "\uac00\u11a8", "\uac00\u11a7", "\uac01\u11a8", "\u1113\u1161"],
  ["\u1100\u1176", "\uac00\u11c3", "\u1100\u0300\u1161", "\u0344", "\u0b47\u0300\u0b3e", "\u2adc"],
  ["01MAVE7890ZSQFAGAFHH5EFQDG", "81MAVE7890ZSQFAGAFHH5EFQDG", "01mave7890zsqfagafhh5efqdg"],
  ["01MAVE7890ZSQFAGAFHH5EFQDI", "01MAVE7890ZSQFAGAFHH5EFQé", "Derives from", "DERIVED FROM İ"],
].flat();

const text = (field) => String.fromCodePoint(...sequence(field));

/** Every canonical pair of Unicode, also with marks that block it, reorder or compose further. */
function pairs({ texts }) {
  return rowsOf(texts["UnicodeData.txt"])
    .filter((fields) => fields[5] && !fields[5].startsWith("<"))
    .flatMap((fields) => {
      const [first, ...rest] = text(fields[5]);
      const [pair, second] = [text(fields[5]), rest.join("")];
      const between = ["\u0334", "\u0301", "\u0345"].map((mark) => first + mark + second);
      return [pair, `${pair}\u0301`, ...between, pair + pair, `x${pair}y`, pair.toUpperCase()];
    });
}

/** The lines of Mara's documents, and also decomposed and in capitals where they are not ASCII. */
function documents() {
  const files = git("ls-files", "-z", "docs", "README.md").toString().split("\0").filter(Boolean);
  return files
    .flatMap((file) => fs.readFileSync(path.join(checkout, file), "utf8").split(/(?<=\n)/))
    .flatMap((line) =>
      /[^\0-\x7f]/.test(line) ? [line, line.normalize("NFD"), line.toUpperCase()] : [line],
    );
}

/** Texts of a few scalars from a few pools, always the same for one seed. */
function random({ texts }, seed, count) {
  let state = seed;
  // Mulberry32.
  const below = (limit) => {
    state = (state + 0x6d2b79f5) | 0;
    let mixed = Math.imul(state ^ (state >>> 15), 1 | state);
    mixed = (mixed + Math.imul(mixed ^ (mixed >>> 7), 61 | mixed)) ^ mixed;
    return ((mixed ^ (mixed >>> 14)) >>> 0) % limit;
  };
  const range = (first, last) => Array.from({ length: last - first + 1 }, (_, i) => first + i);
  const scalars = (characters) => Array.from(characters, (character) => character.codePointAt(0));
  const data = rowsOf(texts["UnicodeData.txt"]).filter((fields) => fields[2] !== "Cs");
  const having = (test) => data.filter(test).map(([scalar]) => Number.parseInt(scalar, 16));
  const pools = [
    [...range(97, 122), ...range(65, 90)],
    range(0xc0, 0x24f),
    [...Array(12).fill(0x3a3), ...range(0x391, 0x3a1), ...range(0x3b1, 0x3c9)],
    range(0x400, 0x45f),
    scalars("\u0300\u0301\u0308\u0327\u0323\u0345\u030a\u0334\u0315"),
    scalars("'.:·’\u00ad\u200d\u0345^`¨ʰ"),
    [...range(0x1100, 0x1112), ...range(0x1161, 0x1175), ...range(0x11a7, 0x11c2)],
    range(0xac00, 0xd7a3),
    [...range(48, 57), ...range(0x660, 0x669), ...range(0x2160, 0x2188)],
    [32, 9, 10, 11, 12, 13, 0x85, 0xa0, 0x2003, 0x3000, 0x200b],
    scalars(" -_/,.()|`*#"),
    having((fields) => fields[3] !== "0"),
    having((fields) => fields[12] || fields[13] || fields[14]),
    having((fields) => fields[5] && !fields[5].startsWith("<")),
    having(() => true),
  ];
  return Array.from({ length: count }, () => {
    const mix = Array.from({ length: 1 + below(4) }, () => pools[below(pools.length)]);
    const length = 1 + below([4, 12, 40][below(3)]);
    const chosen = Array.from({ length }, () => {
      const pool = mix[below(mix.length)];
      return pool[below(pool.length)];
    });
    return String.fromCodePoint(...chosen);
  });
}

/** The answer of the WebAssembly module, which gets no import. */
function askModule(module, input, scalars) {
  const { exports } = new WebAssembly.Instance(module, {});
  exports.__wasm_call_ctors?.();
  const size = 160 << 20;
  const from = exports.blood_alloc(input.length + 1, 16) >>> 0;
  const to = exports.blood_alloc(size, 16) >>> 0;
  if (!from || !to) throw new Error("the WebAssembly module has no memory");
  new Uint8Array(exports.memory.buffer).set(input, from);
  const length = Number(exports.textprobe_run(from, input.length, scalars ? 1 : 0, to, size));
  if (length > size) throw new Error(`the WebAssembly module answers with ${length} bytes`);
  return Buffer.from(exports.memory.buffer, to, length);
}

const recordsOf = (answer) => answer.toString("latin1").split("\xff").slice(0, -1);
const decoded = (field) => Buffer.from(field, "latin1").toString("utf8");

/** How many records of an answer differ from those of Rust. Explains the first. */
function difference(id, expected, answer) {
  const [wanted, given] = [recordsOf(expected), recordsOf(answer)];
  const differing = wanted.flatMap((record, index) => (record === given[index] ? [] : [index]));
  if (differing.length) {
    const [index] = differing;
    const show = (record = "") => JSON.stringify(decoded(record).split("\ufffd"));
    console.error(`${id}: record ${index}\n  ${show(wanted[index])}\n  ${show(given[index])}`);
  }
  return { records: given.length, different: differing.length };
}

/** Compares the port and Rust with the files of Unicode themselves. */
function checkUnicode({ texts }, native) {
  const nfcs = recordsOf(native.conformance).map((record) => {
    return decoded(
      record
        .split("\xfe")
        .find((field) => field.startsWith("nfc "))
        .slice(4),
    );
  });
  const wanted = rowsOf(texts["NormalizationTest.txt"]).flatMap(([, nfc, , nfkc]) => {
    return [nfc, nfc, nfc, nfkc, nfkc].map(text);
  });
  row(
    "unicode/normalization",
    { records: wanted.length, different: 0 },
    {
      records: nfcs.length,
      different: wanted.filter((want, index) => want !== nfcs[index]).length,
    },
  );
  const folds = new Map(
    rowsOf(texts["CaseFolding.txt"])
      .filter(([, status]) => status === "C" || status === "F")
      .map(([scalar, , to]) => [text(scalar), text(to)]),
  );
  const keys = recordsOf(native.scalars).flatMap((record) => {
    const [head, key] = record.split("\xfe");
    // The number ends where the letters or dashes of the classes begin. `key` is empty or `k...`.
    const scalar = String.fromCodePoint(Number.parseInt(head, 10));
    return key ? [[scalar, decoded(key.slice(1))]] : [];
  });
  row(
    "unicode/case-folding",
    { records: folds.size, different: 0 },
    {
      records: keys.length,
      different: keys.filter(([scalar, key]) => folds.get(scalar) !== key).length,
    },
  );
}

async function checkAnswers(scratch, database, seed) {
  const copy = new Copy(scratch, "probes");
  for (const name of PROBES)
    fs.cpSync(path.join(checkout, "reference/unicode", name), copy.file(`blood/${name}`), {
      recursive: true,
    });
  const added = PROBES.map((name) => `"${name}", `).join("");
  copy.edit("blood/workspace.blood", "members: [", `members: [${added}`);
  const [program, wasm] = [copy.file("textprobe"), copy.file("textprobe.wasm")];
  const native = ["textprobe_host.main", "--release", "-o", program];
  const wasmArgs = ["textprobe_web", "--release", "--target", "wasm32-unknown-unknown"];
  const [oracle] = await Promise.all([
    buildOracle(),
    copy.build(native).then(() => copy.build([...wasmArgs, "--emit", "cdylib", "-o", wasm])),
  ]);
  const module = new WebAssembly.Module(fs.readFileSync(wasm));
  row("wasm/imports", [], WebAssembly.Module.imports(module));

  const corpora = {
    scalars: null,
    examples: EXAMPLES,
    conformance: rowsOf(database.texts["NormalizationTest.txt"]).flatMap((fields) => {
      return fields.slice(0, 5).map(text);
    }),
    pairs: pairs(database),
    documents: documents(),
    random: random(database, seed, 60_000),
  };
  const answers = {};
  await Promise.all(
    Object.entries(corpora).map(async ([name, records]) => {
      const file = path.join(scratch, `${name}.in`);
      // A record ends with a byte that no UTF-8 text holds.
      const end = Buffer.of(0xff);
      const bytes = Buffer.concat((records ?? []).flatMap((each) => [Buffer.from(each), end]));
      fs.writeFileSync(file, bytes);
      const args = records ? [] : ["scalars"];
      const [rust, blood] = await Promise.all([
        succeed(oracle, args, { input: file }),
        succeed(program, args, { input: file }),
      ]);
      answers[name] = blood;
      const expected = { records: records?.length ?? 0x110000 - 0x800, different: 0 };
      const id = `answers/${name}`;
      row(`${id}-native`, expected, difference(`${id}-native`, rust, blood));
      const web = askModule(module, bytes, !records);
      row(`${id}-wasm`, expected, difference(`${id}-wasm`, rust, web));
    }),
  );
  checkUnicode(database, answers);
}

/** Checks the generated files, and that the tests notice changed data. */
async function checkTables(scratch, database) {
  const directory = path.join(checkout, "blood/textnorm");
  for (const [name, wanted] of Object.entries(generate(database)))
    row(`tables/${name}`, true, fs.readFileSync(path.join(directory, name), "utf8") === wanted);

  const [from, to] = ["1DF95; F; 0073 0073;", "1DF95; F; 0073 0074;"];
  const folding = database.texts["CaseFolding.txt"].replace(from, to);
  const texts = { ...database.texts, "CaseFolding.txt": folding };
  const copy = new Copy(scratch, "changed-data");
  const file = copy.file("blood/textnorm/tables.blood");
  const before = fs.readFileSync(file, "utf8");
  fs.writeFileSync(file, generate({ ...database, texts })["tables.blood"]);
  row(
    "tables/changed-data",
    {
      changed: true,
      status: 1,
      refused: 0,
      failed: ["textnorm.link and footnote labels match under full folding"],
    },
    { changed: fs.readFileSync(file, "utf8") !== before, ...(await copy.test()) },
  );
  // A changed download is refused before it can reach a table.
  const cache = path.join(scratch, "changed-cache");
  const changed = path.join(cache, "mara-build/ucd", database.version, "ucd/CaseFolding.txt");
  fs.mkdirSync(path.dirname(changed), { recursive: true });
  fs.writeFileSync(changed, folding);
  const script = path.join(checkout, "scripts/unicode-tables.mjs");
  const env = { ...process.env, XDG_CACHE_HOME: cache };
  const { status, stderr } = await run(process.execPath, [script, "--check"], { env });
  row(
    "tables/changed-download",
    { status: 2, says: true },
    { status, says: stderr.includes("has the checksum") },
  );
}

async function checkFaults(scratch) {
  const intact = new Copy(scratch, "intact").test();
  const planted = FAULTS.map(async ([name, file, from, to]) => {
    const copy = new Copy(scratch, name);
    copy.edit(`blood/textnorm/${file}.blood`, from, to);
    const { status, refused, failed } = await copy.test();
    return [name, { status, refused, found: failed.length > 0 }];
  });
  // One that changes no answer, so that only the counted work can show it.
  const slow = new Copy(scratch, "slow");
  const scan = "if d.c == 0x3a3 {";
  slow.edit("blood/textnorm/textnorm.blood", scan, `let _ = cased_from(s, i)\n        ${scan}`);
  const rescans = slow.test();
  row("faults/none", { status: 0, refused: 0, failed: [] }, await intact);
  for (const [name, actual] of await Promise.all(planted))
    row(`faults/${name}`, { status: 1, refused: 0, found: true }, actual);
  row("faults/rescans-a-run", { status: 1, refused: 0, failed: [WORK_TEST] }, await rescans);
}

/** A malformed seed is an error of the caller, not a comparison with some other seed. */
async function checkSeeds() {
  for (const args of [["x"], [""], ["-1"], ["1.5"], ["1234567890"], ["1", "2"]]) {
    const { status, stdout, stderr } = await run(process.execPath, [import.meta.filename, ...args]);
    row(
      `seed/refuses ${JSON.stringify(args)}`,
      { status: 2, stdout: "", says: true },
      { status, stdout: stdout.toString(), says: stderr.includes("usage:") },
    );
  }
}

async function main() {
  const [given = "1", ...more] = process.argv.slice(2);
  if (more.length || !/^\d{1,9}$/.test(given)) throw new Error("usage: dev verify unicode [SEED]");
  const temporary = process.env.TMPDIR || path.join(os.homedir(), ".tmp");
  fs.mkdirSync(temporary, { recursive: true, mode: 0o700 });
  const scratch = fs.realpathSync(fs.mkdtempSync(path.join(temporary, "mara-unicode-")));
  try {
    const database = await readDatabase();
    // Side by side, each on copies of its own. All of them end before the copies go.
    const finished = await Promise.allSettled([
      checkAnswers(scratch, database, Number(given)),
      checkTables(scratch, database),
      checkFaults(scratch),
      checkSeeds(),
    ]);
    const broken = finished.find(({ status }) => status === "rejected");
    if (broken) throw broken.reason;
  } finally {
    fs.rmSync(scratch, { recursive: true, force: true });
  }
  rows.sort((a, b) => (a.id < b.id ? -1 : 1));
  const report = `[\n${rows.map((entry) => JSON.stringify(entry)).join(",\n")}\n]`;
  fs.mkdirSync(path.dirname(ROWS), { recursive: true });
  fs.writeFileSync(ROWS, `${report}\n`);
  console.log(report);
  const failed = rows.filter(
    ({ expected, actual }) => JSON.stringify(expected) !== JSON.stringify(actual),
  ).length;
  console.error(`${rows.length - failed} of ${rows.length} checks pass; rows in ${ROWS}`);
  if (failed) process.exitCode = 1;
}

main().catch((error) => {
  console.error(`unicode: ${error.message}`);
  process.exitCode = 2;
});
