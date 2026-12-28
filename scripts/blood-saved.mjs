// The saved evidence of scripts/blood-evidence.mjs, target/blood-evidence/: which run it is of, and how
// the next run ends and replaces it without touching a file of the caller.
//
// Each run marks its start with an empty directory of its own in target/blood-evidence.runs/ and
// removes those of the runs before it. Saved evidence names its run and is valid only while that
// marker is the only one. So a run that starts ends all earlier evidence, an earlier run that ends
// later saves nothing, and a run that was killed leaves nothing for the next one to repair.

import { spawn } from "node:child_process";
import { randomUUID } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { environment, readJson, root, run, stop } from "./blood-process.mjs";

export const savedDirectory = path.join(root, "target", "blood-evidence");
const markers = `${savedDirectory}.runs`;
const isMarker = (name) => /^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$/.test(name);
const attempt = randomUUID();
// In the evidence, and not in run.json, whose label is the same for equal runs.
const attemptFile = "attempt";

const nameOf = (file) => path.relative(root, file);
/** What is at `file` itself, also if that is a link, or undefined. */
const statOf = (file) => fs.lstatSync(file, { throwIfNoEntry: false });

/** Whether the run `id` is the last one that started. */
const isLast = (id) =>
  isMarker(id) &&
  statOf(markers)?.isDirectory() === true &&
  fs.readdirSync(markers).filter(isMarker).join() === id;

/**
 * Runs `action`, which has to be short, while no other run is in one. The lock is the kernel's, on
 * the directory of the markers. It ends with this process, however that ends.
 */
async function exclusively(action) {
  const args = ["--timeout", "60", markers, "sh", "-c", "echo; exec cat"];
  const holder = spawn("flock", args, { env: environment, stdio: ["pipe", "pipe", "inherit"] });
  const closed = new Promise((resolve) => holder.on("close", resolve));
  const isHeld = await new Promise((resolve, reject) => {
    holder.on("error", reject);
    holder.stdout.once("data", () => resolve(true));
    holder.on("close", () => resolve(false));
  }).catch((error) => stop(`cannot run flock: ${error.message}`));
  if (!isHeld) stop(`cannot lock ${nameOf(markers)}`);
  try {
    return action();
  } finally {
    holder.stdin.end();
    await closed;
  }
}

function requireLast() {
  if (!isLast(attempt)) stop("no evidence: a later run started, so this one saves nothing");
}

/**
 * Whether `file` is gone without the directory `saved`, which lies on its path or on that of a link
 * to it. Follows each link by itself, because the real path of the file does not name them.
 */
function needsSaved(file, saved) {
  const identity = (name) => {
    const { dev, ino } = fs.statSync(name, { bigint: true });
    return `${dev} ${ino}`;
  };
  const place = path.join(fs.realpathSync(path.dirname(saved)), path.basename(saved));
  const target = identity(saved);
  const rest = path.resolve(file).split(path.sep).filter(Boolean);
  let current = path.sep;
  let links = 0;
  while (rest.length > 0) {
    const next = path.join(current, rest.shift());
    if (next === place) return true;
    if (fs.lstatSync(next).isSymbolicLink()) {
      if ((links += 1) > 40) stop(`${file} has too many links`);
      const link = fs.readlinkSync(next);
      if (path.isAbsolute(link)) current = path.sep;
      rest.unshift(...link.split(path.sep).filter(Boolean));
    } else {
      // Also by another name, such as that of a mount.
      if (identity(next) === target) return true;
      current = next;
    }
  }
  return false;
}

/** The run that saved the evidence, or undefined if its file does not name one. */
function savedAttempt() {
  const file = path.join(savedDirectory, attemptFile);
  if (!statOf(file)?.isFile()) return undefined;
  const id = fs.readFileSync(file, "utf8");
  return isMarker(id) ? id : undefined;
}

/** Whether this command made the saved directory, by a run of any time and result. */
function isOwn() {
  const file = path.join(savedDirectory, "run.json");
  if (!statOf(savedDirectory).isDirectory() || savedAttempt() === undefined) return false;
  if (!statOf(file)?.isFile()) return false;
  try {
    const evidence = readJson(file);
    return (
      evidence.format_version === 1 &&
      /^[0-9a-f]{40,64}(\+tree\.[0-9a-f]{40,64})?\+blood\.[0-9a-f]{24}$/.test(evidence.label) &&
      Array.isArray(evidence.parts)
    );
  } catch {
    // Not JSON, or `null`, so not written here.
    return false;
  }
}

/** Removes the saved evidence, unless one of the `given` files needs it or it is no evidence. */
function removeSaved(given) {
  if (statOf(savedDirectory) === undefined) return;
  if (!isOwn()) {
    stop(`${nameOf(savedDirectory)} is no evidence of an earlier run: move it away`);
  }
  const lost = given.find((file) => needsSaved(file, savedDirectory));
  if (lost !== undefined) {
    stop(`${lost} needs ${nameOf(savedDirectory)}, which a run replaces: name a copy`);
  }
  // Away in one step: a part of it that a killed run left here would be no evidence to replace.
  const old = `${savedDirectory}.${attempt}.old`;
  fs.renameSync(savedDirectory, old);
  fs.rmSync(old, { recursive: true, force: true });
}

/** Removes the evidence of an earlier run, unless a later run started or a `given` file needs it. */
export const discardSaved = (given) =>
  exclusively(() => {
    requireLast();
    removeSaved(given);
  });

/** Starts a run, which ends all earlier evidence and leaves its files. */
export async function startAttempt() {
  fs.mkdirSync(path.dirname(markers), { recursive: true });
  try {
    fs.mkdirSync(markers);
  } catch (error) {
    if (error.code !== "EEXIST") throw error;
    // Evidence without its marker is not valid either.
    if (!statOf(markers).isDirectory()) stop(`${nameOf(markers)} is no directory: move it away`);
  }
  await exclusively(() => {
    // First its own, so that the earlier evidence has ended wherever this stops.
    fs.mkdirSync(path.join(markers, attempt));
    for (const name of fs.readdirSync(markers)) {
      // Removes only empty directories, and fails for anything else.
      if (isMarker(name) && name !== attempt) fs.rmdirSync(path.join(markers, name));
    }
  });
}

/** Stops if `directory` is the saved evidence and not that of the last run that started. */
export function requireValid(directory) {
  if (!fs.existsSync(savedDirectory)) return;
  if (fs.realpathSync(directory) !== fs.realpathSync(savedDirectory)) return;
  if (!isLast(savedAttempt())) {
    stop("no evidence: a later run started and saved none, so this is not of the last run");
  }
}

/** Makes a copy of `directory` the saved evidence, unless a later run started. */
export async function saveEvidence(directory, given) {
  fs.writeFileSync(path.join(directory, attemptFile), attempt);
  // The scratch directory can be on another file system, so an interrupted copy must not look
  // complete.
  const partial = `${savedDirectory}.${attempt}`;
  try {
    await run("cp", ["-a", "--reflink=auto", directory, partial]);
    await exclusively(() => {
      requireLast();
      removeSaved(given);
      fs.renameSync(partial, savedDirectory);
    });
  } finally {
    fs.rmSync(partial, { recursive: true, force: true });
  }
}
