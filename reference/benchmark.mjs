// Times whole runs of `mara` beside any other executable with the same command line, in any
// language (ADR-BENCHMARK-CLI, docs/performance.mara.md, Compare executables).
//
//   dev benchmark cli [NAME=PATH...] [-- [--only CASE]... [--size ITEMS]...]
//
// `mara` is the release build of this checkout. Each other executable must first give the same
// answers and write the same files, because a wrong answer can be fast. `--only` selects the cases
// that an unfinished port has.

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { parseArgs } from "node:util";
import { item, LEAN_RUST, mid } from "./cases.mjs";
import {
  cacheGrammars,
  changes,
  checkout,
  command,
  normalize,
  snapshot,
  session,
  write,
} from "./support.mjs";

/** The sizes of 1× and 16× in the performance tests, and the runs of each round. */
const SIZES = { 200: 5, 3200: 3 };
const MIN_ROUNDS = 4;
/** A goal, six requirements, two decisions and a risk, in one document with one source file. */
const CLUSTER = 10;

/** Writes a valid lean project of `size` items, with its code at grammar level. */
function generate(root, size) {
  const files = Object.fromEntries(
    Object.entries(LEAN_RUST).filter(([name]) => name.startsWith(".mara/")),
  );
  for (let c = 0; c < size / CLUSTER; c++) {
    const at = c * CLUSTER;
    const link = (id, n) => `[${id}](#${mid(at + n)})`;
    const text = (what) =>
      `${what} ${c} keeps the original text when another process replaces a file.\n\n` +
      `- It reports the path of \`file ${c}\`.\n- It leaves **every other file** as it is.\n`;
    const items = [
      item(at, `Goal ${c}`, ["Goal", `ID | GOAL-${c}`, "Status | Accepted"], text("Goal")),
    ];
    for (let n = 1; n <= 6; n++) {
      const parent =
        n === 1
          ? `Contributes to | ${link(`GOAL-${c}`, 0)}`
          : `Derives from | ${link(`REQ-${c}-${n - 1}`, n - 1)}`;
      const rows = ["Status | Accepted", "Enforcement | Behavioral", parent];
      const body = text("Requirement") + (n === 3 && c % 10 === 7 ? "\nThe needle is here.\n" : "");
      items.push(
        item(at + n, `Rule ${c} ${n}`, ["Requirement", `ID | REQ-${c}-${n}`, ...rows], body),
      );
    }
    for (const n of [7, 8]) {
      const rows = [`ID | ADR-${c}-${n}`, "Status | Accepted"];
      const target = `Justifies | ${link(`REQ-${c}-${n - 6}`, n - 6)}`;
      items.push(item(at + n, `Choice ${c} ${n}`, ["Decision", ...rows, target], text("Decision")));
    }
    const threat = ["Kind | Operational", `Threatens | ${link(`GOAL-${c}`, 0)}`];
    const risk = ["Risk", `ID | RISK-${c}`, "Status | Accepted", ...threat];
    items.push(item(at + 9, `Danger ${c}`, risk, text("Risk")));
    files[`docs/area${c % 8}/part${c}.mara.md`] =
      `# Part ${c}\n\n---\n\n${items.join("\n---\n\n")}`;
    files[`src/part${c}.rs`] = [1, 2, 3, 4, 5, 6]
      .map(
        (n) =>
          `// @mara implements REQ-${c}-${n}\npub fn rule_${n}(value: u64) -> u64 {\n    value + ${n}\n}\n\n` +
          `// @mara verifies REQ-${c}-${n}\n#[test]\nfn keeps_rule_${n}() {\n    assert_eq!(rule_${n}(1), ${n + 1});\n}\n`,
      )
      .join("\n");
  }
  fs.mkdirSync(root);
  write(root, files);
}

/** The messages of an MCP session: the handshake, then 20 reads, as an agent sends them. */
const SESSION = [
  {
    method: "initialize",
    params: {
      protocolVersion: "2025-11-25",
      capabilities: {},
      clientInfo: { name: "benchmark", version: "1" },
    },
  },
  { notification: true, method: "notifications/initialized" },
  ...Array.from({ length: 20 }, (_, n) => ({
    method: "tools/call",
    params: { name: "get", arguments: { node: `REQ-${n}-2` } },
  })),
];
const SAVED = "Another program saved this line.";

/**
 * The timed commands by name. `warm` runs against a daemon, `mcp` holds a session of `mara mcp`,
 * `edits` names the file that it writes, and `saved` the file that changes just before each run.
 */
const CASES = {
  version: { args: ["--version"], plain: true },
  get: { args: ["get", "REQ-3-2"] },
  "get-warm": { args: ["get", "REQ-3-2"], warm: true },
  "get-after-edit": { args: ["get", "RISK-3"], warm: true, saved: "docs/area3/part3.mara.md" },
  mcp: { mcp: SESSION, warm: true },
  search: { args: ["search", "needle"] },
  list: { args: ["item", "list", "--limit", "100"] },
  code: { args: ["relation", "list", "REQ-3-2"] },
  validate: { args: ["project", "validate"] },
  grounding: { args: ["query", "view", "grounding", "--id", "REQ-3-6"] },
  update: {
    args: ["item", "update", "REQ-3-2", "--title", "A new title"],
    edits: "docs/area3/part3.mara.md",
  },
};

const quote = (word) => `'${word.replaceAll("'", "'\\''")}'`;

function median(values) {
  const sorted = values.toSorted((a, b) => a - b);
  return (sorted[(sorted.length - 1) >> 1] + sorted[sorted.length >> 1]) / 2;
}

/** The environment of a run: a home and a daemon of its own for each executable. */
function environment({ home }, test) {
  const env = { PATH: "/usr/bin:/bin", HOME: home, TMPDIR: home, XDG_RUNTIME_DIR: `${home}/run` };
  return test.warm ? env : { ...env, MARA_NO_DAEMON: "1" };
}

const words = (test) => (test.plain ? test.args : ["--format", "json", ...test.args]);

/** Runs `use` while the daemon of `executable` serves the project, and passes its process ID. */
async function withDaemon(executable, root, use) {
  const env = environment(executable, { warm: true });
  const daemon = async (operation) => {
    const answer = await command(
      executable.file,
      root,
      ["--format", "json", "daemon", operation],
      env,
    );
    assert.equal(answer.status, 0, `${executable.name}: daemon ${operation}: ${answer.stderr}`);
    return JSON.parse(answer.stdout);
  };
  try {
    return await use((await daemon("start")).pid, daemon);
  } finally {
    await daemon("stop");
  }
}

/** Fails unless each executable answers and writes as the first one does. */
async function verify(executables, root, tests) {
  const before = snapshot(root);
  const supplied = JSON.stringify(before);
  for (const [name, test] of tests) {
    let expected;
    for (const executable of executables) {
      const { file, version } = executable;
      const env = environment(executable, test);
      const run = () =>
        test.mcp ? session(file, root, test.mcp, env) : command(file, root, words(test), env);
      let answer;
      if (test.warm) {
        answer = await withDaemon(executable, root, async (_, daemon) => {
          if (test.saved) {
            await run();
            fs.appendFileSync(path.join(root, test.saved), `\n${SAVED}\n`);
          }
          const first = await run();
          assert.ok(
            (await daemon("status")).served > 0,
            `${executable.name}: ${name} used no daemon`,
          );
          return first;
        });
      } else answer = await run();
      if (test.saved) fs.writeFileSync(path.join(root, test.saved), before[test.saved][1]);
      const files = changes(before, snapshot(root));
      if (test.edits) {
        assert.deepEqual(Object.keys(files), [test.edits], `${executable.name}: ${name}`);
        fs.writeFileSync(path.join(root, test.edits), before[test.edits][1]);
      }
      assert.equal(answer.status, 0, `${executable.name}: ${name}: ${answer.stderr}`);
      if (name === "version") answer.stdout = answer.stdout.replace(version, "<version>");
      const server = answer.mcp?.[0]?.result?.serverInfo;
      if (server?.version === version) server.version = "<version>";
      if (test.saved) assert.ok(answer.stdout.includes(SAVED), `${executable.name}: old answer`);
      const actual = normalize(JSON.stringify([answer, files], null, 1), root, supplied);
      expected ??= actual;
      assert.equal(actual, expected, `${executable.name}: wrong result of \`${name}\``);
    }
  }
}

/** The measurements of one round of one executable. */
function hyperfine(executable, root, test, runs, scratch) {
  const report = path.join(scratch, "report.json");
  const options = ["--shell=none", "--style=none", "--output=pipe", "--warmup=1", `--runs=${runs}`];
  if (test.edits) {
    const copy = path.join(scratch, "pristine.md");
    options.push("--prepare", ["cp", copy, path.join(root, test.edits)].map(quote).join(" "));
  }
  if (test.saved) {
    // Every save differs from the one before, as the daemon may ignore an unchanged file.
    const save = `echo '${SAVED}' >> ${quote(path.join(root, test.saved))}`;
    options.push("--prepare", ["sh", "-c", save].map(quote).join(" "));
  }
  const line = [executable.file, ...words(test)].map(quote).join(" ");
  // Hyperfine stops at the first run that fails. The error then includes what it printed.
  execFileSync("hyperfine", [...options, "--export-json", report, line], {
    cwd: root,
    env: { ...environment(executable, test), PATH: process.env.PATH },
    stdio: ["ignore", "ignore", "pipe"],
  });
  return JSON.parse(fs.readFileSync(report, "utf8")).results[0].measurements;
}

/** The sessions of one round, timed from launch to exit. Hyperfine cannot wait for an answer. */
async function sessions(executable, root, test, runs) {
  const env = environment(executable, test);
  const samples = [];
  // The first is a warm-up.
  for (let run = 0; run <= runs; run++) {
    const start = performance.now();
    await session(executable.file, root, test.mcp, env);
    const sample = { time_wall_clock: { value: (performance.now() - start) / 1000 } };
    if (run > 0) samples.push(sample);
  }
  return samples;
}

/** The most memory that the process `pid` has used, in MiB. */
function peakMemory(pid) {
  const status = fs.readFileSync(`/proc/${pid}/status`, "utf8");
  return Number(status.match(/^VmHWM:\s+(\d+) kB$/m)[1]) / 1024;
}

function row(name, executable, { samples, daemon }, reference) {
  const values = (metric) => samples.map((sample) => sample[metric]?.value);
  const wall = values("time_wall_clock").map((seconds) => seconds * 1000);
  const memory = daemon.length ? median(daemon) : median(values("memory_peak_resident")) / 2 ** 20;
  const cells = [
    `\`${name}\``,
    executable.name,
    median(wall).toFixed(2),
    `${Math.min(...wall).toFixed(2)} to ${Math.max(...wall).toFixed(2)}`,
    samples[0].time_cpu ? (median(values("time_cpu")) * 1000).toFixed(2) : "",
    memory.toFixed(1),
    `${(median(wall) / reference).toFixed(2)}×`,
  ];
  console.log(`| ${cells.join(" | ")} |`);
}

async function main() {
  const { values, positionals } = parseArgs({
    allowPositionals: true,
    options: { only: { type: "string", multiple: true }, size: { type: "string", multiple: true } },
  });
  const executables = [["mara", "target/release/mara"], ...positionals.map(named)].map(
    ([name, file]) => ({ name, file: path.resolve(process.env.INIT_CWD ?? checkout, file) }),
  );
  executables[0].file = path.join(checkout, "target/release/mara");
  assert.equal(
    new Set(executables.map((e) => e.name)).size,
    executables.length,
    "names must differ",
  );
  const tests = Object.entries(CASES).filter(([name]) => values.only?.includes(name) ?? true);
  assert.equal(
    tests.length,
    values.only ? new Set(values.only).size : tests.length,
    "unknown case",
  );
  const sizes = Object.entries(SIZES).filter(([size]) => values.size?.includes(size) ?? true);
  assert.ok(sizes.length, `sizes are ${Object.keys(SIZES)}`);
  const hyperfineVersion = execFileSync("hyperfine", ["--version"], { encoding: "utf8" }).trim();
  assert.match(hyperfineVersion, /^hyperfine 2\./, "needs Hyperfine 2");

  // The path of a daemon's socket must stay short, so this is no directory of the checkout.
  const temporary = process.env.TMPDIR || path.join(os.homedir(), ".tmp");
  fs.mkdirSync(temporary, { recursive: true, mode: 0o700 });
  const scratch = fs.realpathSync(fs.mkdtempSync(path.join(temporary, "mara-bench-")));
  try {
    for (const [index, executable] of executables.entries()) {
      executable.home = path.join(scratch, `home-${index}`);
      fs.mkdirSync(path.join(executable.home, "run"), { recursive: true, mode: 0o700 });
      const answer = await command(executable.file, scratch, ["--version"], {});
      executable.version = answer.stdout.trim().replace(/^mara /, "");
    }
    const grammars = path.join(checkout, "crates/mara/tests/fixtures/grammars");
    const homes = executables.map(({ home }) => home);
    assert.equal(cacheGrammars(LEAN_RUST[".mara/config.toml"], grammars, homes), 1);
    const plans = sizes.map(([size, runs]) => ({ size, runs, root: path.join(scratch, size) }));
    for (const { size, root } of plans) {
      generate(root, Number(size));
      await verify(executables, root, tests);
    }

    const processor = `${os.cpus()[0].model}, ${os.availableParallelism()} threads`;
    console.log(`${hyperfineVersion}, ${processor}, load ${os.loadavg()[0].toFixed(2)}`);
    console.log(
      "Warm file cache, times in ms, peak memory in MiB. `get-warm`, `get-after-edit` and `mcp` have the daemon's memory.",
    );
    for (const { name, version, file } of executables) console.log(`${name}: ${version}, ${file}`);
    // Whole rotations, so that each executable runs equally often in each position.
    const rounds = Math.ceil(MIN_ROUNDS / executables.length) * executables.length;
    for (const { size, runs, root } of plans) {
      console.log(`\n${size} items, ${rounds * runs} runs per row\n`);
      console.log("| Case | Executable | Median | Range | CPU | Memory | Time against mara |");
      console.log("| --- | --- | --- | --- | --- | --- | --- |");
      for (const [name, test] of tests) {
        const measured = new Map(executables.map((e) => [e, { samples: [], daemon: [] }]));
        const file = test.edits ?? test.saved;
        const pristine = path.join(scratch, "pristine.md");
        if (file) fs.copyFileSync(path.join(root, file), pristine);
        for (let round = 0; round < rounds; round++) {
          for (let turn = 0; turn < executables.length; turn++) {
            const executable = executables[(turn + round) % executables.length];
            const { samples, daemon } = measured.get(executable);
            const time = async () => {
              const timed = test.mcp ? sessions : hyperfine;
              samples.push(...(await timed(executable, root, test, runs, scratch)));
            };
            if (!test.warm) await time();
            else
              await withDaemon(executable, root, async (pid) => {
                await time();
                daemon.push(peakMemory(pid));
              });
          }
        }
        if (file) fs.copyFileSync(pristine, path.join(root, file));
        const wall = measured
          .get(executables[0])
          .samples.map((s) => s.time_wall_clock.value * 1000);
        for (const [executable, result] of measured) row(name, executable, result, median(wall));
      }
    }
  } finally {
    fs.rmSync(scratch, { recursive: true, force: true });
  }
}

function named(argument) {
  const [, name, file] = argument.match(/^([^=]+)=(.+)$/) ?? [];
  assert.ok(name, `expected NAME=PATH, got ${argument}`);
  return [name, file];
}

await main();
