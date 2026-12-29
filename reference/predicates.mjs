// Compares blood/predicates/ with the pinned Rust crates (docs/distribution.mara.md,
// ADR-PORT-PREDICATES): Mara's `query` in crates/mara/src/grammar.rs over tree-sitter, and
// `regex::bytes::Regex` for the expressions of `#match?`.
//
//   dev verify predicates [SEED]
//
// The tests in blood/predicates/ prove single cases. This asks Blood and Rust about the queries of
// all shipped grammars on real sources, faulty queries, every Unicode property on every scalar
// value, expressions at the limits of the crate and random ones, equal parts under different flags
// and boundaries beside broken UTF-8, and checks that the generated table is that of the locked
// crate. Each planted fault must change an answer. SEED, a number, gives other random expressions.
// It prints one JSON array with a row {id, expected, actual} for each check and exits as
// `dev verify cli` does.
//
// Needs Blood, Clang and Cargo. Takes 140 s for 33 checks of about 41,000 answers, 21 of them with
// planted faults. Writes the rows to target/verify/predicates.json.
//
// @mara verifies ADR-PORT-PREDICATES

import { spawn } from "node:child_process";
import { once } from "node:events";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { generate, readCrate } from "../scripts/break-tables.mjs";
import { copyWorkspace } from "./blood-workspace.mjs";
import { boundaries, breaks, everyProperty, flags, limits, sizes } from "./predicates/inputs.mjs";
import { checkout } from "./support.mjs";

const DEADLINE = 600_000;
const INPUTS = path.join(checkout, "reference/predicates");
const TARGET = path.join(checkout, "target/verify");
const ROWS = path.join(TARGET, "predicates.json");
const PROBE = "predicateprobe";
/** How many programs run at once, and into how many parts the slow inputs are split. */
const PROGRAMS = 8;

/** Each must change an answer: a name, a file, its text and what replaces it. */
const FAULTS = [
  [
    "no-break-properties",
    "atoms",
    "break_ranges(property, value) is",
    'break_ranges("", value) is',
  ],
  ["category-of-isc", "atoms", 'if is && out == "c" {', "if false {"],
  ["unequal-sign", "atoms", 'sign == "!=")', "false)"],
  ["is-prefix", "atoms", "if is { 2u64 }", "if is { 0u64 }"],
  ["wrong-alias", "breaks_table", 'value: "ex extendnumlet"', 'value: "extendnumlet"'],
  ["nesting-249", "reader", "NEST_LIMIT: u64 = 250", "NEST_LIMIT: u64 = 249"],
  ["nesting-251", "reader", "NEST_LIMIT: u64 = 250", "NEST_LIMIT: u64 = 251"],
  ["larger-size", "size", "= 10 * 1024 * 1024", "= 10 * 1024 * 1024 + 131072"],
  [
    "same-name",
    "reader",
    "if !r.names.insert(move text) {",
    "if !r.names.insert(move text) && false {",
  ],
  ["one-byte-character", "matcher", "{ takes = len }", "{ takes = 1 }"],
  ["class-cache-without-x", "classes", "r.m.crlf, r.m.spaced]", "r.m.crlf]"],
  [
    "character-ends-at-boundary",
    "matcher",
    "    char_at(d[0..at], from)\n",
    "    let (c, n) = char_at(d, from)\n    if from + n == at { (c, n) } else { (0, 0) }\n",
  ],
  ["character-past-boundary", "matcher", "char_at(d[0..at], from)", "char_at(d, from)"],
  ["torn-boundary", "matcher", "if n == 0 && (kind == 1 || kind == 4) { return false }", ""],
  ["one-copy-less", "matcher", "for _ in 0..least {", "for _ in 1..std.num.max(least, 1) {"],
  ["impossible-part", "matcher", "REPEAT => n.min > 0 && out", "REPEAT => out"],
  ["literal-ends", "matcher", "next: if ends {", "next: if ends && first == m.ways.len() {"],
  ["any-form-needs-all", "query", "if same == c.positive && !c.all { return true }", ""],
  ["unpaired-nodes", "query", "!paired || (i == captures.len() && j == captures.len())", "true"],
  [
    "test-with-unknown-predicate",
    "grammar_query",
    "if !finds_tests(query, i) { continue }",
    "continue",
  ],
  ["column-after-crlf", "query", "start += end - at + 1", "start = next"],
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

let running = 0;
const waiting = [];
/** Runs `file` to its end, once fewer than PROGRAMS run, and returns its status and output. */
async function run(file, args, options = {}) {
  if (running === PROGRAMS) await new Promise((resolve) => waiting.push(resolve));
  else running += 1;
  try {
    const child = spawn(file, args, {
      timeout: DEADLINE,
      stdio: ["ignore", "pipe", "pipe"],
      ...options,
    });
    const [out, err] = [[], []];
    child.stdout.on("data", (chunk) => out.push(chunk));
    child.stderr.on("data", (chunk) => err.push(chunk));
    const [status, signal] = await once(child, "close");
    const [stdout, stderr] = [out, err].map((chunks) => Buffer.concat(chunks).toString());
    return { status: status ?? signal, stdout, stderr };
  } finally {
    // The next one takes the place of this one.
    const next = waiting.shift();
    if (next) next();
    else running -= 1;
  }
}

async function succeed(...command) {
  const { status, stdout, stderr } = await run(...command);
  if (status !== 0)
    throw new Error(`${command[0]} ${command[1].join(" ")}: ${status} ${stderr || stdout}`);
  return stdout;
}

/** A copy of the Blood workspace with the probe and a store of its own. */
class Copy {
  constructor(scratch, name) {
    this.root = path.join(scratch, name);
    copyWorkspace(checkout, this.root);
    fs.cpSync(path.join(INPUTS, PROBE), this.file(`blood/${PROBE}`), { recursive: true });
    this.edit("blood/workspace.blood", "members: [", `members: ["${PROBE}", `);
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

  /** Builds the probe and returns its path. */
  async build() {
    const program = this.file(PROBE);
    const args = ["build", `${PROBE}.main`, "--release", "-o", program];
    await succeed(this.file("scripts/blood"), args, { env: this.env });
    return program;
  }
}

/** Builds oracle.rs with `fn query` of this checkout and the crates of its lock file. */
async function buildOracle() {
  const lock = fs.readFileSync(path.join(checkout, "Cargo.lock"), "utf8");
  const locked = (name, features = "") => {
    const versions = [...lock.matchAll(new RegExp(`name = "${name}"\\nversion = "([^+"]+)`, "g"))];
    if (versions.length !== 1) throw new Error(`Cargo.lock holds ${versions.length} of ${name}`);
    return `${name} = { version = "=${versions[0][1]}"${features} }`;
  };
  // Always in the same place, so that a second run compiles nothing.
  const root = path.join(TARGET, "predicates-oracle");
  fs.mkdirSync(path.join(root, "src"), { recursive: true });
  const manifest = `[package]
name = "predicates-oracle"
edition = "2024"

[dependencies]
${locked("regex")}
${locked("regex-automata")}
${locked("toml")}
${locked("tree-sitter", ', features = ["wasm"]')}

[profile.dev]
opt-level = 2

[workspace]
`;
  const grammar = fs.readFileSync(path.join(checkout, "crates/mara/src/grammar.rs"), "utf8");
  const query = grammar.match(/^fn query\(\n.*?^\}\n/ms);
  if (!query) throw new Error("crates/mara/src/grammar.rs has no `fn query`");
  const oracle = fs.readFileSync(path.join(INPUTS, "oracle.rs"), "utf8");
  const files = {
    "Cargo.toml": manifest,
    "Cargo.lock": lock,
    "src/main.rs": `${oracle}\n${query[0]}`,
  };
  for (const [name, text] of Object.entries(files)) {
    const file = path.join(root, name);
    // Cargo removes from the copied lock what this program does not need.
    const same = fs.existsSync(file) && fs.readFileSync(file, "utf8") === text;
    if (name === "Cargo.lock" || !same) fs.writeFileSync(file, text);
  }
  const env = { ...process.env, CARGO_TARGET_DIR: path.join(TARGET, "predicates-target") };
  await succeed("cargo", ["build", "--quiet"], { cwd: root, env });
  const metadata = await succeed("cargo", ["metadata", "--format-version", "1"], {
    cwd: root,
    env,
  });
  const regex = JSON.parse(metadata).packages.find((each) => each.name === "regex");
  const suite = path.join(path.dirname(regex.manifest_path), "testdata");
  return { program: path.join(env.CARGO_TARGET_DIR, "debug/predicates-oracle"), suite };
}

/** A text or bytes as `word` of oracle.rs writes them. */
function word(content) {
  const escaped = (byte) => `%${byte.charCodeAt(0).toString(16).padStart(2, "0")}`;
  return `:${Buffer.from(content)
    .toString("latin1")
    .replace(/[^!-~]|%/g, escaped)}`;
}

/** The lines of a file of reference/predicates/, without comments. */
function linesOf(name) {
  const lines = fs.readFileSync(path.join(INPUTS, name), "utf8").split("\n");
  return lines.filter((line) => line && !line.startsWith("# "));
}

/** The bytes of a line with `\n`, `\t`, `\r`, `\\` and `\xHH`. */
function unescaped(line) {
  const named = { n: "\n", t: "\t", r: "\r" };
  const parts = line.match(/\\x[0-9a-f]{2}|\\.|[^\\]+/gu) ?? [];
  return Buffer.concat(
    parts.map((part) => {
      if (/^\\x./.test(part)) return Buffer.of(Number.parseInt(part.slice(2), 16));
      return Buffer.from(part.startsWith("\\") ? (named[part[1]] ?? part[1]) : part);
    }),
  );
}

/** Lines for `expressions`: every text, then every expression. */
const asked = (texts, expressions) => [
  ...texts.map((each) => `text ${word(each)}`),
  ...expressions.map((each) => `regex ${word(each)}`),
];

const answersOf = (file) => fs.readFileSync(file, "utf8").split("\n").slice(0, -1);

/** The cases of each kind with the answers of Rust, in files of `scratch`. */
async function collect(scratch, seed) {
  const crate = readCrate();
  const { program, suite } = await buildOracle();
  const file = (name) => path.join(scratch, name);
  const save = (name, lines) => fs.writeFileSync(file(name), `${lines.join("\n")}\n`);
  save("templates", linesOf("counts.txt"));
  await Promise.all([
    succeed(program, ["queries", checkout, INPUTS, scratch]),
    succeed(program, ["suite", suite, file("suite")]),
    succeed(program, ["edges", file("templates"), file("edges")]),
  ]);
  const ownTexts = fs.readFileSync(path.join(INPUTS, "texts.txt"), "utf8").split("\n").slice(0, -1);
  const found = answersOf(file("found.in"));
  const own = linesOf("regexes.txt").map((line) => {
    return line.startsWith("ESC ") ? unescaped(line.slice(4)) : line;
  });
  const suiteLines = [...new Set(answersOf(file("suite")))];
  const every = everyProperty(crate, seed + 3);
  const ofBreaks = breaks(crate, seed);
  const ofLimits = limits(seed + 2);
  const ofFlags = flags(seed + 4);
  const ofBoundaries = boundaries(seed + 5);
  const cases = [{ name: "queries", mode: "queries", input: file("queries.in") }];
  const add = (name, mode, lines, extra = []) => {
    // Each part of `expressions` needs all texts. A slow line is seldom beside another.
    const shared = lines.filter((line) => line.startsWith("text "));
    const rest = lines.filter((line) => !line.startsWith("text "));
    const parts = Math.min(mode === "sizes" ? 1 : PROGRAMS, Math.ceil(rest.length / 40));
    for (let part = 0; part < parts; part += 1) {
      const mine = rest.filter((_, index) => index % parts === part);
      const input = file(`${name}-${part}.in`);
      fs.writeFileSync(input, `${[...shared, ...mine].join("\n")}\n`);
      cases.push({ name, mode, input, extra });
    }
  };
  const texts = ["a", "A", "1", " ", "é", "\u03b1", "\n"].map((each) => Buffer.from(each));
  add("expressions", "expressions", [
    ...found.filter((line) => line.startsWith("text ")),
    ...asked(ownTexts.map(unescaped), own),
    ...found.filter((line) => line.startsWith("regex ")),
    ...suiteLines.map((line) => `regex ${line}`),
  ]);
  add("properties", "expressions", asked(texts, every.expressions));
  add("breaks", "expressions", asked(ofBreaks.texts, ofBreaks.expressions));
  add("limits", "expressions", asked(ofLimits.texts, ofLimits.expressions));
  add("flags", "expressions", asked(ofFlags.texts, ofFlags.expressions));
  add("boundaries", "expressions", asked(ofBoundaries.texts, ofBoundaries.expressions));
  add("scalars", "scalars", [...linesOf("scalars.txt"), ...every.scalars].map(word));
  const ordinary = [...own.map(word), ...suiteLines];
  // A size takes the crate many builds, so only some of these. Each form is among them.
  const flagged = ofFlags.expressions.filter((_, index) => index % 21 === 0);
  const sized = [...ordinary, ...answersOf(file("edges")), ...[...sizes(), ...flagged].map(word)];
  add("sizes", "sizes", [...new Set(sized)], [checkout]);
  await Promise.all(
    cases.map(async (each) => {
      each.want = each.input.replace(/in$/, "want");
      const args = [each.mode, each.input, each.want, ...(each.extra ?? [])];
      if (each.mode !== "queries") await succeed(program, args);
    }),
  );
  return cases;
}

const brief = (line = "nothing") => (line.length > 300 ? `${line.slice(0, 300)}...` : line);

async function checkAnswers(scratch, cases) {
  const program = await new Copy(scratch, "probe").build();
  const found = new Map();
  await Promise.all(
    cases.map(async ({ name, mode, input, want }) => {
      const got = input.replace(/in$/, "got");
      const { status, stderr } = await run(program, [mode, input, got]);
      const wanted = answersOf(want);
      const given = status === 0 ? answersOf(got) : [`stopped: ${status} ${stderr}`];
      const differing = wanted.flatMap((line, index) => (line === given[index] ? [] : [index]));
      if (differing.length)
        console.error(
          `${path.basename(input)}: line ${differing[0] + 1}\n` +
            `  Rust:  ${brief(wanted[differing[0]])}\n  Blood: ${brief(given[differing[0]])}`,
        );
      const sum = found.get(name) ?? { lines: 0, given: 0, refused: 0, different: 0 };
      sum.lines += wanted.length;
      sum.given += given.length;
      sum.refused += wanted.filter((line) => /^refused| (invalid|refused)$/.test(line)).length;
      sum.different += differing.length;
      found.set(name, sum);
    }),
  );
  for (const [name, { lines, given, refused, different }] of found) {
    // Rust must accept some cases and refuse others, or the comparison says little.
    const both = refused > 0 && refused < lines;
    row(`answers/${name}`, { lines, different: 0, both: true }, { lines: given, different, both });
  }
}

/** Checks the generated table, and that another range in the crate's data changes it. */
function checkTable() {
  const crate = readCrate();
  const table = fs.readFileSync(path.join(checkout, "blood/predicates/breaks_table.blood"), "utf8");
  row("table/generated", true, generate(crate) === table);
  const read = (file) => {
    const text = crate.read(file);
    if (file !== "word_break.rs") return text;
    const changed = text.replace("('🇦', '🇿')", "('🇦', '🇾')");
    if (changed === text) throw new Error("word_break.rs has no range of regional indicators");
    return changed;
  };
  row("table/changed-data", false, generate({ ...crate, read }) === table);
}

/** The cases for the planted faults: all but the slow ones. */
function quickCases(scratch, cases) {
  const quick = cases.filter(({ name }) =>
    ["queries", "expressions", "breaks", "properties", "flags", "boundaries"].includes(name),
  );
  const short = (name, limit, keep) => {
    const pairs = cases
      .filter((each) => each.name === name)
      .map(({ mode, input, want }) => {
        const lines = answersOf(input);
        const texts = lines.filter((line) => line.startsWith("text "));
        const rest = lines.filter((line) => !line.startsWith("text "));
        const wanted = answersOf(want);
        const kept = rest.flatMap((line, index) => {
          return line.length < limit && keep(line) ? [[line, wanted[index]]] : [];
        });
        return { mode, texts, kept };
      });
    const input = path.join(scratch, `quick-${name}.in`);
    const want = path.join(scratch, `quick-${name}.want`);
    const kept = pairs.flatMap((pair) => pair.kept);
    const texts = pairs[0].texts;
    fs.writeFileSync(input, `${[...texts, ...kept.map(([line]) => line)].join("\n")}\n`);
    fs.writeFileSync(want, `${kept.map(([, line]) => line).join("\n")}\n`);
    quick.push({ name, mode: pairs[0].mode, input, want });
  };
  short("limits", 2500, () => true);
  short("sizes", 2500, () => true);
  return quick;
}

async function checkFaults(scratch, cases) {
  const quick = quickCases(scratch, cases);
  /** The kinds of cases that show the fault. */
  const shown = async (name, edits) => {
    // Each with a cache of its own, since builds at once that share one can fail.
    const copy = new Copy(path.join(scratch, `fault-${name}`), "copy");
    for (const [file, from, to] of edits) copy.edit(`blood/predicates/${file}.blood`, from, to);
    const program = await copy.build();
    const found = await Promise.all(
      quick.map(async (each, index) => {
        const got = copy.file(`${index}.got`);
        const { status } = await run(program, [each.mode, each.input, got]);
        const same = status === 0 && fs.readFileSync(got).equals(fs.readFileSync(each.want));
        return same ? [] : [each.name];
      }),
    );
    return [...new Set(found.flat())];
  };
  // All of them end before the copies go.
  const tried = [["none"], ...FAULTS].map(([name, ...edit]) => {
    return shown(name, edit.length ? [edit] : []);
  });
  await Promise.allSettled(tried);
  const [none, ...planted] = await Promise.all(tried);
  row("faults/none", [], none);
  for (const [index, found] of planted.entries()) {
    const [name] = FAULTS[index];
    row(`faults/${name}`, { found: true }, { found: found.length > 0 });
  }
}

async function main() {
  const [given = "1", ...more] = process.argv.slice(2);
  if (more.length || !/^\d{1,9}$/.test(given))
    throw new Error("usage: dev verify predicates [SEED]");
  const temporary = process.env.TMPDIR || path.join(os.homedir(), ".tmp");
  fs.mkdirSync(temporary, { recursive: true, mode: 0o700 });
  const scratch = fs.realpathSync(fs.mkdtempSync(path.join(temporary, "mara-predicates-")));
  try {
    checkTable();
    const cases = await collect(scratch, Number(given));
    // Both end before the copies go.
    const finished = await Promise.allSettled([
      checkAnswers(scratch, cases),
      checkFaults(scratch, cases),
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
  console.error(`predicates: ${error.message}`);
  process.exitCode = 2;
});
