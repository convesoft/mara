// What the benchmarks reference/benchmark.mjs and reference/benchmark-hosts.mjs share: the generated
// projects, the daemon of each build and the order of the runs.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { setTimeout } from "node:timers/promises";
import { item, LEAN_RUST, mid } from "./cases.mjs";
import { command, write } from "./support.mjs";

/** The sizes of 1× and 16× in the performance tests, and the runs of each round. */
export const SIZES = { 200: 5, 3200: 3 };
/** Whole rotations, so that each of `count` builds runs equally often in each position. */
export const rounds = (count) => Math.ceil(4 / count) * count;
/** A goal, six requirements, two decisions and a risk, in one document with one source file. */
const CLUSTER = 10;

/** Writes a valid lean project of `size` items, with its code at grammar level. */
export function generate(root, size) {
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

/** What a case appends to a document between two runs, as another program would. */
export const SAVED = "Another program saved this line.";

/**
 * Waits until the files of `root` have been unchanged for more than 2 s. Until then a daemon reads
 * and hashes them again for each request (docs/engine.mara.md, Project inputs).
 */
export async function settle(root) {
  const entries = fs.readdirSync(root, { recursive: true });
  const newest = Math.max(...entries.map((name) => fs.statSync(path.join(root, name)).ctimeMs));
  await setTimeout(Math.max(0, newest + 2100 - Date.now()));
}

/** The daemons that `withDaemon` has not stopped yet. */
const running = new Set();

/**
 * A new directory outside the checkout, because the path of a daemon's socket must stay short. An
 * interrupt stops the daemons and removes the directory, as the end of a run does.
 */
export function scratchDirectory() {
  const temporary = process.env.TMPDIR || path.join(os.homedir(), ".tmp");
  fs.mkdirSync(temporary, { recursive: true, mode: 0o700 });
  const scratch = fs.realpathSync(fs.mkdtempSync(path.join(temporary, "mara-bench-")));
  for (const [signal, status] of Object.entries({ SIGHUP: 129, SIGINT: 130, SIGTERM: 143 })) {
    process.once(signal, () => {
      // The children first, because one that still calls Mara could start a new daemon.
      endChildren(process.pid);
      for (const { file, root, env } of running)
        spawnSync(file, ["daemon", "stop"], { cwd: root, env, timeout: 10_000 });
      remove(scratch);
      process.exit(status);
    });
  }
  return scratch;
}

/** Kills every process below `parent`, each stopped first, so that it starts no other. */
function endChildren(parent) {
  let children;
  try {
    children = fs.readFileSync(`/proc/${parent}/task/${parent}/children`, "utf8").match(/\d+/g);
  } catch {
    return; // It ended by itself.
  }
  for (const pid of children ?? []) {
    try {
      // A stopped process keeps its children until they are listed.
      process.kill(Number(pid), "SIGSTOP");
      endChildren(pid);
      process.kill(Number(pid), "SIGKILL");
    } catch {
      // It ended by itself.
    }
  }
}

/** Removes `scratch`, also while a process that was just ended still leaves files in it. */
export function remove(scratch) {
  fs.rmSync(scratch, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 });
}

export function median(values) {
  const sorted = values.toSorted((a, b) => a - b);
  return (sorted[(sorted.length - 1) >> 1] + sorted[sorted.length >> 1]) / 2;
}

/** The environment of a run: a home and a daemon of its own for each executable. */
export function environment({ home }, test) {
  const env = { PATH: "/usr/bin:/bin", HOME: home, TMPDIR: home, XDG_RUNTIME_DIR: `${home}/run` };
  return test.warm ? env : { ...env, MARA_NO_DAEMON: "1" };
}

/** Runs `use` while the daemon of `executable` serves the project, and passes its process ID. */
export async function withDaemon(executable, root, use) {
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
  const started = { file: executable.file, root, env };
  running.add(started);
  try {
    return await use((await daemon("start")).pid, daemon);
  } finally {
    await daemon("stop");
    running.delete(started);
  }
}

/** The most memory that the process `pid` has used, in MiB. */
export function peakMemory(pid) {
  const status = fs.readFileSync(`/proc/${pid}/status`, "utf8");
  return Number(status.match(/^VmHWM:\s+(\d+) kB$/m)[1]) / 1024;
}

export function named(argument) {
  const [, name, file] = argument.match(/^([^=]+)=(.+)$/) ?? [];
  assert.ok(name, `expected NAME=PATH, got ${argument}`);
  return [name, file];
}
