// The setup of the Node and browser cases: the fixtures and CLI direct mode on copies of them, the
// loopback page server, Playwright's Chromium with a new profile in the test's directory, and a
// page that holds a browser workspace. `hosts/node.rs` starts each module with the environment
// that `env` reads.

import { execFileSync, spawnSync } from "node:child_process";
import {
  cpSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  rmSync,
  rmdirSync,
  writeFileSync,
} from "node:fs";
import { createServer } from "node:http";
import type { ServerResponse } from "node:http";
import type { AddressInfo } from "node:net";
import { dirname, extname, join, relative, sep } from "node:path";
import type { Browser } from "playwright";
import { afterAll, beforeAll } from "vitest";

import { browserFiles } from "../../../../../../packages/mara-npm/scripts/packages.mjs";
import { launchBrowser } from "./browser.mts";

export { launchBrowser };

/** JSON that a host answered, whose shape the assertions check. */
export type Json = any;

/** The arguments of an operation, or what a case passes in their place. */
export type Arguments = Record<string, Json>;

/** A project's files by path. */
export type Files = Map<string, Buffer>;

/** One file of a change set, with its contents in base64. */
export interface Change {
  path: string;
  base: string | null;
  contents: string | null;
}

/** What a call returned: `result`, or `error` with the reply. */
export type Answer = Json;

/** The work of a call that ran nothing: every counter 0. */
export const NO_WORK = {
  format_version: 1,
  file_reads: 0,
  hashes: 0,
  parses: 0,
  snapshot_builds: 0,
  code_scans: 0,
  subprocess_spawns: 0,
  check_steps: 0,
  program_runs: 0,
};

declare global {
  interface Window {
    harness: Record<string, (...args: Json[]) => Json>;
    harnessError?: string;
  }
}

/** A variable that `hosts/node.rs` sets. */
export function env(name: string): string {
  const value = process.env[name];
  if (!value) {
    throw new Error(`${name} is not set: run these modules through \`cargo test --test hosts\``);
  }
  return value;
}

export const testDir = env("MARA_HOSTS_DIR");

/**
 * `LLVM_PROFILE_FILE` where it is set: cargo-affected names the file for this test's coverage, and
 * without it an instrumented `mara` writes a profile into the directory it runs in.
 */
export const profile: NodeJS.ProcessEnv = process.env.LLVM_PROFILE_FILE
  ? { LLVM_PROFILE_FILE: process.env.LLVM_PROFILE_FILE }
  : {};
const fixturesDir = env("MARA_HOSTS_FIXTURES");
const maraBin = env("MARA_BIN");
const packageDir = env("MARA_BROWSER_PACKAGE");

/** The files below `root` but `.git`, by path relative to it with `/` between parts. */
export function filesOf(root: string): Files {
  const files: Files = new Map();
  const walk = (directory: string) => {
    for (const entry of readdirSync(directory, { withFileTypes: true })) {
      const path = join(directory, entry.name);
      if (entry.name === ".git") {
        continue;
      }
      if (entry.isDirectory()) {
        walk(path);
      } else {
        files.set(relative(root, path).split(sep).join("/"), readFileSync(path));
      }
    }
  };
  walk(root);
  return new Map([...files].sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0)));
}

/**
 * Removes the file at `path`, relative to `root`, with each directory below `root` that it leaves
 * empty, as in a Git checkout.
 */
export function removeFile(root: string, path: string) {
  rmSync(join(root, path));
  for (let directory = dirname(path); directory !== "."; directory = dirname(directory)) {
    if (readdirSync(join(root, directory)).length > 0) {
      break;
    }
    rmdirSync(join(root, directory));
  }
}

/** The fixture `name`: its root, its files but `.git`, and their BLAKE3 hashes, if it has them. */
export function fixture(name: string) {
  const root = join(fixturesDir, name);
  const sidecar = join(fixturesDir, `${name}.hashes.json`);
  let hashes: Record<string, string> = {};
  try {
    hashes = JSON.parse(readFileSync(sidecar, "utf8"));
  } catch (error) {
    // A fixture without hashes has no such file.
    if ((error as NodeJS.ErrnoException).code !== "ENOENT") {
      throw new Error(`cannot read the hashes ${sidecar}: ${error}`);
    }
  }
  return { root, files: filesOf(root), hashes };
}

/** A copy of `root`, `.git` included, in the test's directory, for CLI direct mode. */
export function copy(root: string) {
  const parent = join(testDir, "copies");
  mkdirSync(parent, { recursive: true });
  const target = mkdtempSync(join(parent, "project-"));
  cpSync(root, target, { recursive: true });
  return target;
}

/** The positional arguments of each document operation, in order, by MCP tool name. */
const POSITIONAL: Record<string, string[]> = {
  item_validate: ["id-or-mid"],
  search: ["query"],
  get: ["node"],
  relation_list: ["node"],
  schema_get: ["name"],
  item_move: ["id-or-mid", "path"],
  item_rename: ["id-or-mid", "new-id"],
  item_create: ["type", "path"],
  item_update: ["item"],
  item_delete: ["item"],
  relation_add: ["source", "relation", "target"],
  relation_remove: ["source", "relation", "target"],
  query_execute: ["name"],
  query_view: ["name"],
  query_gate: ["name"],
  query_report: ["name"],
};

let inputFiles = 0;

/**
 * The CLI's `--input` arguments for the `input` object of a `query` tool call: a string value
 * inline, rows as a JSON file of the test's directory, outside every project.
 */
function inputArguments(input: Arguments) {
  const out: string[] = [];
  for (const [name, value] of Object.entries(input)) {
    if (typeof value === "string") {
      out.push("--input", `${name}=${value}`);
      continue;
    }
    const directory = join(testDir, "inputs");
    mkdirSync(directory, { recursive: true });
    const file = join(directory, `${inputFiles++}.json`);
    writeFileSync(file, JSON.stringify(value));
    out.push("--input", `${name}=@${file}`);
  }
  return out;
}

/** The CLI's arguments for the MCP tool call `name` with `args`. */
function cliArguments(name: string, args: Arguments) {
  const positional = POSITIONAL[name] ?? [];
  const out = [...name.split("_"), ...positional.map((argument) => String(args[argument]))];
  for (const [option, value] of Object.entries(args)) {
    if (positional.includes(option) || value === null || value === undefined) {
      continue;
    }
    if (option === "input" && typeof value === "object" && !Array.isArray(value)) {
      out.push(...inputArguments(value));
      continue;
    }
    for (const one of Array.isArray(value) ? value : [value]) {
      out.push(`--${option}`, String(one));
    }
  }
  return out;
}

/**
 * Runs the MCP tool call `name` with `args` as `mara --no-daemon --format json` in `root`, with
 * an environment of the test's own: `HOME`, so a per-user grammar cache that is empty, and the
 * runtime directory, so any daemon would name the test's directory. Returns the printed object
 * and the exit status.
 */
export function cli(root: string, name: string, args: Arguments = {}): { status: number; json: Json } {
  const home = join(testDir, "home");
  const runtime = join(testDir, "run");
  mkdirSync(home, { recursive: true });
  mkdirSync(runtime, { recursive: true, mode: 0o700 });
  const argv = ["--no-daemon", "--format", "json", ...cliArguments(name, args)];
  let stdout: string;
  let status = 0;
  try {
    stdout = execFileSync(maraBin, argv, {
      cwd: root,
      env: { ...profile, MARA_NO_DAEMON: "1", HOME: home, XDG_RUNTIME_DIR: runtime },
      encoding: "utf8",
    });
  } catch (caught) {
    const error = caught as { status?: number; stdout: string };
    if (typeof error.status !== "number") {
      throw caught;
    }
    stdout = error.stdout;
    status = error.status;
  }
  return { status, json: JSON.parse(stdout) };
}

/**
 * The stats line of the MCP tool call `name` with `args` run as `mara --no-daemon --debug-stats`
 * in `root`, in the environment of [`cli`].
 */
export function cliStats(root: string, name: string, args: Arguments = {}): Json {
  const argv = ["--no-daemon", "--debug-stats", "--format", "json", ...cliArguments(name, args)];
  const ran = spawnSync(maraBin, argv, {
    cwd: root,
    env: { ...profile, MARA_NO_DAEMON: "1", HOME: join(testDir, "home"), XDG_RUNTIME_DIR: join(testDir, "run") },
    encoding: "utf8",
  });
  const line = ran.stderr.trim().split("\n").at(-1);
  return JSON.parse(line ?? "");
}

/** A MID as the engine's `is_mid` reads it: 26 characters of Crockford's Base32, at most `7` first. */
const MID = "[0-7][0-9A-HJKMNP-TV-Z]{25}";
const ANCHOR = new RegExp(`^<a id="(${MID})"></a>$`);
const LEGACY_MID = new RegExp(`^:mid:\\s*(${MID})$`);

/** The MID of each anchor line, by `<path>:<line>`. */
function anchors(files: Files) {
  const out = new Map<string, string>();
  for (const [path, bytes] of files) {
    const lines = bytes.toString("utf8").split("\n");
    lines.forEach((line, index) => {
      const mid = ANCHOR.exec(line.trim())?.[1];
      if (mid) {
        out.set(`${path}:${index + 1}`, mid);
      }
    });
  }
  return out;
}

/**
 * The MIDs that a run on the files `before` generated, each paired with the one that the run which
 * left `expected` generated at the same path and line: a map from each of `files`' new MIDs to
 * `expected`'s. Both runs must have generated MIDs at the same places. A MID that `before` holds,
 * in an anchor or in the `:mid:` line of a 0.3.0 item, was not generated and has no pair.
 */
export function pairMids(before: Files, expected: Files, files: Files) {
  const legacy = [...before.values()]
    .flatMap((bytes) => bytes.toString("utf8").split("\n"))
    .flatMap((line) => LEGACY_MID.exec(line.trim())?.[1] ?? []);
  const known = new Set([...anchors(before).values(), ...legacy]);
  const generated = (of: Files) => new Map([...anchors(of)].filter(([, mid]) => !known.has(mid)));
  const [theirs, ours] = [generated(expected), generated(files)];
  const places = (map: Map<string, string>) => [...map.keys()].sort().join(", ");
  if (places(theirs) !== places(ours)) {
    throw new Error(`MIDs generated at other places: ${places(ours)} against ${places(theirs)}`);
  }
  const pairs = new Map<string, string>();
  for (const [place, mid] of ours) {
    pairs.set(mid, theirs.get(place)!);
  }
  return pairs;
}

/** `text` with each MID that `pairs` holds replaced by its pair. */
export function replaceMids(text: string, pairs: Map<string, string>) {
  let out = text;
  for (const [mid, paired] of pairs) {
    out = out.split(mid).join(paired);
  }
  return out;
}

/** `value` without the `revision` of each object that holds one of `mids`. */
export function withoutGeneratedRevisions(value: Json, mids: Set<string>): Json {
  if (Array.isArray(value)) {
    return value.map((element) => withoutGeneratedRevisions(element, mids));
  }
  if (value && typeof value === "object") {
    const generated = Object.values(value as Record<string, string>).some((member) => mids.has(member));
    return Object.fromEntries(
      Object.entries(value)
        .filter(([key]) => !(generated && key === "revision"))
        .map(([key, member]) => [key, withoutGeneratedRevisions(member, mids)]),
    );
  }
  return value;
}

/** The files `supplied` with the change set `changes` applied. */
export function applied(supplied: Files, changes: Change[]): Files {
  const files = new Map(supplied);
  for (const { path, contents } of changes) {
    if (contents === null) {
      files.delete(path);
    } else {
      files.set(path, Buffer.from(contents, "base64"));
    }
  }
  return new Map([...files].sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0)));
}

/** The change set that turns `before` into `after`, with `hashes` of `before`'s files. */
export function changeSet(before: Files, after: Files, hashes: Record<string, string>): Change[] {
  const paths = [...new Set([...before.keys(), ...after.keys()])].sort();
  return paths
    .filter((path) => !(before.has(path) && after.has(path) && before.get(path)!.equals(after.get(path)!)))
    .map((path) => ({
      path,
      base: before.has(path) ? hashes[path] : null,
      contents: after.has(path) ? after.get(path)!.toString("base64") : null,
    }));
}

const TYPES: Record<string, string> = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".ts": "text/plain; charset=utf-8",
  ".wasm": "application/wasm",
};

/**
 * The files of `@convesoft/mara/browser`, which `packages/mara-npm/scripts/packages.mjs` lists by
 * their packed paths under `browser/`: the sources in the package's folder, and the modules and the
 * operations' types that `mara-browser:build` copies there.
 */
const SOUFFLE_MODULE = ["souffle.js", "souffle.wasm"];
const packageFiles = Object.keys(browserFiles).map((file) => file.slice("browser/".length));

/**
 * Checks that the package holds Soufflé's module, which every case that runs a program needs;
 * without it each evaluation would be a fault.
 */
export function requireSouffle() {
  for (const name of SOUFFLE_MODULE) {
    if (!existsSync(join(packageDir, name))) {
      throw new Error(
        `the browser package has no ${name} of Soufflé's module: build it with ` +
          "`nx run mara-browser:build`",
      );
    }
  }
}

/**
 * An HTTP server on a loopback port that the operating system assigns: `/` is the test's page,
 * and `/package/<file>` each file of the browser package. `requests` holds the path of every
 * request it received; `answer(path, handler)` makes `handler(response)` answer `path`, and
 * `answer(path, null)` serves it again.
 */
export async function startServer() {
  const requests: string[] = [];
  const handlers = new Map<string, (response: ServerResponse) => void>();
  const server = createServer((request, response) => {
    const path = new URL(request.url ?? "", "http://localhost").pathname;
    requests.push(path);
    const handler = handlers.get(path);
    if (handler) {
      handler(response);
      return;
    }
    if (path === "/") {
      response.writeHead(200, { "content-type": TYPES[".html"] });
      response.end(PAGE);
      return;
    }
    const name = path.startsWith("/package/") ? path.slice("/package/".length) : null;
    if (name && packageFiles.includes(name)) {
      let bytes;
      try {
        bytes = readFileSync(join(packageDir, name));
      } catch {
        response.writeHead(404).end();
        return;
      }
      response.writeHead(200, { "content-type": TYPES[extname(name)] ?? "application/octet-stream" });
      response.end(bytes);
      return;
    }
    response.writeHead(404).end();
  });
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  const { port } = server.address() as AddressInfo;
  return {
    url: `http://127.0.0.1:${port}`,
    requests,
    answer: (path: string, handler: ((response: ServerResponse) => void) | null) => (handler ? handlers.set(path, handler) : handlers.delete(path)),
    close: () =>
      new Promise<unknown>((resolve) => {
        server.close(resolve);
        // Requests that no handler answered hold their connections open.
        server.closeAllConnections();
      }),
  };
}

/** Whether `path`, a path the server received, names a file of the browser package. */
export function isPackageFile(path: string) {
  return path.startsWith("/package/") && packageFiles.includes(path.slice("/package/".length));
}

/**
 * A page of the test, in a new context of `browser`, that loads the browser package from
 * `server` after it wrapped `WebAssembly`'s compiling and instantiating functions to count their
 * calls. `harness(name, ...args)` calls a function of the page's harness. `workers` and
 * `requests` hold what Playwright reports; `souffleWorkers()` each Soufflé worker that a
 * workspace started, `{ closed }`, in order.
 */
export async function openPage(browser: Browser, server: Server) {
  const context = await browser.newContext();
  const page = await context.newPage();
  const workers: string[] = [];
  const states: { url: string; closed: boolean }[] = [];
  const requests: string[] = [];
  page.on("worker", (worker) => {
    workers.push(worker.url());
    const state = { url: worker.url(), closed: false };
    states.push(state);
    worker.on("close", () => {
      state.closed = true;
    });
  });
  context.on("request", (request) => requests.push(request.url()));
  await page.goto(server.url);
  await page.waitForFunction(() => window.harness !== undefined || window.harnessError !== undefined);
  const failed = await page.evaluate(() => window.harnessError);
  if (failed) {
    throw new Error(`the page could not load the browser package: ${failed}`);
  }
  return {
    page,
    workers,
    souffleWorkers: () => states.filter((state) => state.url.endsWith("/package/souffle-worker.js")),
    requests,
    harness: (name: string, ...args: Json[]): Promise<Json> =>
      page.evaluate(([name, args]) => window.harness[name](...args), [name, args] as [string, Json[]]),
    close: () => context.close(),
  };
}

export type Server = Awaited<ReturnType<typeof startServer>>;
export type Page = Awaited<ReturnType<typeof openPage>>;

/** What `browserSuite` opened. */
export interface BrowserSuite {
  server: Server;
  browser: Browser;
  page: Page;
}

/**
 * Opens a server, Chromium and a page before the tests of the `describe` that calls it, and closes
 * them after the tests. The members of the returned object are set once the tests run. With
 * `souffle`, the package must hold Soufflé's module.
 */
export function browserSuite({ souffle = false } = {}): BrowserSuite {
  const suite: Partial<BrowserSuite> = {};
  beforeAll(async () => {
    if (souffle) {
      requireSouffle();
    }
    suite.server = await startServer();
    suite.browser = await launchBrowser();
    suite.page = await openPage(suite.browser, suite.server);
  });
  afterAll(async () => {
    await suite.page?.close();
    await suite.browser?.close();
    await suite.server?.close();
  });
  return suite as BrowserSuite;
}

/** Bytes as base64, for a call of the page's harness. */
export function encode(files: Files) {
  return [...files].map(([path, bytes]) => ({ path, contents: bytes.toString("base64") }));
}

// The test's page. Its module wraps `WebAssembly`'s functions before it imports the package by
// its path, then keeps the workspace and the supplied buffers, with copies to compare them with.
// Bytes cross `page.evaluate` as base64.
const PAGE = `<!doctype html>
<html>
<head><meta charset="utf-8"><link rel="icon" href="data:,"><title>Mara browser workspace</title></head>
<body>
<script type="module">
const calls = {};
for (const name of ["compile", "compileStreaming", "instantiate", "instantiateStreaming"]) {
  const original = WebAssembly[name];
  calls[name] = 0;
  WebAssembly[name] = function (...args) {
    calls[name] += 1;
    return original.apply(this, args);
  };
}
for (const name of ["Module", "Instance"]) {
  const original = WebAssembly[name];
  calls[name] = 0;
  WebAssembly[name] = new Proxy(original, {
    construct(target, args, newTarget) {
      calls[name] += 1;
      return Reflect.construct(target, args, newTarget);
    },
  });
}
const failure = (error) => ({
  error: { name: error.name, code: error.code, message: error.message, reply: error.reply, stats: error.stats },
});
try {
  const { createWorkspace, connectDaemon } = await import("/package/index.js");
  let workspace;
  let daemonClient;
  const supplied = [];
  const call = async (run) => {
    try {
      return await run();
    } catch (error) {
      return failure(error);
    }
  };
  window.harness = {
    wasmCalls: () => ({ ...calls }),
    create: (files) =>
      call(async () => {
        workspace?.close();
        const buffers = files.map(({ path, contents }) => ({ path, contents: Uint8Array.fromBase64(contents) }));
        supplied.push(...buffers.map(({ contents }) => ({ buffer: contents, copy: contents.slice() })));
        workspace = await createWorkspace(buffers);
        return {};
      }),
    run: (name, args, options) => call(() => workspace.run(name, args, options).then((result) => (options?.debugStats ? result : { result }))),
    // A client of the daemon's listener, and its calls.
    connect: (url, token, project) => {
      daemonClient = connectDaemon({ url, token, project });
      return {};
    },
    daemonRun: (name, args, options) => {
      let promise;
      try {
        promise = daemonClient.run(name, args, options);
      } catch (error) {
        return { threw: String(error) };
      }
      return call(() => promise.then((result) => (options?.debugStats ? result : { result })));
    },
    write: (path, contents) => call(() => workspace.write(path, Uint8Array.fromBase64(contents)).then(() => ({}))),
    remove: (path) => call(() => workspace.remove(path).then(() => ({}))),
    export: () =>
      call(async () => ({
        changes: (await workspace.export()).map(({ path, contents, base }) => ({
          path,
          base,
          contents: contents === null ? null : contents.toBase64(),
        })),
      })),
    // A call with a BigInt argument, which no JSON holds.
    runWithBigInt: (name) => call(() => workspace.run(name, { limit: 10n }).then((result) => ({ result }))),
    // Writes bytes made in a same-origin frame, another realm, as a Uint8Array and as an
    // ArrayBuffer.
    writeFromFrame: (path, contents) =>
      call(async () => {
        const frame = document.createElement("iframe");
        document.body.append(frame);
        const bytes = new frame.contentWindow.Uint8Array(Uint8Array.fromBase64(contents));
        await workspace.write(path, bytes);
        await workspace.write(path + ".copy", bytes.buffer);
        frame.remove();
        return {};
      }),
    // Sends two calls \`create\` to one worker of the package, and returns each answer.
    secondCreate: (files) =>
      new Promise((resolve) => {
        const worker = new Worker("/package/worker.js", { type: "module" });
        const supplied = files.map(({ path, contents }) => ({ path, contents: Uint8Array.fromBase64(contents) }));
        const answers = [];
        worker.onmessage = ({ data }) => {
          answers.push(data.answer ?? data);
          if (answers.length === 2) {
            worker.terminate();
            resolve(answers);
          }
        };
        worker.postMessage({ id: 0, call: "create", files: supplied });
        worker.postMessage({ id: 1, call: "create", files: supplied });
      }),
    close: () => {
      workspace?.close();
      workspace = undefined;
      return {};
    },
    suppliedIntact: () =>
      supplied.every(
        ({ buffer, copy }) => buffer.length === copy.length && buffer.every((byte, at) => byte === copy[at]),
      ),
    storage: async () => {
      const opfs = [];
      for await (const name of (await navigator.storage.getDirectory()).keys()) {
        opfs.push(name);
      }
      return {
        localStorage: localStorage.length,
        sessionStorage: sessionStorage.length,
        indexedDB: (await indexedDB.databases()).map((database) => database.name),
        caches: await caches.keys(),
        opfs,
      };
    },
  };
} catch (error) {
  window.harnessError = String(error.stack ?? error);
}
</script>
</body>
</html>
`;
