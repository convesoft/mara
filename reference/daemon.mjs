// Checks the daemon of the Blood port as processes (docs/daemon.mara.md).
//
//   dev verify daemon [RUST]
//
// The tests in blood/ prove the parts. This proves what only processes show: starts, restarts, stops,
// lost daemons, idle exit, what a daemon keeps of its caller, and that no failure leaves a process,
// descriptor or directory behind.
//
// daemon-mara.mjs does the same with RUST, target/debug/mara by default, and with the debug and the
// release build of the port, which must answer alike. daemon-fixture.mjs runs a program whose test
// operations wait, trap, write and evaluate, in both modes. A further copy of the port has an operation
// that traps. Faults in the sources of another copy are
// the controls: the case that a fault names must fail on it.
//
// It builds disposable copies, and every daemon runs in directories of its own. Prints one JSON array
// of rows {id, expected, actual} and exits as `dev verify cli` does. Linux only.
//
// Needs Blood, Clang, `flock`, `script`, `unshare` with user namespaces and the Rust build. Takes 35 s
// for 96 checks, 8 of them faults that must be found. Writes the rows to target/verify/daemon.json.
//
// @mara verifies ADR-ON-DEMAND-DAEMON
// @mara verifies ADR-DAEMON-PER-VERSION
// @mara verifies ADR-PORT-CALLS
// @mara verifies REQ-FIRST-CALL-IN-PROCESS

import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { Copy, DEBUG, RELEASE } from "./blood-copy.mjs";
import { abandon } from "./daemon-box.mjs";
import * as fixture from "./daemon-fixture.mjs";
import * as mara from "./daemon-mara.mjs";
import { checkout } from "./support.mjs";

const ROWS = path.join(checkout, "target/verify/daemon.json");
/** Cases at once. Most of their time they wait. */
const PARALLEL = 16;

const same = (expected, actual) => JSON.stringify(expected) === JSON.stringify(actual);

/** Runs at most `PARALLEL` functions at once, in the order of the calls. */
function limited() {
  let free = PARALLEL;
  const waiting = [];
  return async (work) => {
    if (free > 0) free -= 1;
    else await new Promise((resolve) => waiting.push(resolve));
    try {
      return await work();
    } finally {
      const next = waiting.shift();
      if (next) next();
      else free += 1;
    }
  };
}

const turn = limited();

/** The cases that have begun and not ended. */
const open = new Set();
/** The directory of the copies, once it is there. */
let scratch;
// Node exits with 0 when nothing is left to wait for, also while a promise is pending.
process.exitCode = 2;
process.on("exit", () => {
  if (open.size) console.error(`daemon: never ended: ${[...open].join(", ")}`);
  abandon();
  if (scratch) fs.rmSync(scratch, { recursive: true, force: true });
});
for (const [signal, status] of [
  ["SIGHUP", 129],
  ["SIGINT", 130],
  ["SIGTERM", 143],
])
  process.on(signal, () => process.exit(status));

/** What `run` gives in a box of `suite` for `program`, or the error that ended it. */
const inBox = (suite, program, name, run) =>
  turn(async () => {
    const entry = `${name} (${program})`;
    open.add(entry);
    const box = suite.boxOf(program);
    try {
      return await run(box);
    } catch (error) {
      return { error: String(error.message) };
    } finally {
      await box.end();
      open.delete(entry);
    }
  });

/** Runs cases that return what they expect and what they got. */
const runCases = (suite, cases, program) =>
  Promise.all(
    Object.entries(cases).map(async ([name, run]) => {
      const row = await inBox(suite, program, name, run);
      const [expected, actual] = Array.isArray(row) ? row : ["no error", row.error];
      return { name, expected, actual };
    }),
  );

const only = (cases, faults) => Object.fromEntries(faults.map(([name]) => [name, cases[name]]));

async function main() {
  const rust = path.resolve(process.argv[2] ?? path.join(checkout, "target/debug/mara"));
  if (!fs.existsSync(rust)) throw new Error(`${rust} is missing: run \`dev build\``);
  let temporary = process.env.TMPDIR;
  if (!temporary) {
    temporary = path.join(os.homedir(), ".tmp");
    fs.mkdirSync(temporary, { recursive: true, mode: 0o700 });
  }
  scratch = fs.realpathSync(fs.mkdtempSync(path.join(temporary, "mara-daemon-")));
  const rows = [];
  try {
    // Each in a cache of its own, so that they build side by side.
    const copyOf = (name) => new Copy(path.join(scratch, name), "copy");
    const faulty = ["faulty-fixture", "faulty-mara"].map(copyOf);
    for (const [index, { FAULTS }] of [fixture, mara].entries())
      for (const [, ...edit] of FAULTS) faulty[index].edit(...edit);

    const answers = Object.fromEntries(
      Object.entries(mara.CASES).map(([name, run]) => [
        name,
        inBox(mara, rust, name, async (box) => mara.plain(box, await run(box))),
      ]),
    );
    /** Compares `cases` on `program` with what Rust gave. */
    const compare = (program, cases = mara.CASES) =>
      Promise.all(
        Object.entries(cases).map(async ([name, run]) => {
          const actual = await inBox(mara, program, name, async (box) =>
            mara.plain(box, await run(box)),
          );
          const expected = await answers[name];
          if (expected.error) throw new Error(`Rust, ${name}: ${expected.error}`);
          return { name, expected, actual };
        }),
      );
    const add = (group, found) => {
      for (const { name, expected, actual } of found)
        rows.push({ id: `${group}/${name}`, expected, actual });
    };
    const addFaults = (found) => {
      for (const { name, expected, actual } of found) {
        const caught = same(expected, actual) ? "a passed case" : "a failed case";
        rows.push({ id: `fault/${name}`, expected: "a failed case", actual: caught });
      }
    };
    const groups = [
      async () => {
        const program = await fixture.build(copyOf("fixture"), "--dev");
        add("fixture-debug", await runCases(fixture, fixture.CASES, program));
      },
      async () => {
        const program = await fixture.build(copyOf("fixture-release"), "--release");
        add("fixture-release", await runCases(fixture, fixture.CASES, program));
      },
      async () => {
        const program = await copyOf("debug").build(DEBUG);
        add("debug", await compare(program));
        add("debug", await runCases(mara, mara.PORT_CASES, program));
      },
      async () => {
        const program = await copyOf("release").build(RELEASE);
        // The hook of the idle period is not in it.
        const { "signals, a kill and an idle period end a daemon": _, ...cases } = mara.CASES;
        add("release", await compare(program, cases));
        const alone = { ...mara.PORT_CASES, ...mara.RELEASE_CASES };
        add("release", await runCases(mara, alone, program));
      },
      async () => {
        const copy = copyOf("trap");
        copy.edit(...mara.TRAP);
        add("trap", await runCases(mara, mara.TRAP_CASES, await copy.build(DEBUG)));
      },
      async () => {
        const program = await fixture.build(faulty[0], "--dev");
        addFaults(await runCases(fixture, only(fixture.CASES, fixture.FAULTS), program));
      },
      async () => {
        const program = await faulty[1].build(DEBUG);
        addFaults(await compare(program, only(mara.CASES, mara.FAULTS)));
      },
    ];
    // All of them end before the copies go.
    const finished = await Promise.allSettled(groups.map((group) => group()));
    await Promise.allSettled(Object.values(answers));
    const broken = finished.find(({ status }) => status === "rejected");
    if (broken) throw broken.reason;
  } finally {
    fs.rmSync(scratch, { recursive: true, force: true });
  }
  rows.sort((a, b) => (a.id < b.id ? -1 : 1));
  const text = `[\n${rows.map((entry) => JSON.stringify(entry)).join(",\n")}\n]`;
  fs.mkdirSync(path.dirname(ROWS), { recursive: true });
  fs.writeFileSync(ROWS, `${text}\n`);
  console.log(text);
  const failed = rows.filter(({ expected, actual }) => !same(expected, actual));
  for (const { id, expected, actual } of failed)
    console.error(
      `${id}\n  expected: ${JSON.stringify(expected)}\n  actual:   ${JSON.stringify(actual)}`,
    );
  console.error(`${rows.length - failed.length} of ${rows.length} checks pass; rows in ${ROWS}`);
  process.exitCode = failed.length ? 1 : 0;
}

main().catch((error) => {
  console.error(`daemon: ${error.message}`);
  process.exitCode = 2;
});
