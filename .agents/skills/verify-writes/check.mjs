#!/usr/bin/env node
// Checks Writes.tla with TLC, then breaks each rule of the procedure and requires that TLC finds
// the invariant that this breaks. Exits with 0 only when the procedure holds and every break is
// found, 1 when one does not, and 2 on a broken setup.

import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

const TOOLS = {
  url: "https://github.com/tlaplus/tlaplus/releases/download/v1.7.4/tla2tools.jar",
  sha256: "936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88",
};
const STATES = 828;
const RULES = ["Locks", "ChecksAll", "Rechecks", "AddsFirst"];
/** The invariant that must fail without each rule. */
const BREAKS = {
  Locks: "EditsKept",
  ChecksAll: "EarlyChangeRefused",
  Rechecks: "SaveKept",
  AddsFirst: "ItemKept",
};

async function tools() {
  const cache = path.join(
    process.env.XDG_CACHE_HOME || path.join(os.homedir(), ".cache"),
    "mara-reference",
  );
  const file = path.join(cache, `tla2tools-${TOOLS.sha256.slice(0, 16)}.jar`);
  if (!fs.existsSync(file)) {
    const response = await fetch(TOOLS.url);
    if (!response.ok) throw new Error(`${TOOLS.url}: ${response.status}`);
    const jar = Buffer.from(await response.arrayBuffer());
    const found = createHash("sha256").update(jar).digest("hex");
    if (found !== TOOLS.sha256) throw new Error(`${TOOLS.url} has the SHA-256 ${found}`);
    fs.mkdirSync(cache, { recursive: true });
    const partial = `${file}.${process.pid}`;
    fs.writeFileSync(partial, jar);
    fs.renameSync(partial, file);
  }
  return file;
}

/** Runs TLC without the rule `broken`, in a directory of its own, checking only `invariants`. */
function check(jar, scratch, broken, invariants) {
  const directory = path.join(scratch, broken ?? "intact");
  fs.mkdirSync(directory);
  fs.copyFileSync(path.join(import.meta.dirname, "Writes.tla"), path.join(directory, "Writes.tla"));
  const constants = RULES.map((rule) => `  ${rule} = ${rule === broken ? "FALSE" : "TRUE"}`);
  fs.writeFileSync(
    path.join(directory, "Writes.cfg"),
    `SPECIFICATION Spec\nCONSTANTS\n${constants.join("\n")}\nINVARIANTS ${invariants.join(" ")}\n`,
  );
  const options = ["-Xmx512m", "-XX:+UseSerialGC", `-Djava.io.tmpdir=${directory}`, "-cp", jar];
  const child = spawn("java", [...options, "tlc2.TLC", "-workers", "1", "Writes.tla"], {
    cwd: directory,
    timeout: 60_000,
  });
  return new Promise((resolve, reject) => {
    let output = "";
    child.stdout.on("data", (data) => (output += data));
    child.stderr.on("data", (data) => (output += data));
    child.on("error", reject);
    child.on("close", (status) => resolve({ status, output }));
  });
}

const temporary = process.env.TMPDIR || path.join(os.homedir(), ".tmp");
fs.mkdirSync(temporary, { recursive: true, mode: 0o700 });
const scratch = fs.mkdtempSync(path.join(temporary, "mara-writes-"));
try {
  const jar = await tools();
  const all = Object.values(BREAKS);
  const [intact, ...broken] = await Promise.all([
    check(jar, scratch, undefined, all),
    ...RULES.map((rule) => check(jar, scratch, rule, [BREAKS[rule]])),
  ]);
  const states = Number(intact.output.match(/(\d+) distinct states found, 0 states left/)?.[1]);
  if (intact.status !== 0 || states !== STATES) {
    console.log(intact.output);
    console.log(`FAIL the procedure: exit status ${intact.status}, ${states} states, not ${STATES}`);
    process.exitCode = 1;
  } else console.log(`ok   the procedure holds in all ${states} states`);
  for (const [index, { status, output }] of broken.entries()) {
    const rule = RULES[index];
    // TLC exits with 12 when it finds a state that breaks an invariant.
    const found = status === 12 && output.includes(`Invariant ${BREAKS[rule]} is violated`);
    if (!found) {
      console.log(output);
      process.exitCode = 1;
    }
    if (found && process.argv.includes("--traces")) console.log(output);
    console.log(`${found ? "ok  " : "FAIL"} without ${rule}, ${BREAKS[rule]} breaks`);
  }
} catch (error) {
  console.error(`verify-writes: ${error.message}`);
  process.exitCode = 2;
} finally {
  fs.rmSync(scratch, { recursive: true, force: true });
}
