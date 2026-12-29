// Checks that the Blood engine in blood/engine/ reaches no host (docs/distribution.mara.md,
// ADR-PORT-ENGINE), on disposable copies with stores of their own.
//
//   dev verify engine
//
// It asks Blood for its typed definitions and their callers, and follows every path from every
// definition of the engine outside its tests, called or not. It also looks at what a host can pass in,
// builds a small host as WebAssembly without imports, measures the memory that diagnostics keep, and
// runs the scaling tests of the engine.
// Each check has a control that must fail, most of them in reference/blood-engine/plants/. It prints
// one JSON array with a row {id, expected, actual} for each check and exits as `dev verify cli` does.
//
// Out of scope: traps, running time, and what `std` does below the functions listed here, which is
// reviewed once for each release of Blood.
//
// Needs Blood, Clang, glibc and `wasm-ld`. Takes 20 s for 88 checks. Writes the rows to
// target/verify/blood-engine.json and the reachable code to blood-engine-reach.json there.
//
// @mara enforces ADR-PORT-ENGINE

import fs from "node:fs";
import path from "node:path";
import { run, verify } from "./blood-copy.mjs";
import { checkout } from "./support.mjs";

/**
 * The release of Blood whose `std` the lists below were read for. For another one, read
 * `std` again, first of all the new files and functions, before you change this.
 */
const REVIEWED = "0.0.25";
/** Files of `std` that observe or change the host, some of them without `needs`. */
const HOST = /^std\/(rt|sys|os|perf|sync|tasks|hot|ffi|sim|test|log)(\/|\.blood$)/;
/** What the engine may use of the runtime, which only allocates, copies and frees memory. */
const MEMORY = ["std.rt.str_with_capacity"];
/** Functions of the `HOST` files that name the target of the build. */
const TARGET = new Set([
  "std.os.linux",
  "std.os.macos",
  "std.os.windows",
  "std.os.target",
  "std.os.target_os",
]);
/**
 * The functions of `std` that ask for the target only to choose a faster way to the same answer. Any
 * other one that asks is refused, as `cli.matches_bytes` and `std.path.host_flavor` are.
 */
const SAME_ANSWER = new Set([
  "std.Vec.cap",
  "std.hash.Blake3.update",
  "std.hash.crc32_from",
  "std.hash.hash_multi_chunk",
  "std.hash.hash_multi_chunk_keyed",
  "std.hash.mix_rows",
  "std.hash.subtree_cv",
  "std.json_onepass_struct",
  "std.slice.sort_unstable",
]);
const PURE = new Set([...TARGET, "std.test.Asserts"]);
/**
 * Functions whose answer differs with the target. The size of a type differs between native and
 * WebAssembly. An unstable sort chooses its algorithm by that size, so equal elements end in another
 * order, and `bind` charges its budget by it. The spare room of a value is what the allocator gave,
 * so its capacity, `try_push` and what writes into that room differ too. A result that is no number
 * has other bits, which `to_bits`, `copysign` and vectors of floats show. The rest ask the processor.
 */
const BY_TARGET =
  /^(std\.(mem\.(size_of|align_of)|meta\.layout|cpu\..+|crypto\..+\.has_hw|(Vec|slice)\.sort_unstable\w*|(Vec|buf)\.try_push|(\w+\.)+(cap|capacity)|bytes\.SpareWriter\..+|json\.\w+_spare|f\d+\.(to_bits|copysign|fma)|simd\..*f\d+.*)|bind\..+)$/;
/** The traits whose implementations the language alone writes. */
const BUILT_IN = new Set(["Clone", "Copy", "Discard"]);
/** The traits that the engine may implement. No method of theirs takes a function. */
const VALUE_TRAITS = new Set(
  ["Clone", "Copy", "Default", "Discard", "Eq", "Hash", "Ord", "Show"].map((name) => `std.${name}`),
);

/** The compiler and all that the engine reaches in `std` and its packages. */
const REACH = path.join(checkout, "target/verify/blood-engine-reach.json");
const PARTS = path.join(checkout, "reference/blood-engine");

const DATA = new Set(["struct", "enum", "refined", "const"]);
const SERVICES = new Set(["service", "layer", "bundle"]);

/** What the check cannot decide. It is no answer, so it never counts as one. */
class Undecided extends Error {}

/** Copies a file or directory into `copy`, beside what is there. Never replaces a file. */
function take(copy, from, to) {
  if (fs.statSync(from).isDirectory()) {
    fs.mkdirSync(copy.file(to), { recursive: true });
    for (const name of fs.readdirSync(from)) take(copy, path.join(from, name), `${to}/${name}`);
  } else fs.copyFileSync(from, copy.file(to), fs.constants.COPYFILE_EXCL);
}

/** Adds the package in reference/blood-engine/`from` as a member of the workspace of `copy`. */
function member(copy, from, name) {
  take(copy, path.join(PARTS, from), `blood/${name}`);
  copy.edit("blood/workspace.blood", "members: [", `members: ["${name}", `);
}

/** Blood source without its comments and with empty strings. */
const bare = (source) =>
  source.replace(/"(?:[^"\\\n]|\\.)*"|\/\/[^\n]*/g, (part) => (part[0] === '"' ? '""' : ""));

/** What in a manifest of the workspace or the engine could give the engine a capability. */
function manifestProblems(file, source) {
  const manifest = bare(source);
  const problems = [];
  if (file.endsWith("package.blood")) {
    // The package's own fields, not those of its dependencies.
    let own = manifest.slice(manifest.indexOf("{") + 1, manifest.lastIndexOf("}"));
    for (let last; last !== own;) [last, own] = [own, own.replace(/\{[^{}]*\}/g, "")];
    if (!/\bcaps:\s*\[\s*\]/.test(own)) problems.push(`${file}: set \`caps: []\``);
    if (/\bcaps:\s*\[\s*[^\s\]]/.test(manifest)) problems.push(`${file}: grant no capability`);
  }
  for (const [, field] of manifest.matchAll(
    /\b(ffi|allow_ffi|allow_callbacks|grants|test_caps|trust)\s*:/g,
  ))
    problems.push(`${file}: remove \`${field}\``);
  return problems;
}

/** Whether a file holds only tests, whose effects are their own. */
const isTest = ({ file }) => /(_tests|_spec|(^|\/)tests)\.blood$/.test(file);
const isStd = ({ file }) => file.startsWith("std/");
const isRuntime = ({ file }) => file.startsWith("std/rt/");

/**
 * The definitions of a workspace and what each one uses, from Blood's own typed graph. Refuses a
 * compiler whose `std` was not `reviewed`.
 */
async function graphOf(copy, reviewed = REVIEWED) {
  const { stdout } = await copy.blood(["--version"]);
  const version = stdout.trim();
  if (!version.startsWith(`blood ${reviewed} `))
    throw new Undecided(`std was reviewed for Blood ${reviewed}, not ${version}`);
  const ask = async (...args) => {
    const { status, stdout, stderr } = await copy.blood(args);
    if (status !== 0)
      throw new Undecided(`blood ${args.slice(0, 5).join(" ")}: ${stdout}${stderr}`);
    return stdout;
  };
  await ask("check");
  const all = JSON.parse(await ask("--json", "map", "--deps", "--all"));
  const definitions = new Map(all.map((definition) => [definition.name, definition]));
  // Blood lists callers, so ask for those of everything that a path can pass through.
  const names = all.filter((definition) => !isTest(definition)).map(({ name }) => name);
  const uses = new Map(names.map((name) => [name, new Set()]));
  for (let at = 0; at < names.length; at += 4000) {
    const batch = names.slice(at, at + 4000);
    const answer = JSON.parse(await ask("--json", "show", "--callers", ...batch));
    if (!answer.ok || answer.items?.length !== batch.length)
      throw new Undecided("Blood did not answer for every definition");
    for (const { binding, callers } of answer.items)
      for (const caller of callers) uses.get(caller.binding)?.add(binding);
  }
  // Blood names a trait for a generic call and nothing for an operator, so every implementation for a
  // type may run where the type is used. One for a type of `std` or a type parameter may run where its
  // trait is used. Those of `std` itself are left out: a `std` type that works with the host comes from
  // a function that this check refuses.
  for (const definition of all) {
    if (definition.kind !== "impl" || isStd(definition) || isTest(definition)) continue;
    const type = definitions.get(/ for ([\w.]+)/.exec(definition.sig)?.[1]);
    const used =
      type && !isStd(type)
        ? [type.name]
        : [...uses.get(definition.name)].filter((name) => definitions.get(name)?.kind === "trait");
    for (const name of used) uses.get(name).add(definition.name);
  }
  // The source of each type that the engine names, directly or in another type.
  const types = new Set();
  const visit = (name) => {
    for (const used of uses.get(name) ?? [])
      if (DATA.has(definitions.get(used)?.kind) && !types.has(used)) {
        types.add(used);
        visit(used);
      }
  };
  for (const { name, kind } of engineOf(definitions)) {
    if (DATA.has(kind)) types.add(name);
    visit(name);
  }
  const sources = JSON.parse(await ask("--json", "show", ...types));
  if (!sources.ok || sources.items?.length !== types.size)
    throw new Undecided("Blood did not show every type");
  const source = new Map(sources.items.map(({ name, text }) => [name, bare(text)]));
  return { version, definitions, uses, source };
}

/** What the engine defines outside its tests. */
const engineOf = (definitions) =>
  [...definitions.values()].filter((d) => d.file.startsWith("engine/") && !isTest(d));

/** Why a definition gives the code that uses it more than its arguments. */
function effectOf({ name, kind, file, sig }, { uses, definitions }, memory) {
  if (PURE.has(name)) return null;
  if (/\bneeds\s*\{\s*[^\s}]/.test(sig)) return "takes a service from its caller";
  if (SERVICES.has(kind)) return `is a ${kind}`;
  if (name === "std.dbg") return "prints";
  if (HOST.test(file) && !DATA.has(kind) && kind !== "trait" && !memory.includes(name))
    return `is host code in ${file}`;
  if (
    !SAME_ANSWER.has(name) &&
    !memory.includes(name) &&
    [...uses.get(name)].some((used) => TARGET.has(used))
  )
    return "asks which host it runs on";
  if (isStd(definitions.get(name))) return null;
  for (const used of uses.get(name)) {
    if (BY_TARGET.test(used)) return `uses ${used}, whose answer depends on the target`;
    const { file: from, kind: what } = definitions.get(used) ?? {};
    if (what === "const" && HOST.test(from ?? "")) return `uses ${used}, a value of the host`;
  }
  return null;
}

/** The text between the first bracket `open` of `text` and the one that closes it. */
function within(text, open, close) {
  const start = text.indexOf(open);
  let depth = 0;
  for (let at = start; at >= 0 && at < text.length; at += 1) {
    if (text[at] === open) depth += 1;
    // Not the `>` of an arrow.
    else if (text[at] === close && text[at - 1] !== "-") depth -= 1;
    if (depth === 0) return text.slice(start + 1, at);
  }
  return "";
}

/** How a host could give a public function of the engine code to run, besides a service. */
function openingOf({ name, kind, sig }, { uses, definitions, source }) {
  // Blood's graph holds no methods of a trait, so a trait that a host can name is refused whole.
  if (kind === "trait" && !sig.startsWith("priv ")) return "is a trait that a host can use";
  if (kind === "impl") {
    // By the full name, since a dependency can have a trait with the name of one of `std`.
    const traits = [...uses.get(name)].filter((used) => definitions.get(used)?.kind === "trait");
    const other = traits.find((used) => !VALUE_TRAITS.has(used) && !used.startsWith("engine."));
    if (other) return `implements \`${other}\`, which a host can use`;
    if (!traits.length) return "implements a trait that Blood does not name";
  }
  if (sig.startsWith("priv ")) return null;
  const holds = (type, seen = new Set()) => {
    if (seen.has(type)) return false;
    seen.add(type);
    if (source.get(type)?.includes("->")) return true;
    return [...uses.get(type)].some(
      (used) => DATA.has(definitions.get(used)?.kind) && holds(used, seen),
    );
  };
  // Any implementation for such a type, also a derived one, could run the code of a host.
  if (["struct", "enum", "refined"].includes(kind)) {
    // Not the `<` of a refinement, as in `type Offset = u64 where self < 9`.
    if (/\b(struct|enum|type)\s+[\w.]+\s*</.test(sig)) return "takes a type from its caller";
    return holds(name) ? "holds a function" : null;
  }
  if (kind !== "fn") return null;
  const generic = /^[^(]*?</.test(sig) ? within(sig, "<", ">") : "";
  const traits = [...generic.matchAll(/[:+]\s*(\??)([\w.]+)/g)]
    .filter(([, optional]) => !optional)
    .map(([, , trait]) => trait)
    .filter((trait) => !BUILT_IN.has(trait.replace(/^std\./, "")));
  if (traits.length) return `runs the \`${traits.join("`, `")}\` of its caller`;
  const parameters = within(
    generic ? sig.slice(sig.indexOf(generic) + generic.length) : sig,
    "(",
    ")",
  );
  const named = [...uses.get(name)].filter(
    (used) =>
      source.has(used) && new RegExp(`(^|[^\\w])${used.split(".").at(-1)}\\b`).test(parameters),
  );
  if (parameters.includes("->") || named.some((type) => holds(type)))
    return "takes a function from its caller";
  return null;
}

/**
 * Each definition of the engine that can reach the host, with the shortest path there, or that lets a
 * host pass in code. `memory` names the functions of the runtime that may be used.
 */
function effects(graph, memory = MEMORY) {
  const { definitions, uses } = graph;
  const usedBy = new Map();
  for (const [name, all] of uses)
    for (const used of all) usedBy.set(used, [...(usedBy.get(used) ?? []), name]);
  const why = new Map();
  for (const name of uses.keys()) {
    const effect = effectOf(definitions.get(name), graph, memory);
    if (effect) why.set(name, `${name} ${effect}`);
  }
  for (const name of why.keys())
    for (const user of usedBy.get(name) ?? [])
      // A Map also visits the keys added while it is read. The runtime below `memory` is reviewed.
      if (!why.has(user) && !PURE.has(user) && !memory.includes(user))
        why.set(user, `${user} > ${why.get(name)}`);
  const found = {};
  for (const definition of engineOf(definitions)) {
    const problem = why.get(definition.name);
    const opening = openingOf(definition, graph);
    if (problem) found[definition.name] = problem;
    else if (opening) found[definition.name] = `${definition.name} ${opening}`;
  }
  return found;
}

/** What the engine reaches, to compare when Blood or a dependency changes. */
function reachOf({ version, definitions, uses }) {
  const reached = new Set(engineOf(definitions).map(({ name }) => name));
  for (const name of reached)
    if (!isRuntime(definitions.get(name)))
      for (const used of uses.get(name) ?? []) reached.add(used);
  const all = [...reached].map((name) => definitions.get(name));
  return {
    version,
    engine: engineOf(definitions).length,
    reached: reached.size,
    runtime: all
      .filter(isRuntime)
      .map(({ name, file }) => `${file}: ${name}`)
      .sort(),
    files: [...new Set(all.map(({ file }) => file))].sort(),
  };
}

/** Attributes that give C a function of the engine, in its sources outside the tests. */
function exportsIn(copy) {
  const files = fs.readdirSync(copy.file("blood/engine"), { recursive: true });
  return files
    .filter((file) => file.endsWith(".blood") && !isTest({ file }))
    .filter((file) => exported(fs.readFileSync(copy.file(`blood/engine/${file}`), "utf8")));
}
const exported = (source) => /@(export|c_fn)\b/.test(bare(source));

/** The message with which `check` could not decide. */
async function undecided(check) {
  try {
    await check();
    return "decided";
  } catch (error) {
    if (error instanceof Undecided) return error.message;
    throw error;
  }
}

function checkManifests(copy) {
  const engine = "blood/engine/package.blood";
  const read = (file) => fs.readFileSync(copy.file(file), "utf8");
  const problems = ["blood/workspace.blood", engine].flatMap((file) =>
    manifestProblems(file, read(file)),
  );
  copy.row("manifest/engine", [], problems);
  copy.row("manifest/exports", [], exportsIn(copy));
  const given = (fields) => manifestProblems(engine, `Package {\n    name: "engine"\n${fields}\n}`);
  for (const [id, fields, expected] of [
    ["comment", "// caps: []", ["set `caps: []`"]],
    ["capability", "caps: [.Fs]", ["set `caps: []`", "grant no capability"]],
    ["dependency", 'caps: [], deps: [Dep { name: "x", caps: [.Clock] }]', ["grant no capability"]],
    ["only-in-dependency", 'deps: [Dep { name: "x", caps: [] }]', ["set `caps: []`"]],
    ["ffi", 'caps: [], ffi: Ffi { symbols: ["engine_*"] }', ["remove `ffi`"]],
    ["callbacks", "caps: [], deps: [Dep { allow_callbacks: [] }]", ["remove `allow_callbacks`"]],
    ["tests", "caps: [], test_caps: [.Fs]", ["remove `test_caps`"]],
    ["harmless", 'caps: [] // ffi: Ffi {}\n    about: "grants: [.Fs]"', []],
  ])
    copy.row(
      `manifest/${id}`,
      expected.map((problem) => `${engine}: ${problem}`),
      given(fields),
    );
  copy.row(
    "manifest/export-is-found",
    [true, true, false],
    [
      '@export("engine_x") pub fn x() {}',
      '@inline @c_fn("x") pub fn x() {}',
      '// @export("x")\npub fn x() -> str { "@export" }',
    ].map(exported),
  );
}

async function checkEffects(copy) {
  const graph = await graphOf(copy);
  copy.row("effects/engine", {}, effects(graph));
  // The controls: a function of the runtime that nobody reviewed, and a compiler of another release.
  const unreviewed = Object.values(effects(graph, []));
  copy.row("effects/unreviewed-runtime", MEMORY, [
    ...new Set(unreviewed.map((problem) => / > ([\w.]+) is host code in /.exec(problem)?.[1])),
  ]);
  const message = await undecided(() => graphOf(copy, "0.0.24"));
  copy.row(
    "effects/other-compiler",
    true,
    message.startsWith("std was reviewed for Blood 0.0.24, not"),
  );
  fs.mkdirSync(path.dirname(REACH), { recursive: true });
  fs.writeFileSync(REACH, `${JSON.stringify(reachOf(graph), null, 2)}\n`);
}

/** Each definition of `source` with the comment of plants/engine/planted.blood above it. */
function plantsOf(source) {
  const plants = {};
  let expected = null;
  for (const line of source.split("\n")) {
    const comment = /^\/\/ (?:refused: (.*)|pure)$/.exec(line);
    if (comment) expected = comment[1] ?? "";
    const name =
      /^(?:pub |priv )?(?:extern )?(?:fn|service|trait|struct) (\w+)/.exec(line)?.[1] ??
      /^impl ([\w.]+ for \w+)/.exec(line)?.[1].replace(" for ", "_for_").replace(".", "_");
    if (name && expected !== null) {
      plants[`engine.planted.${name}`] = expected;
      expected = null;
    }
  }
  return plants;
}

async function checkPlanted(copy) {
  member(copy, "plants/planted", "planted");
  const engine = "blood/engine/package.blood";
  const dependency = 'Dep { name: "planted", caps: [] }';
  if (/\bdeps:\s*\[/.test(bare(fs.readFileSync(copy.file(engine), "utf8"))))
    copy.edit(engine, "\n    deps: [", `\n    deps: [${dependency}, `);
  else copy.edit(engine, "caps: []", `caps: []\n    deps: [${dependency}]`);
  take(copy, path.join(PARTS, "plants/engine"), "blood/engine");
  const plants = plantsOf(fs.readFileSync(copy.file("blood/engine/planted.blood"), "utf8"));
  const found = effects(await graphOf(copy));
  for (const [name, expected] of Object.entries(plants)) {
    const problem = found[name] ?? "";
    // The whole path when it does not hold the words that the plant expects.
    const matches = expected ? problem.includes(expected) : problem === "";
    copy.row(`effects/${name.split(".").at(-1)}`, expected, matches ? expected : problem);
  }
  const others = Object.keys(found).filter((name) => !(name in plants));
  copy.row("effects/only-the-plants", [], others);

  // What Blood itself refuses is no answer either.
  fs.writeFileSync(
    copy.file("blood/engine/provided.blood"),
    `namespace engine.planted
pub fn provided(path: str) -> u64 { provide { std.sys.Host } { (std.sys.Fs.read(path) ?? []).len() } }
`,
  );
  const message = await undecided(() => graphOf(copy));
  copy.row("effects/refused-by-blood", true, message.includes("only a program root grants it"));
}

/** Contents of a file: ordinary, malformed, and of the lengths around the blocks of BLAKE3. */
const FILES = [
  "",
  "# Title\r\n\r\nText\rmore\n",
  "\ufeffé 💚",
  [97, 10, 195, 40],
  [237, 160, 128],
  [0, 255],
  ...[63, 64, 65, 1023, 1024, 1025, 5000].map((length) => Buffer.alloc(length, "é\n")),
].map((contents) => Buffer.from(contents));

const WASM = [
  "build",
  "probe",
  "--release",
  "--target",
  "wasm32-unknown-unknown",
  "--emit",
  "cdylib",
  "-o",
];

async function checkHosts(copy) {
  member(copy, "probe", "probe");
  const probe = await copy.build(["build", "probe.main", "--release", "-o", "../probe-native"]);
  const compiled = async (name) =>
    WebAssembly.compile(fs.readFileSync(await copy.build([...WASM, `../${name}`])));
  const module = await compiled("probe.wasm");
  const imports = WebAssembly.Module.imports(module);
  copy.row("wasm/imports", [], imports);
  const exports = WebAssembly.Module.exports(module).map(({ name }) => name);
  copy.row(
    "wasm/exports",
    ["probe_answer", "probe_overflow"],
    // The rest is Blood's own, for memory and traps.
    exports
      .filter(
        (name) => !/^(memory|__wasm_call_ctors|blood_alloc|blood_free|__blood_\w+)$/.test(name),
      )
      .sort(),
  );
  const { exports: wasm } = await WebAssembly.instantiate(module, {});
  const native = (words) => run(probe, words.map(String), { cwd: copy.root });
  const answers = await Promise.all(
    FILES.map(async (contents) => {
      const at = wasm.blood_alloc(contents.length, 16) >>> 0;
      new Uint8Array(wasm.memory.buffer, at, contents.length).set(contents);
      const number = String(BigInt.asUintN(64, wasm.probe_answer(at, contents.length)));
      const { stdout } = await native([...contents]);
      return { wasm: number, native: stdout.split("\n")[0] };
    }),
  );
  copy.row(
    "wasm/same-answers",
    answers.map(({ native: answer }) => answer),
    answers.map(({ wasm: answer }) => answer),
  );
  copy.row(
    "wasm/distinct-answers",
    FILES.length,
    new Set(answers.map(({ wasm: answer }) => answer)).size,
  );
  // A full counter stops the program on both, and holds the largest number.
  copy.row(
    "work/full-counter",
    String(2n ** 64n - 1n),
    String(BigInt.asUintN(64, wasm.probe_overflow(0n))),
  );
  const { status, stdout, stderr } = await native(["overflow"]);
  copy.row(
    "work/overflow-native",
    { status: 101, stdout: "", trap: true },
    { status, stdout, trap: stderr.includes("blood trap: integer_overflow") },
  );
  let trapped = false;
  try {
    wasm.probe_overflow(1n);
  } catch (error) {
    trapped = error instanceof WebAssembly.RuntimeError;
  }
  copy.row("work/overflow-wasm", true, trapped);

  // The control: a host function that the module needs is one of its imports.
  // Without this flag such a module does not link.
  copy.edit(
    "blood/probe/package.blood",
    "ffi: Ffi {",
    'ffi: Ffi { common: Link { ld_flags: ["--allow-undefined"] },',
  );
  fs.appendFileSync(
    copy.file("blood/probe/probe.blood"),
    `
priv extern service Clock { fn now() -> u64 = "probe_clock" }

@export("probe_now")
pub fn now() -> u64 { provide { Clock } { Clock.now() } }
`,
  );
  const found = WebAssembly.Module.imports(await compiled("importing.wasm"));
  copy.row(
    "wasm/import-is-found",
    ["probe_clock"],
    found.map(({ name }) => name),
  );
}

const SWITCH = { BLOOD_RT_NOCACHE: "1" };

async function checkMemory(copy) {
  member(copy, "meter", "meter");
  const measure = async (env, ...options) => {
    const { status, stdout, stderr } = await copy.blood(["test", "meter", ...options], env);
    const text = stdout + stderr;
    const said = /"([^"\n]*)" != ""/.exec(text)?.[1].replaceAll(/\d{4,}/g, "N");
    return { status, passed: Number(/ passed=(\d+)/.exec(text)?.[1]), said: said ?? "" };
  };
  const freed = { status: 0, passed: 1, said: "" };
  copy.row("memory/dev", freed, await measure(SWITCH));
  copy.row("memory/release", freed, await measure(SWITCH, "--release"));
  // Without the switch the runtime keeps freed blocks, and the test must say so.
  const kept = "one name takes 0 bytes and leaves 0: run with BLOOD_RT_NOCACHE=1";
  copy.row("memory/without-switch", { status: 1, passed: 0, said: kept }, await measure({}));
  // The control: the same names, moved into a table that outlives the diagnostics.
  copy.edit(
    "blood/meter/retire.blood",
    "    let _ = (diagnostics.len(), kept.len())\n",
    "    for problem in mut diagnostics { kept.push(std.mem.take(mut problem.code)) }\n",
  );
  const leaked = { status: 1, passed: 0, said: "N bytes stay allocated after N dropped names" };
  copy.row("memory/leak-is-found", leaked, await measure(SWITCH));
}

/** The scaling tests of the engine, and slower code that each of them must refuse. */
async function checkScaling(copy) {
  const measure = async () => {
    const { status, stdout } = await copy.blood(["--json", "test", "engine/scaling_tests.blood"]);
    const { choices } = JSON.parse(stdout);
    const failed = choices.filter(({ observation }) => observation?.stop === "Failed");
    return { status, ran: choices.length, failed: failed.map(({ name }) => name).sort() };
  };
  copy.row("scaling/engine", { status: 0, ran: 6, failed: [] }, await measure());
  const slower = async (id, file, from, to, ...tests) => {
    const restore = copy.edit(file, from, to);
    copy.row(`scaling/${id}`, { status: 1, ran: 6, failed: tests }, await measure());
    restore();
  };
  // A plan that looks for a repeated path in all its writes.
  await slower(
    "scan-of-writes-is-found",
    "blood/engine/edit.blood",
    "if !plan.paths.insert(path.clone()) { fail RepeatedWrite { path: path.clone() } }",
    "for write in plan.writes { if write.path == path { fail RepeatedWrite { path: path.clone() } } }",
    "engine.edit_plan_growth_per_doubling",
  );
  // A copy of all paths for each one, which is a single step.
  await slower(
    "copy-of-paths-is-found",
    "blood/engine/edit.blood",
    "if !plan.paths.insert(path.clone()) {",
    "let known = plan.paths.clone()\n    if known.contains(path) || !plan.paths.insert(path.clone()) {",
    "engine.edit_plan_bytes_growth_per_doubling",
  );
  // The sort of `std` that changes its method above 256 items.
  await slower(
    "change-of-sort-is-found",
    "blood/engine/files.blood",
    "items.sort_indexed_by {",
    "items.sort_by {",
    "engine.file_snapshot_new_bytes_growth_per_doubling",
    "engine.file_snapshot_new_growth_per_doubling",
  );
}

verify("blood-engine", [
  checkManifests,
  checkEffects,
  checkPlanted,
  checkHosts,
  checkMemory,
  checkScaling,
]);
