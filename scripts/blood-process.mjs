// What the scripts of the Blood port's evidence share: the environment of its runs, commands that
// must succeed, and the bytes and copies of a source.

import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

export const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

// Tests with host effects read the environment, so nothing else of the caller's reaches a run.
const inherited = [
  "PATH",
  "HOME",
  "USER",
  "TMPDIR",
  "XDG_CACHE_HOME",
  "XDG_CONFIG_HOME",
  "XDG_RUNTIME_DIR",
  "RUSTUP_HOME",
  "BLOOD_CC",
  "BLOOD_PKG_CACHE",
];
export const environment = {
  ...Object.fromEntries(
    inherited.filter((name) => process.env[name]).map((name) => [name, process.env[name]]),
  ),
  LANG: "C.UTF-8",
};

export class Stop extends Error {}
export const stop = (message) => {
  throw new Stop(message);
};
export const sha256 = (bytes) => createHash("sha256").update(bytes).digest("hex");
export const fileHash = (file) => sha256(fs.readFileSync(file));
export const readJson = (file) => JSON.parse(fs.readFileSync(file, "utf8"));

/**
 * The file `name` below `directory`, which a run writes or removes there. Every write of these scripts
 * into a copy of the source goes through here, because a source can hold a link to a file of the user.
 */
export function ownFile(directory, name) {
  const file = path.resolve(directory, name);
  const parent = `${fs.realpathSync(path.dirname(file))}${path.sep}`;
  const isLink = fs.lstatSync(file, { throwIfNoEntry: false })?.isSymbolicLink() ?? false;
  if (isLink || !parent.startsWith(`${fs.realpathSync(directory)}${path.sep}`)) {
    stop(`no evidence: ${file} is a link or outside ${directory}`);
  }
  return file;
}

/** Runs a command to its end. Its standard output is the result, and other output is shown. */
export async function run(command, args, { cwd = root, env = {}, statuses = [0] } = {}) {
  const child = spawn(command, args, {
    cwd,
    env: { ...environment, ...env },
    stdio: ["ignore", "pipe", "inherit"],
  });
  const output = [];
  child.stdout.on("data", (chunk) => output.push(chunk));
  const { status, signal } = await new Promise((resolve, reject) => {
    child.on("error", (error) => reject(new Stop(`cannot run ${command}: ${error.message}`)));
    child.on("close", (status, signal) => resolve({ status, signal }));
  });
  const stdout = Buffer.concat(output).toString();
  if (statuses !== null && !statuses.includes(status)) {
    if (stdout !== "") process.stderr.write(stdout.slice(0, 4000));
    stop(`${path.basename(command)} ${args.join(" ")} ended with ${signal ?? status}`);
  }
  return { status, stdout };
}

export const git = async (cwd, args, env = {}) => (await run("git", args, { cwd, env })).stdout;

/** The commit of a checkout and the tree of its files as they are now. */
export async function sourceOf(checkout, scratch) {
  const index = { GIT_INDEX_FILE: path.join(scratch, "index") };
  await git(checkout, ["read-tree", "HEAD"], index);
  await git(checkout, ["add", "--all"], index);
  const tree = (await git(checkout, ["write-tree"], index)).trim();
  const [commit, committed] = (await git(checkout, ["rev-parse", "HEAD", "HEAD^{tree}"])).split(
    "\n",
  );
  return { commit, tree, clean: tree === committed };
}

/** A new copy of the source, which holds no ignored file and no output of an earlier run. */
export async function copyOf(source, directory) {
  await git(root, ["clone", "--quiet", "--shared", "--no-checkout", root, directory]);
  await git(directory, ["update-ref", "--no-deref", "HEAD", source.commit]);
  await git(directory, ["read-tree", "-u", "--reset", source.tree]);
  return directory;
}
