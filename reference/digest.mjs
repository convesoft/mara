// Compares the digests and keys of the Blood engine with those of Mara's Rust code (docs/distribution.mara.md,
// ADR-PORT-LIBRARIES), as a native program and as a WebAssembly module without imports.
//
//   dev verify digest [SEED]
//
// Both answer the same records of reference/digest/records.mjs: the official vectors of BLAKE3, the lengths
// around its blocks, chunks and batches, one-shot against streaming for every way of cutting the input, texts
// of digests, and the keys of parts that would collide without their lengths. Every real pin of this
// repository must take the contents it names and refuse others. Then each planted fault must change an answer.
// The keys of a snapshot, a code layer and an evaluation have no Blood code yet: the probe holds their rules,
// which the issues that own them record. SEED gives other random parts. It prints one JSON array with a row
// {id, expected, actual} for each check and exits as `dev verify cli` does. It needs Blood, Clang, `wasm-ld`,
// Git with the history of this repository, and Cargo.
//
// Needs Blood, Clang, `wasm-ld`, Git history and Cargo. Takes 30 s for 101 checks on about 20,000
// records. Rows in `target/verify/digest.json`.
//
// @mara verifies ADR-PORT-LIBRARIES
// @mara verifies REQ-SCAN-HASH

import fs from "node:fs";
import path from "node:path";
import { Worker, isMainThread, parentPort, workerData } from "node:worker_threads";
import { Copy, answersOf, checkFraming, run, verify } from "./blood-copy.mjs";
import { groups, record } from "./digest/records.mjs";
import { VECTORS } from "./digest/vectors.mjs";
import { checkout, git } from "./support.mjs";

const TARGET = path.join(checkout, "target/verify");
const USAGE = "usage: dev verify digest [SEED]";
/** How many random records each kind of key gets. */
const COUNT = 1500;
/** Copies of the workspace that take the planted faults, side by side. */
const PLANTERS = 2;
const CATALOG = "crates/mara/src/cli/code/catalog.toml";
/** The files whose pins are real. The others hold made-up ones for tests. */
const PINNED = [CATALOG, ".mara/config.toml", "reference/cases.mjs"];
const FIXTURES = path.join(checkout, "crates/mara/tests/fixtures/grammars");
/** Of the ways to cut, which hash much, the planted faults get one in so many. One of them cuts 3,072 bytes. */
const CUTS = 7;
/** The most bytes of a pin's record that they get, which leaves out the grammars. */
const SMALL = 100_000;

/** Each must change an answer: a name, a file below blood/, its text and what replaces it. */
const FAULTS = [
  [
    "only-the-first-chunk",
    "engine/digest",
    "std.hash.blake3(bytes)",
    "std.hash.blake3(bytes[..std.num.min(bytes.len(), 1024)])",
  ],
  ["a-part-without-its-length", "engine/digest", "key.little_endian(bytes.len(), 8)", ""],
  [
    "a-length-in-four-bytes",
    "engine/digest",
    "key.little_endian(bytes.len(), 8)",
    "key.little_endian(bytes.len(), 4)",
  ],
  ["the-highest-byte-first", "engine/digest", "(8 * i)", "(8 * (count - 1 - i))"],
  ["a-kind-without-its-version", "engine/digest", "key.u32(version)", ""],
  [
    "an-absent-digest-leaves-no-mark",
    "engine/digest",
    "key.little_endian(if digest is .Some(_) { 1 } else { 0 }, 1)",
    "",
  ],
  ["reads-do-not-count-their-parts", "engine/digest", "key.u64(parts.len())", ""],
  ["reads-forget-the-message", "engine/digest", "key.bytes(problem.message)", ""],
  ["validations-do-not-count-the-request", "engine/digest", "key.u32(request.len().to_u32())", ""],
  ["a-place-without-its-line", "engine/digest", "key.u64(problem.line)", ""],
  ["prefixes-are-not-counted", "engine/digest", "key.u32(language.prefixes.len().to_u32())", ""],
  ["another-scanner", "engine/digest", "SCANNER_VERSION: u32 = 4", "SCANNER_VERSION: u32 = 5"],
  ["scan-inputs-have-no-kind", "engine/digest", "key.bytes(input.kind.name())", ""],
  [
    "configuration-and-schema-swap",
    "engine/digest",
    "key.optional(configuration)\n    key.optional(schema)",
    "key.optional(schema)\n    key.optional(configuration)",
  ],
  [
    "the-tags-come-first",
    "engine/digest",
    "Digest.of_pair(Digest.of_bytes(wasm), Digest.of_bytes(tags))",
    "Digest.of_pair(Digest.of_bytes(tags), Digest.of_bytes(wasm))",
  ],
  ["a-longer-text-is-a-digest", "engine/digest", "text.len() != 64", "text.len() < 64"],
  [
    "capitals-are-digits",
    "engine/digest",
    "b - 'a' + 10 } else {",
    "b - 'a' + 10 } else if b >= 'A' && b <= 'F' { b - 'A' + 10 } else {",
  ],
  [
    "a-long-rest-is-cut",
    "digestprobe/digestprobe",
    "hasher.update(bytes[from..])",
    "hasher.update(bytes[from..std.num.min(bytes.len(), from + 1024)])",
  ],
  [
    "every-pin-passes",
    "engine/config",
    "if found != pinned",
    "if found != pinned && found == pinned",
  ],
];

/** The records as the programs read them: a kind, a length in four bytes, and the fields. */
function encoded(records) {
  return Buffer.concat(
    records.flatMap(({ kind, bytes }) => {
      const head = Buffer.alloc(5, kind);
      head.writeUInt32LE(bytes.length, 1);
      return [head, bytes];
    }),
  );
}

/** What ends each answer. */
const END = "\n";

async function ask(program, input) {
  const { status, stdout, stderr } = await run(program, [], { encoding: "buffer" }, input);
  if (status !== 0) throw new Error(`${program} exits with ${status}: ${stderr}`);
  return stdout;
}

/** The answer of the WebAssembly module, which gets no import, in this thread. */
function askModule({ module, input }) {
  const { exports } = new WebAssembly.Instance(module, {});
  exports.__wasm_call_ctors?.();
  const size = 4 << 20;
  const from = exports.blood_alloc(input.length + 1, 16) >>> 0;
  const to = exports.blood_alloc(size, 16) >>> 0;
  if (!from || !to) throw new Error("the WebAssembly module has no memory");
  new Uint8Array(exports.memory.buffer).set(input, from);
  const length = Number(exports.digestprobe_run(from, input.length, to, size));
  if (length > size) throw new Error(`the WebAssembly module answers with ${length} bytes`);
  return Uint8Array.from(new Uint8Array(exports.memory.buffer, to, length));
}

const askInThread = (module, input) =>
  new Promise((resolve, reject) => {
    const worker = new Worker(import.meta.filename, { workerData: { module, input } });
    worker.on("message", (answer) => resolve(Buffer.from(answer)));
    worker.on("error", reject);
    worker.on("exit", (code) => reject(new Error(`the WebAssembly thread ends with ${code}`)));
  });

/** Builds oracle.rs with the engine of this checkout and the crates of its lock file. */
async function buildOracle() {
  const lock = fs.readFileSync(path.join(checkout, "Cargo.lock"), "utf8");
  const versions = [...lock.matchAll(/^name = "blake3"\nversion = "([^"]+)"/gm)];
  if (versions.length !== 1) throw new Error(`Cargo.lock holds ${versions.length} of blake3`);
  // Always in the same place, so that a second run compiles nothing.
  const root = path.join(TARGET, "digest-oracle");
  const engine = path.join(checkout, "crates/mara-engine");
  const manifest = `[package]
name = "digestprobe-oracle"
edition = "2024"

[dependencies]
mara-engine = { path = ${JSON.stringify(engine)} }
blake3 = "=${versions[0][1]}"

[workspace]

[profile.dev]
opt-level = 1
`;
  const files = {
    "Cargo.toml": manifest,
    "Cargo.lock": lock,
    "src/main.rs": fs.readFileSync(path.join(checkout, "reference/digest/oracle.rs"), "utf8"),
    "src/hash.rs": fs.readFileSync(path.join(engine, "src/hash.rs"), "utf8"),
  };
  fs.mkdirSync(path.join(root, "src"), { recursive: true });
  for (const [name, text] of Object.entries(files)) {
    const file = path.join(root, name);
    // Cargo removes from the copied lock what this program does not need.
    if (name === "Cargo.lock" || !fs.existsSync(file) || fs.readFileSync(file, "utf8") !== text)
      fs.writeFileSync(file, text);
  }
  const target = path.join(TARGET, "digest-target");
  const env = { ...process.env, CARGO_TARGET_DIR: target };
  const { status, stderr } = await run("cargo", ["build", "--quiet", "--jobs", "3"], {
    cwd: root,
    env,
  });
  if (status !== 0) throw new Error(`cargo build: ${stderr}`);
  return path.join(target, "debug/digestprobe-oracle");
}

/** Puts the programs of reference/digest/ into a copy of the workspace. */
function addProbes(copy) {
  const names = ["digestprobe", "digestprobe_host", "digestprobe_web"];
  for (const name of names)
    fs.cpSync(path.join(checkout, "reference/digest", name), copy.file(`blood/${name}`), {
      recursive: true,
    });
  const added = names.map((name) => `"${name}", `).join("");
  copy.edit("blood/workspace.blood", "members: [", `members: [${added}`);
}
const buildNative = (copy) =>
  copy.build(["build", "digestprobe_host.main", "--release", "-o", "../digestprobe.native"]);

/**
 * The real pins with the contents they name, and with others. `wants` is the answer that each record must
 * have, and `pin` the checksum it is about.
 */
function pins() {
  const catalog = fs.readFileSync(path.join(checkout, CATALOG), "utf8");
  const all = [];
  const add = (kind, wants, pin, ...files) =>
    all.push({ ...record(kind, pin, ...files), wants, pin });
  const read = (file) => fs.readFileSync(file);
  const superseded = [];
  // Small files too, which the planted faults also get.
  add("P", "wrong", `blake3:${"0".repeat(64)}`, "wasm", "tags");
  for (const table of catalog.split(/^(?=\[languages\.)/m).slice(1)) {
    const [, language] = table.match(/^\[languages\.(\w+)\]/);
    const fixture = path.join(FIXTURES, language);
    const [module] = fs.readdirSync(fixture).filter((name) => name.endsWith(".wasm"));
    const wasm = read(path.join(fixture, module));
    const released = path.join(fixture, "tags.scm");
    const tags = read(
      fs.existsSync(released) ? released : path.join(checkout, `queries/${language}/tags.scm`),
    );
    const [, pin] = table.match(/^checksum = "([^"]+)"/m);
    add("P", "pinned", pin, wasm, tags);
    add("P", "wrong", pin, wasm.subarray(1), tags);
    add("P", "malformed", pin.toUpperCase(), wasm, tags);
    const replaced = [...table.matchAll(/^superseded = \[(.*)\]/gm)].flatMap(([, list]) =>
      list.match(/blake3:\w+/g),
    );
    const tests = table.match(/^tests = \{ commit = "(\w+)", checksum = "([^"]+)" \}/m);
    if (tests) {
      const query = git("show", `${tests[1]}:queries/${language}/tests.scm`);
      add("Q", "pinned", tests[2], query);
      add("Q", "wrong", tests[2], Buffer.concat([query, Buffer.from("\n")]));
      add("Q", "wrong", tests[2], query.subarray(0, -1));
      add("Q", "malformed", tests[2].slice(0, -1), query);
    }
    superseded.push(
      ...replaced.map((each) => ({
        language,
        module,
        hasReleasedTags: fs.existsSync(released),
        pin: each,
      })),
    );
  }
  // A replaced pin names either a test query or a grammar module of an earlier commit.
  for (const { language, module, hasReleasedTags, pin } of superseded) {
    const queryFile = `queries/${language}/tests.scm`;
    const queryCommits = git("log", "--format=%H", "--", queryFile).toString().trim().split("\n");
    for (const commit of queryCommits.filter(Boolean))
      all.push({ ...record("Q", pin, git("show", `${commit}:${queryFile}`)), pin });
    const wasmFile = `crates/mara/tests/fixtures/grammars/${language}/${module}`;
    const tagsFile = hasReleasedTags
      ? `crates/mara/tests/fixtures/grammars/${language}/tags.scm`
      : `queries/${language}/tags.scm`;
    const grammarCommits = git("log", "--format=%H", "--", wasmFile, tagsFile)
      .toString()
      .trim()
      .split("\n");
    for (const commit of grammarCommits.filter(Boolean))
      all.push({
        ...record(
          "P",
          pin,
          git("show", `${commit}:${wasmFile}`),
          git("show", `${commit}:${tagsFile}`),
        ),
        pin,
      });
  }
  return all;
}

/** Every checksum that the files of `PINNED` hold, each once. */
const realPins = () => [
  ...new Set(
    PINNED.flatMap((file) =>
      fs.readFileSync(path.join(checkout, file), "utf8").match(/blake3:[0-9a-f]{64}/g),
    ),
  ),
];

/** Compares both builds with Rust on all records. Gives Rust's answers by group. */
async function compare(copy, all, oracle, native, module) {
  const flat = all.flatMap(({ name, records }) => records.map((each) => ({ ...each, name })));
  const input = encoded(flat);
  const [output, ...outputs] = await Promise.all([
    ask(oracle, input),
    ask(native, input),
    askInThread(module, input),
  ]);
  checkFraming(copy, output, END, flat.length);
  const rust = answersOf("Rust", output, END, flat.length);
  const [blood, wasm] = ["native", "wasm"].map((build, index) =>
    answersOf(build, outputs[index], END, flat.length),
  );
  /** The answers of each group. */
  const by = (answers) => {
    let at = 0;
    return new Map(
      all.map(({ name, records }) => [name, answers.slice(at, (at += records.length))]),
    );
  };
  const wanted = by(rust);
  for (const [build, answers] of Object.entries({ native: blood, wasm })) {
    copy.row(`answers/number-${build}`, flat.length, answers.length);
    const given = by(answers);
    for (const { name, records, distinct } of all) {
      const mine = given.get(name);
      const theirs = wanted.get(name);
      const wrong = theirs.findIndex((text, index) => text !== mine[index]);
      if (wrong >= 0) {
        const { kind, bytes } = records[wrong];
        const shown = JSON.stringify(bytes.toString("latin1").slice(0, 300));
        console.error(
          `${name} ${String.fromCharCode(kind)} ${shown}\n  Rust:  ${theirs[wrong]}\n  Blood: ${mine[wrong]}`,
        );
      }
      const different = theirs.filter((text, index) => text !== mine[index]).length;
      copy.row(
        `answers/${name}-${build}`,
        { records: records.length, different: 0 },
        { records: mine.length, different },
      );
      if (!distinct) continue;
      // Two inputs with one key would let a stale result pass for a fresh one.
      const inputs = new Set(records.map(({ bytes }) => bytes.toString("latin1"))).size;
      copy.row(`distinct/${name}-${build}`, inputs, new Set(mine).size);
    }
    copy.row(
      `vectors/${build}`,
      VECTORS.map(([, digest]) => digest),
      given.get("vectors"),
    );
    checkPins(copy, build, all.find(({ name }) => name === "pins").records, given.get("pins"));
  }
  return wanted;
}

/** Each real pin takes the contents it names, and nothing else does. */
function checkPins(copy, build, records, given) {
  const answers = given.map((text) => text.split(" ")[0]);
  const wrong = records.filter(({ wants }, index) => wants && wants !== answers[index]);
  copy.row(`pins/${build}-as-pinned`, 0, wrong.length);
  const taken = new Set(
    records.filter((_, index) => answers[index] === "pinned").map(({ pin }) => pin),
  );
  copy.row(
    `pins/${build}-every-real-pin`,
    realPins().sort(),
    realPins()
      .filter((pin) => taken.has(pin))
      .sort(),
  );
}

/** Plants every fault in turn in one of a few copies, and looks for it in the light groups. */
async function plant(copy, all, planters, wanted) {
  const light = all.flatMap(({ name, records }) =>
    records.flatMap((each, index) => {
      if (name === "cuts" && index % CUTS !== 0) return [];
      if (name === "pins" && each.bytes.length > SMALL) return [];
      return [{ ...each, answer: wanted.get(name)[index] }];
    }),
  );
  const input = encoded(light);
  const changed = async (program) => {
    // A fault that leaves an answer out is not found by the answers that are missing.
    const given = answersOf(program, await ask(program, input), END, light.length);
    return light.filter(({ answer }, index) => answer !== given[index]).length;
  };
  const rest = [...FAULTS];
  await Promise.all(
    planters.map(async (planter, index) => {
      // Without a fault the same copy, build and records show no difference.
      copy.row(`faults/none-${index}`, 0, await changed(await buildNative(planter)));
      for (let fault = rest.shift(); fault; fault = rest.shift()) {
        const [name, file, from, to] = fault;
        const restore = planter.edit(`blood/${file}.blood`, from, to);
        const count = await changed(await buildNative(planter));
        restore();
        console.error(`${name}: ${count} of ${light.length} answers change`);
        copy.row(`faults/${name}`, { found: true }, { found: count > 0 });
      }
    }),
  );
}

/** A malformed argument is an error of the caller, not a comparison of some other records. */
async function checkArguments(copy) {
  await Promise.all(
    [["x"], [""], ["-1"], ["1.5"], ["1234567890"], ["1", "2"]].map(async (args) => {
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

const checkAll = (seed) =>
  async function digest(copy) {
    const vectors = VECTORS.map(([length]) => record("n", length));
    const all = [
      { name: "vectors", records: vectors },
      ...groups(seed, COUNT),
      { name: "pins", records: pins() },
    ];
    await checkArguments(copy);
    const planters = Array.from(
      { length: PLANTERS },
      // Each with a cache of its own: builds at once that share one can fail, since one replaces an
      // object that another reads.
      (_, at) => new Copy(path.join(copy.scratch, `planter-${at}`), "first"),
    );
    for (const each of [copy, ...planters]) addProbes(each);
    const web = ["build", "digestprobe_web", "--release", "--target", "wasm32-unknown-unknown"];
    // Cargo alone, and then the copies side by side. The first build of each is the long one.
    const oracle = await buildOracle();
    const [[native, wasm]] = await Promise.all([
      (async () => [
        await buildNative(copy),
        await copy.build([...web, "--emit", "cdylib", "-o", "../digestprobe.wasm"]),
      ])(),
      ...planters.map(buildNative),
    ]);
    const module = new WebAssembly.Module(fs.readFileSync(wasm));
    copy.row("wasm/imports", [], WebAssembly.Module.imports(module));
    const wanted = await compare(copy, all, oracle, native, module);
    await plant(copy, all, planters, wanted);
    copy.rows.sort((a, b) => (a.id < b.id ? -1 : 1));
  };

if (isMainThread) {
  const [seed = "1", ...more] = process.argv.slice(2);
  if (more.length || !/^\d{1,9}$/.test(seed)) {
    console.error(USAGE);
    process.exitCode = 2;
  } else await verify("digest", [checkAll(Number(seed))]);
} else parentPort.postMessage(askModule(workerData));
