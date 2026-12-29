// Disposable copies of the Blood workspace, runs of Blood in them, what Rust prints without its one
// operation that the port lacks, and the report of the checks, for the scripts that check the port.

import { execFile } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { copyWorkspace, inputsOf } from "./blood-workspace.mjs";
import { checkout } from "./support.mjs";

const DEADLINE = 300_000;

/** What scripts/blood generates from the texts of the Rust program. */
export const RESOURCES = "blood/mara/resources.blood";

/** Builds the programs of `dev blood build` and `dev blood release` beside a copy's blood/. */
export const DEBUG = ["program", "debug", "-o", "../debug-mara"];
export const RELEASE = ["program", "release", "-o", "../release-mara"];

/** Runs `file` to its end, whatever its status, with `input` on stdin. */
export function run(file, args, options, input) {
  return new Promise((resolve, reject) => {
    const settings = { timeout: DEADLINE, maxBuffer: 2 ** 28, ...options };
    const child = execFile(file, args, settings, (error, stdout, stderr) => {
      if (error && typeof error.code !== "number") reject(error);
      else resolve({ status: error?.code ?? 0, stdout, stderr });
    });
    child.stdin.end(input);
  });
}

/**
 * The `count` answers in the output of `program`, as Latin-1 text, each of which ends with `end`. An output
 * that was cut, or holds another number of answers, says nothing about the records, so it is an error and
 * never a difference.
 */
export function answersOf(program, bytes, end, count) {
  const answers = bytes.toString("latin1").split(end);
  if (answers.pop() !== "") throw new Error(`${program} ends within an answer`);
  if (answers.length !== count)
    throw new Error(`${program} gives ${answers.length} answers to ${count} records`);
  return answers;
}

/** The control of `answersOf`: only the output `whole`, with its `count` answers, is taken. */
export function checkFraming(copy, whole, end, count) {
  const more = (text) => Buffer.concat([whole, Buffer.from(text, "latin1")]);
  const first = whole.indexOf(end, 0, "latin1") + 1;
  const outputs = {
    whole,
    "one more": more(`x${end}`),
    "a started one more": more("x"),
    "the last without its end": whole.subarray(0, -1),
    "one fewer": whole.subarray(first),
    "only the first": whole.subarray(0, first),
    none: Buffer.alloc(0),
  };
  const taken = Object.entries(outputs).filter(([, bytes]) => {
    try {
      return answersOf("the control", bytes, end, count).length === count;
    } catch {
      return false;
    }
  });
  copy.row(
    "control/framing",
    ["whole"],
    taken.map(([name]) => name),
  );
}

/** The operation that stays in Rust (ADR-PORT-CONVERSION). */
export const RUST_ONLY = "project convert";

/** `text` of Rust without `part`, which it must hold once. */
export function without(text, part) {
  const parts = text.split(part);
  if (parts.length !== 2)
    throw new Error(`Rust has ${JSON.stringify(part)} ${parts.length - 1} times in: ${text}`);
  return parts.join("");
}

/** What the port must print as its usage, from the `usage` of Rust. */
export const usageOfPort = (usage) => without(usage, `  mara ${RUST_ONLY} [--status <status>]\n`);

/** A copy of the inputs of the Blood workspace in a checkout, by default this one. */
export class Copy {
  constructor(scratch, name, from = checkout) {
    this.root = path.join(scratch, name);
    this.scratch = scratch;
    this.rows = [];
    // A cache of its own, so that no store or verdict of this checkout is used.
    this.env = { ...process.env, XDG_CACHE_HOME: path.join(scratch, "cache") };
    // Blood keeps its packages below that directory too. Those are checked by their hash.
    this.env.BLOOD_PKG_CACHE ??= path.join(
      process.env.XDG_CACHE_HOME || path.join(os.homedir(), ".cache"),
      "blood/v1/pkgs",
    );
    copyWorkspace(from, this.root);
  }

  /** Records a check and explains a mismatch. */
  row(id, expected, actual) {
    this.rows.push({ id, expected, actual });
    if (JSON.stringify(expected) !== JSON.stringify(actual))
      console.error(
        `${id}\n  expected: ${JSON.stringify(expected)}\n  actual:   ${JSON.stringify(actual)}`,
      );
  }

  file(name) {
    return path.join(this.root, name);
  }

  blood(args, env = {}) {
    return run(this.file("scripts/blood"), args, {
      cwd: this.root,
      env: { ...this.env, ...env },
    });
  }

  /** The report of `blood test` on `targets`, or on the whole workspace, and its exit status. */
  async test(targets = [], env = {}) {
    const { status, stdout, stderr } = await this.blood(["--json", "test", ...targets], env);
    try {
      return { ...JSON.parse(stdout), status };
    } catch {
      throw new Error(`scripts/blood --json test printed no JSON: ${stdout}${stderr}`);
    }
  }

  async build(args, env) {
    const { status, stdout, stderr } = await this.blood(args, env);
    if (status !== 0) throw new Error(`scripts/blood ${args.join(" ")}: ${stdout}${stderr}`);
    return this.file(args.at(-1).replace("../", ""));
  }

  /** A name for code of a check, which no path and no text of the workspace holds yet. */
  fresh() {
    const files = inputsOf(this.root);
    const held = files.map((file) => `${file}\n${fs.readFileSync(this.file(file), "utf8")}`);
    for (let index = 0; ; index += 1) {
      const name = `verify_probe_${index}`;
      if (!held.some((text) => text.includes(name))) return name;
    }
  }

  /** Writes a file that the workspace does not have. */
  add(name, text) {
    fs.writeFileSync(this.file(name), text, { flag: "wx" });
  }

  /** Replaces the only occurrence of `from`, and returns a function that takes it back. */
  edit(name, from, to) {
    const before = fs.readFileSync(this.file(name), "utf8");
    if (before.split(from).length !== 2)
      throw new Error(`${name} does not hold ${JSON.stringify(from)} once`);
    fs.writeFileSync(
      this.file(name),
      before.replace(from, () => to),
    );
    return () => fs.writeFileSync(this.file(name), before);
  }
}

/** Whether a run refused with `message` on stderr. */
export const refusal = ({ status, stdout, stderr }, message) => ({
  refused: status !== 0,
  says: (stdout + stderr).includes(message),
});
export const REFUSED = { refused: true, says: true };

/**
 * Runs `groups` side by side, each with a copy and a cache of its own. Prints their rows as one JSON
 * array, writes it to target/verify/`name`.json, and sets the exit status: 1 when a check fails, and
 * 2 when one cannot answer.
 */
export async function verify(name, groups) {
  try {
    const file = path.join(checkout, `target/verify/${name}.json`);
    const rows = await rowsOf(name, groups);
    const text = `[\n${rows.map((entry) => JSON.stringify(entry)).join(",\n")}\n]`;
    fs.mkdirSync(path.dirname(file), { recursive: true });
    fs.writeFileSync(file, `${text}\n`);
    console.log(text);
    const failed = rows.filter(
      ({ expected, actual }) => JSON.stringify(expected) !== JSON.stringify(actual),
    ).length;
    console.error(`${rows.length - failed} of ${rows.length} checks pass; rows in ${file}`);
    if (failed) process.exitCode = 1;
  } catch (error) {
    console.error(`${name}: ${error.message}`);
    process.exitCode = 2;
  }
}

async function rowsOf(name, groups) {
  let temporary = process.env.TMPDIR;
  if (!temporary) {
    temporary = path.join(os.homedir(), ".tmp");
    fs.mkdirSync(temporary, { recursive: true, mode: 0o700 });
  }
  const scratch = fs.realpathSync(fs.mkdtempSync(path.join(temporary, `mara-${name}-`)));
  try {
    // All of them end before the copies go.
    const finished = await Promise.allSettled(
      groups.map(async (check) => {
        const copy = new Copy(path.join(scratch, check.name), "first");
        await check(copy);
        return copy.rows;
      }),
    );
    const broken = finished.find(({ status }) => status === "rejected");
    if (broken) throw broken.reason;
    return finished.flatMap(({ value }) => value);
  } finally {
    fs.rmSync(scratch, { recursive: true, force: true });
  }
}
