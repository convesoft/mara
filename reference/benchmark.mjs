// Times whole runs of `mara` beside any other executable with the same command line, in any
// language (ADR-BENCHMARK-CLI, docs/performance.mara.md, Compare executables).
//
//   dev benchmark cli [NAME=PATH...] [-- [--only CASE]... [--size ITEMS]...]
//
// `mara` is the release build of this checkout. Each other executable must first give the same
// answers and write the same files, because a wrong answer can be fast. `--only` selects the cases
// that an unfinished port has.

import assert from "node:assert/strict";
import { execFile, execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { parseArgs, promisify } from "node:util";
import { LEAN_RUST } from "./cases.mjs";
import {
  cacheGrammars,
  changes,
  checkout,
  command,
  normalize,
  snapshot,
  session,
} from "./support.mjs";
import {
  environment,
  generate,
  median,
  named,
  peakMemory,
  remove,
  rounds,
  SAVED,
  scratchDirectory,
  settle,
  SIZES,
  withDaemon,
} from "./timing.mjs";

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

const words = (test) => (test.plain ? test.args : ["--format", "json", ...test.args]);

/** Replaces the version of the executable in the handshake of an MCP session. */
function withoutVersion(answer, version) {
  const server = answer.mcp?.[0]?.result?.serverInfo;
  if (server?.version === version) server.version = "<version>";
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
          // Only the requests of the run that is checked count.
          const { served } = await daemon("status");
          const checked = await run();
          const reads = (await daemon("status")).served - served;
          const expected = test.mcp?.filter(({ method }) => method === "tools/call").length ?? 1;
          assert.ok(reads >= expected, `${executable.name}: ${name} used no daemon`);
          return checked;
        });
      } else answer = await run();
      if (test.saved) {
        const file = path.join(root, test.saved);
        const saved = `${before[test.saved][1]}\n${SAVED}\n`;
        assert.equal(fs.readFileSync(file, "utf8"), saved, `${executable.name}: ${name} wrote`);
        fs.writeFileSync(file, before[test.saved][1]);
      }
      const files = changes(before, snapshot(root));
      if (test.edits) {
        assert.deepEqual(Object.keys(files), [test.edits], `${executable.name}: ${name}`);
        fs.writeFileSync(path.join(root, test.edits), before[test.edits][1]);
      }
      assert.equal(answer.status, 0, `${executable.name}: ${name}: ${answer.stderr}`);
      if (name === "version") answer.stdout = answer.stdout.replace(version, "<version>");
      withoutVersion(answer, version);
      if (test.saved) assert.ok(answer.stdout.includes(SAVED), `${executable.name}: old answer`);
      const actual = normalize(JSON.stringify([answer, files], null, 1), root, supplied);
      expected ??= actual;
      assert.equal(actual, expected, `${executable.name}: wrong result of \`${name}\``);
    }
  }
}

/** The measurements of one round of one executable. */
async function hyperfine(executable, root, test, runs, scratch) {
  const report = path.join(scratch, "report.json");
  const options = ["--shell=none", "--style=none", "--output=pipe", "--warmup=1", `--runs=${runs}`];
  if (test.edits) {
    const copy = path.join(scratch, "pristine.md");
    options.push("--prepare", ["cp", copy, path.join(root, test.edits)].map(quote).join(" "));
  }
  if (test.saved) {
    // Every save has the same length and another text, as the daemon may ignore an unchanged file.
    const next = quote(path.join(scratch, "next.md"));
    const line = `echo "${SAVED} $(date +%N)"`;
    const save =
      `{ cat ${quote(path.join(scratch, "pristine.md"))}; ${line}; } > ${next}` +
      ` && mv ${next} ${quote(path.join(root, test.saved))}`;
    options.push("--prepare", ["sh", "-c", save].map(quote).join(" "));
  }
  const line = [executable.file, ...words(test)].map(quote).join(" ");
  // Hyperfine stops at the first run that fails. The error then includes what it printed.
  // It runs beside this process, so that an interrupt can end it.
  await promisify(execFile)("hyperfine", [...options, "--export-json", report, line], {
    cwd: root,
    env: { ...environment(executable, test), PATH: process.env.PATH },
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
    const answer = await session(executable.file, root, test.mcp, env);
    const sample = { time_wall_clock: { value: (performance.now() - start) / 1000 } };
    assert.equal(answer.status, 0, `${executable.name}: a timed session failed: ${answer.stderr}`);
    withoutVersion(answer, executable.version);
    // Every session of a project must give the same answers, and print nothing else.
    const answers = JSON.stringify(answer);
    test.sessions ??= new Map();
    if (!test.sessions.has(root)) test.sessions.set(root, answers);
    assert.equal(
      answers,
      test.sessions.get(root),
      `${executable.name}: wrong answer in a timed session`,
    );
    if (run > 0) samples.push(sample);
  }
  return samples;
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

  const scratch = scratchDirectory();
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
    const count = rounds(executables.length);
    for (const { size, runs, root } of plans) {
      console.log(`\n${size} items, ${count * runs} runs per row\n`);
      console.log("| Case | Executable | Median | Range | CPU | Memory | Time against mara |");
      console.log("| --- | --- | --- | --- | --- | --- | --- |");
      for (const [name, test] of tests) {
        const measured = new Map(executables.map((e) => [e, { samples: [], daemon: [] }]));
        const file = test.edits ?? test.saved;
        const pristine = path.join(scratch, "pristine.md");
        if (file) fs.copyFileSync(path.join(root, file), pristine);
        await settle(root);
        for (let round = 0; round < count; round++) {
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
    remove(scratch);
  }
}

await main();
