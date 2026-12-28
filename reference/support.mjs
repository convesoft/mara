// What reference/cli.mjs and reference/benchmark.mjs share: projects, runs of an executable, and
// what may differ between two correct answers.

import { execFile, execFileSync, spawn } from "node:child_process";
import fs from "node:fs";
import path from "node:path";

const DEADLINE = 120_000;
export const checkout = path.resolve(import.meta.dirname, "..");
export const git = (...args) => execFileSync("git", args, { cwd: checkout, maxBuffer: 2 ** 28 });

/** The project for which the test runners printed the reports among the fixtures. */
const PRINTED_FOR = "/workspace";

/** Writes `files` below `root`. A report then names the sources of this project. */
export function write(root, files) {
  for (const [name, content] of Object.entries(files)) {
    const file = path.join(root, name);
    fs.mkdirSync(path.dirname(file), { recursive: true });
    if (typeof content.link === "string") fs.symlinkSync(content.link, file);
    else {
      const bytes = Buffer.from(content.bytes ?? content);
      const moved = bytes.includes(PRINTED_FOR);
      fs.writeFileSync(file, moved ? bytes.toString("utf8").replaceAll(PRINTED_FOR, root) : bytes);
    }
    if (content.mode) fs.chmodSync(file, content.mode);
  }
}

/** `root` and every file and directory below it: its mode and its bytes, as text or as hex. */
export function snapshot(root) {
  const files = {};
  const visit = (directory) => {
    for (const name of fs.readdirSync(directory).sort()) {
      const file = path.join(directory, name);
      const stat = fs.lstatSync(file);
      const key = path.relative(root, file);
      const mode = (stat.mode & 0o7777).toString(8);
      if (stat.isSymbolicLink()) files[key] = `link to ${fs.readlinkSync(file)}`;
      else if (stat.isDirectory()) {
        files[`${key}/`] = mode;
        visit(file);
      } else {
        const bytes = fs.readFileSync(file);
        const text = bytes.toString("utf8");
        files[key] = [
          mode,
          Buffer.from(text).equals(bytes) ? text : { hex: bytes.toString("hex") },
        ];
      }
    }
  };
  files["./"] = (fs.statSync(root).mode & 0o7777).toString(8);
  visit(root);
  return files;
}

/** What `after` holds otherwise than `before`, with `null` for what is gone. */
export function changes(before, after) {
  const differs = (name) => JSON.stringify(before[name]) !== JSON.stringify(after[name]);
  const names = Object.keys({ ...before, ...after }).filter(differs);
  return Object.fromEntries(names.map((name) => [name, after[name] ?? null]));
}

const MID = /\b0[0-7][0-9A-HJKMNP-TV-Z]{24}\b/g;
const HASH = /\b[0-9a-f]{64}\b/g;

/**
 * Replaces what may differ between two correct runs: the directory and each new MID, by the order in
 * which they first occur. A MID that the case supplies stays. A hash stays too, unless a new MID
 * exists that it can cover.
 */
export function normalize(text, root, supplied) {
  const generated = new Map();
  const known = new Set(supplied.match(MID));
  const out = text.replaceAll(root, "<root>").replace(MID, (mid) => {
    if (known.has(mid)) return mid;
    if (!generated.has(mid)) generated.set(mid, `<new MID ${generated.size + 1}>`);
    return generated.get(mid);
  });
  return generated.size ? out.replace(HASH, "<hash>") : out;
}

export function command(file, cwd, args, env) {
  return new Promise((resolve, reject) => {
    const child = execFile(
      file,
      args,
      { cwd, env, timeout: DEADLINE, maxBuffer: 2 ** 28 },
      (error, stdout, stderr) => {
        if (error && typeof error.code !== "number") reject(error);
        else resolve({ args, status: error?.code ?? 0, stdout, stderr });
      },
    );
    child.stdin.end();
  });
}

/** `value` with the keys of every object in order. */
function sorted(value) {
  if (Array.isArray(value)) return value.map(sorted);
  if (value === null || typeof value !== "object") return value;
  return Object.fromEntries(
    Object.keys(value)
      .sort()
      .map((key) => [key, sorted(value[key])]),
  );
}

/** One MCP session. Each request waits for the answer to the one before it. */
export async function session(file, cwd, messages, env) {
  const child = spawn(file, ["mcp"], { cwd, env, stdio: ["pipe", "pipe", "pipe"] });
  const timer = setTimeout(() => child.kill("SIGKILL"), DEADLINE);
  let output = "";
  let stderr = "";
  let wake = () => {};
  let ended = false;
  child.stdout.setEncoding("utf8").on("data", (data) => ((output += data), wake()));
  child.stderr.setEncoding("utf8").on("data", (data) => (stderr += data));
  child.stdin.on("error", () => {});
  const closed = new Promise((resolve, reject) => {
    child.on("error", reject);
    child.on("close", (code, signal) => ((ended = true), wake(), resolve(code ?? signal)));
  });
  const lines = () => output.split("\n").slice(0, -1);
  let expected = 0;
  let id = 0;
  for (const message of messages) {
    if (typeof message === "string") child.stdin.write(`${message}\n`);
    else {
      const request = message.notification ? {} : { id: ++id };
      const { notification: _, ...body } = message;
      child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", ...request, ...body })}\n`);
      if (message.notification) continue;
    }
    expected += 1;
    while (lines().length < expected && !ended) await new Promise((resolve) => (wake = resolve));
    if (ended) break;
  }
  child.stdin.end();
  const status = await closed;
  clearTimeout(timer);
  if (status === "SIGKILL") throw new Error(`${file} mcp: no answer in ${DEADLINE} ms`);
  // The order of the keys of a message means nothing. Inside a text block it stays as printed.
  const rest = output.slice(output.lastIndexOf("\n") + 1);
  return { mcp: lines().map((line) => sorted(JSON.parse(line))), rest, status, stderr };
}

/**
 * Puts the grammars that `config` pins into the cache of each home, from `fixtures` and the history
 * of this repository. Returns their number.
 */
export function cacheGrammars(config, fixtures, homes) {
  const pins =
    /\[code\.languages\.(\w+)\][^[]*(?:\[[^\]]*\][^[]*?)*?grammar = \{ version = "([^"]+)", checksum = "blake3:(\w+)" \}\ntests = \{ commit = "(\w+)", checksum = "blake3:(\w+)" \}/g;
  let count = 0;
  for (const [, language, version, grammar, commit, tests] of config.matchAll(pins)) {
    const fixture = path.join(fixtures, language);
    const files = {
      [`grammars/${language}/${version}/${grammar}/grammar.wasm`]: fs.readFileSync(
        path.join(fixture, `tree-sitter-${language}.wasm`),
      ),
      [`grammars/${language}/${version}/${grammar}/tags.scm`]: fs.readFileSync(
        path.join(fixture, "tags.scm"),
      ),
      [`tests/${language}/${commit}/${tests}/tests.scm`]: git(
        "show",
        `${commit}:queries/${language}/tests.scm`,
      ),
    };
    for (const home of homes) write(path.join(home, ".cache/mara"), files);
    count += 1;
  }
  return count;
}
