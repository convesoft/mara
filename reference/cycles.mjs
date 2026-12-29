// Compares the relation cycles and the recursive rules that Blood and Rust find (docs/distribution.mara.md,
// ADR-PORT-GRAPH), as a native program and as a WebAssembly module without imports.
//
//   dev verify cycles [SEED [COUNT]]
//
// Rust validates a project with each graph and admits a program with each set of rules. Blood must give the
// same findings with the same items, lines and messages in the same order, the same check steps and the same
// number of plan versions. Then the numbers of the nodes are reversed, which must change those of the
// components and no answer, and each planted fault must change an answer or fail a scaling test. SEED gives
// other random graphs and COUNT their number. It prints one JSON array with a row {id, expected, actual} for
// each check and exits as `dev verify cli` does.
//
// Needs Blood, Clang, `wasm-ld` and Cargo. Takes 30 s for 52 checks on 8,575 records, by default.
// Rows in `target/verify/cycles.json`.
//
// @mara verifies ADR-PORT-GRAPH
// @mara verifies ADR-PROGRAM-PROFILE
// @mara verifies REQ-VALIDITY-COVERS-WHOLE-PROJECT

import fs from "node:fs";
import path from "node:path";
import { Worker, isMainThread, parentPort, workerData } from "node:worker_threads";
import { Copy, run, verify } from "./blood-copy.mjs";
import { ORDERS, groups } from "./cycles/records.mjs";
import { checkout } from "./support.mjs";

const TARGET = path.join(checkout, "target/verify");
const USAGE = "usage: dev verify cycles [SEED [COUNT]]";
const COUNT = 2000;
const ENGINE = "blood/engine/cycles.blood";
/** The scaling tests, and how many they are. */
const GROWTH = "engine/cycles_growth_tests.blood";
const GROWTH_TESTS = 2;

/** Numbers the nodes from the other end, which must change no answer. */
const REVERSED = [
  [ENGINE, "(node(from), node(to))", "(node(count - 1 - from), node(count - 1 - to))"],
  [ENGINE, "part_of[member.index()]", "part_of[count - 1 - member.index()]"],
];
/** Gives the cycles in the order of the components' numbers. */
const BY_COMPONENT = [
  [
    ENGINE,
    "    cycles\n}",
    `    let ordered: Vec<Vec<CycleItem>> = []
    for place in places { if place is .Some(at) { ordered.push(cycles[at].clone()) } }
    ordered
}`,
  ],
];

/** Each must change an answer: a name and its edits, each a file, its text and what replaces it. */
const FAULTS = [
  ["cycles-by-component", BY_COMPONENT],
  ["cycles-by-reversed-component", [...REVERSED, ...BY_COMPONENT]],
  ["an-item-at-each-of-its-edges", [[ENGINE, "if reported[from] { continue }", ""]]],
  [
    "a-loop-is-no-cycle",
    [[ENGINE, "if part != part_of[to]", "if from == to || part != part_of[to]"]],
  ],
  ["an-edge-that-leaves", [[ENGINE, "if part != part_of[to] { continue }", ""]]],
  ["steps-without-edges", [[ENGINE, "count + edges.len()", "count"]]],
  ["steps-without-items", [[ENGINE, "count + edges.len()", "edges.len()"]]],
  [
    "the-last-edge-is-lost",
    [
      [
        ENGINE,
        "for (from, to) in ends {",
        "for (from, to) in ends[..std.num.max(ends.len(), 1) - 1] {",
      ],
    ],
  ],
  ["only-the-first-head-reads", [[ENGINE, "for head in heads {", "for head in heads[..1] {"]]],
  [
    "only-the-first-atom-is-read",
    [[ENGINE, "for read in reads {", "for read in reads[..std.num.min(reads.len(), 1)] {"]],
  ],
  ["atoms-of-one-relation-count-once", [[ENGINE, "versions += 1", "versions = 1"]]],
  ["eleven-names", [["blood/engine/names.blood", "NAMED: u64 = 10", "NAMED: u64 = 11"]]],
  [
    "a-label-without-its-capital",
    [["blood/engine/names.blood", "bytes[0] -= 32", "bytes[0] -= 0"]],
  ],
];

/** Each must fail the scaling test that it names. */
const SLOWER = [
  [
    "a-scan-for-each-item",
    "engine.cycles.relation_cycles_growth_per_doubling",
    [
      [
        ENGINE,
        "if nodes.lookup(item) is .Some(at) { return at }",
        "for key in nodes.keys_view() { if key == item { return nodes.lookup(item) ?? 0 } }",
      ],
    ],
  ],
  [
    "an-edge-for-each-head-and-atom",
    "engine.cycles.recursion_growth_per_doubling",
    [
      [
        ENGINE,
        "for head in heads { rules.ends.push((rules.relation(head), rule)) }",
        "for head in heads { for read in reads { rules.ends.push((rules.relation(head), rules.relation(read))) } }",
      ],
    ],
  ],
];

/** The answer to each of `count` records. None when an output is cut or has more or fewer. */
function answersOf(bytes, count) {
  const answers = bytes.toString("latin1").split("\n");
  return answers.pop() === "" && answers.length === count ? answers : [];
}

async function ask(program, input) {
  const { status, stdout, stderr } = await run(program, [], { encoding: "buffer" }, input);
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
  const length = Number(exports.cyclesprobe_run(from, input.length, to, size));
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

/** Builds oracle.rs with the engine of this checkout. */
async function buildOracle() {
  // Always in the same place, so that a second run compiles nothing.
  const root = path.join(TARGET, "cycles-oracle");
  const engine = path.join(checkout, "crates/mara-engine");
  const files = {
    "Cargo.toml": `[package]
name = "cyclesprobe-oracle"
edition = "2024"

[dependencies]
mara-engine = { path = ${JSON.stringify(engine)} }

[workspace]

[profile.dev]
opt-level = 1
`,
    "Cargo.lock": fs.readFileSync(path.join(checkout, "Cargo.lock"), "utf8"),
    "src/main.rs": fs.readFileSync(path.join(checkout, "reference/cycles/oracle.rs"), "utf8"),
  };
  fs.mkdirSync(path.join(root, "src"), { recursive: true });
  for (const [name, text] of Object.entries(files)) {
    const file = path.join(root, name);
    // Cargo removes from the copied lock what this program does not need.
    if (name === "Cargo.lock" || !fs.existsSync(file) || fs.readFileSync(file, "utf8") !== text)
      fs.writeFileSync(file, text);
  }
  const target = path.join(TARGET, "cycles-target");
  const env = { ...process.env, CARGO_TARGET_DIR: target };
  const { status, stderr } = await run("cargo", ["build", "--quiet", "--jobs", "3"], {
    cwd: root,
    env,
  });
  if (status !== 0) throw new Error(`cargo build: ${stderr}`);
  return path.join(target, "debug/cyclesprobe-oracle");
}

/** Puts the programs of reference/cycles/ into a copy of the workspace. */
function addProbes(copy) {
  const names = ["cyclesprobe", "cyclesprobe_host", "cyclesprobe_web"];
  for (const name of names)
    fs.cpSync(path.join(checkout, "reference/cycles", name), copy.file(`blood/${name}`), {
      recursive: true,
    });
  const added = names.map((name) => `"${name}", `).join("");
  copy.edit("blood/workspace.blood", "members: [", `members: [${added}`);
}

const buildNative = (copy) =>
  copy.build(["build", "cyclesprobe_host.main", "--release", "-o", "../cyclesprobe.native"]);

/** Makes `edits` in a copy for as long as `work` takes. */
async function edited(copy, edits, work) {
  const restore = edits.map((edit) => copy.edit(...edit));
  const result = await work();
  // Each puts back the file as it found it.
  for (const back of restore.toReversed()) back();
  return result;
}

const different = (mine, theirs) => theirs.filter((text, index) => text !== mine[index]).length;

/** A reply that is cut, lacks an answer or has one more must not count as one, whoever gives it. */
function checkFrames(copy, build, output, count) {
  const last = output.lastIndexOf("\n", output.length - 2) + 1;
  const damaged = {
    cut: output.subarray(0, -1),
    missing: output.subarray(0, last),
    extra: Buffer.concat([output, output.subarray(last)]),
  };
  for (const [name, bytes] of Object.entries(damaged))
    copy.row(`frames/${build}-${name}`, 0, answersOf(bytes, count).length);
}

/** Compares both builds with Rust on all records. */
function compare(copy, all, outputs) {
  const count = all.reduce((sum, { records }) => sum + records.length, 0);
  const answers = {};
  for (const [build, output] of Object.entries(outputs)) {
    answers[build] = answersOf(output, count);
    copy.row(`answers/number-${build}`, count, answers[build].length);
    checkFrames(copy, build, output, count);
  }
  let at = 0;
  for (const { name, records } of all) {
    const part = (build) => answers[build].slice(at, at + records.length);
    const theirs = part("rust");
    for (const build of ["native", "wasm"]) {
      const mine = part(build);
      const wrong = theirs.findIndex((text, index) => text !== mine[index]);
      if (wrong >= 0)
        console.error(
          `${name} ${records[wrong].slice(0, 300)}\n  Rust:  ${theirs[wrong].slice(0, 600)}\n  Blood: ${mine[wrong]?.slice(0, 600)}`,
        );
      copy.row(
        `answers/${name}-${build}`,
        { records: records.length, different: 0 },
        { records: mine.length, different: different(mine, theirs) },
      );
      if (name !== "random-programs") continue;
      // The same rules in another order, or under other names, have the same plans.
      const changed = mine.filter((text, index) => text !== mine[index - (index % ORDERS)]);
      copy.row(`orders/${build}`, 0, changed.length);
    }
    at += records.length;
  }
  checkReach(copy, answers.rust);
  return answers.rust;
}

/** The records must reach what they are for: more cycles at once, long ones, and every kind of plan. */
function checkReach(copy, answers) {
  const cycles = answers.map((text) => text.match(/;\d+ \d+ 1 /g)?.length ?? 0);
  const plans = new Set(answers.filter((text) => text[0] === "P"));
  const reach = {
    none: cycles.some((count, index) => count === 0 && answers[index][0] === "C"),
    several: cycles.some((count) => count > 2),
    long: answers.some((text) => /, and \d+ more form a cycle/.test(text)),
    refused: plans.has("P a plan is admitted only for a recursive rule"),
    versions: [1, 2, 3, 4].every((count) =>
      plans.has(`P this rule has plan versions 0 to ${count - 1}, each planned once`),
    ),
  };
  copy.row(
    "records/reach",
    { none: true, several: true, long: true, refused: true, versions: true },
    reach,
  );
}

/** Reverses the numbers of the nodes, and plants every fault, in turn in one of the `planters`. */
async function plant(planters, input, count) {
  const [copy] = planters;
  const build = async (planter) => answersOf(await ask(await buildNative(planter), input), count);
  const rest = [["reversed", REVERSED], ...FAULTS];
  const given = new Map();
  const unchanged = await Promise.all(
    planters.map(async (planter) => {
      // Without a fault the same copy, build and records show no difference.
      const answers = await build(planter);
      for (let next = rest.shift(); next; next = rest.shift())
        given.set(next[0], await edited(planter, next[1], () => build(planter)));
      return answers;
    }),
  );
  const [wanted] = unchanged;
  copy.row(
    "faults/none",
    planters.map(() => 0),
    unchanged.map((answers) => different(answers, wanted)),
  );
  copy.row("numbers/reversed", 0, different(given.get("reversed"), wanted));
  for (const [name] of FAULTS) {
    const answers = given.get(name);
    const changed = different(answers, wanted);
    console.error(`${name}: ${changed} of ${count} answers change`);
    copy.row(
      `faults/${name}`,
      { answers: count, found: true },
      { answers: answers.length, found: changed > 0 },
    );
  }
  // Without this, the reversed numbers could change nothing because no component got another one.
  const renumbered = different(
    given.get("cycles-by-reversed-component"),
    given.get("cycles-by-component"),
  );
  copy.row("numbers/reversed-differ", true, renumbered > 0);
}

/** The scaling tests pass, and slower code fails the one it concerns. */
async function checkGrowth(copy) {
  const measure = async () => {
    const { status, choices } = await copy.test([GROWTH]);
    const failed = choices.filter(({ observation }) => observation?.stop === "Failed");
    return { status, ran: choices.length, failed: failed.map(({ name }) => name) };
  };
  copy.row("scaling/engine", { status: 0, ran: GROWTH_TESTS, failed: [] }, await measure());
  for (const [name, test, edits] of SLOWER)
    copy.row(
      `scaling/${name}`,
      { status: 1, ran: GROWTH_TESTS, failed: [test] },
      await edited(copy, edits, measure),
    );
}

/** A malformed argument is an error of the caller, not a comparison of some other records. */
async function checkArguments(copy) {
  await Promise.all(
    [["x"], [""], ["-1"], ["1.5"], ["1", "0"], ["1", "x"], ["1", "2", "3"]].map(async (args) => {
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
  async function cycles(copy) {
    const all = groups(seed, count);
    const input = Buffer.from(`${all.flatMap(({ records }) => records).join("\n")}\n`);
    await checkArguments(copy);
    // Each with a cache of its own: builds at once that share one can fail, since one replaces an object
    // that another reads.
    const [grower, ...planters] = ["grower", "planter-0", "planter-1"].map(
      (name) => new Copy(path.join(copy.scratch, name), "first"),
    );
    for (const each of [copy, ...planters]) addProbes(each);
    const web = ["build", "cyclesprobe_web", "--release", "--target", "wasm32-unknown-unknown"];
    const rust = buildOracle().then((oracle) => ask(oracle, input));
    const planted = plant(planters, input, input.toString("latin1").split("\n").length - 1);
    const compared = (async () => {
      const native = await ask(await buildNative(copy), input);
      const wasm = await copy.build([...web, "--emit", "cdylib", "-o", "../cyclesprobe.wasm"]);
      const module = new WebAssembly.Module(fs.readFileSync(wasm));
      copy.row("wasm/imports", [], WebAssembly.Module.imports(module));
      // Room for an answer of another length, which must be seen as one.
      const answer = await askInThread(module, input, 2 * native.length + 1024);
      compare(copy, all, { rust: await rust, native, wasm: answer });
    })();
    // All of them end before the copies go.
    const ended = await Promise.allSettled([rust, compared, planted, checkGrowth(grower)]);
    const broken = ended.find(({ status }) => status === "rejected");
    if (broken) throw broken.reason;
    copy.rows.push(...planters[0].rows, ...grower.rows);
    copy.rows.sort((a, b) => (a.id < b.id ? -1 : 1));
  };

if (isMainThread) {
  const [seed = "1", count = String(COUNT), ...more] = process.argv.slice(2);
  if (more.length || !/^\d{1,9}$/.test(seed) || !/^[1-9]\d{0,5}$/.test(count)) {
    console.error(USAGE);
    process.exitCode = 2;
  } else await verify("cycles", [checkAll(Number(seed), Number(count))]);
} else parentPort.postMessage(askModule(workerData));
