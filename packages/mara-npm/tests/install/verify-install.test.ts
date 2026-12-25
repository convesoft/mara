// The installed packages on the host's platform. `scripts/verify-install.mjs` starts these tests and
// gives them the packages to install. They run in order, because later cases use the project that an
// earlier one creates, and every command runs the installed files in a process of its own.

import { type ChildProcess, execFile, execFileSync, spawn } from "node:child_process";
import {
  accessSync,
  constants,
  existsSync,
  mkdirSync,
  readdirSync,
  readlinkSync,
  realpathSync,
  renameSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";
import { chromium } from "playwright";
import { afterAll, afterEach, beforeAll, beforeEach, describe, inject, test } from "vitest";
import {
  dispatcherContents,
  dispatcherName,
  hostPlatform,
  installedDocsProblems,
  minimumGlibc,
  nativeFiles,
  root,
  tarballName,
  tarballProblems,
  workspace,
} from "../../scripts/packages.mjs";
import { startStagedRegistry } from "../../scripts/staged-registry.mjs";
import {
  embeddedScript,
  projectFiles,
  startPackageServer,
  within,
} from "../../scripts/verify-hosts.mjs";

declare module "vitest" {
  interface ProvidedContext {
    verification: {
      // The version to install from the npm registry, or null to install the tarballs.
      registry: string | null;
      // The directory of the packed tarballs.
      tarballs: string;
      work: string;
      runtimeDirectory: string;
    };
  }
}

const { registry, tarballs: tarballDirectory, work, runtimeDirectory } = inject("verification");
const platform = hostPlatform();
const glibc = platform.libc === "glibc";
const version = registry ?? workspace().version;
const tarballs = {
  dispatcher: path.join(tarballDirectory, tarballName(dispatcherName, version)),
  native: path.join(tarballDirectory, tarballName(platform.name, version)),
};

// The runtime environment: a private PATH with links to node and npm only, a new HOME and a private
// XDG_RUNTIME_DIR.
const bin = path.join(work, "path");
const environment = {
  PATH: bin,
  HOME: path.join(work, "home"),
  XDG_RUNTIME_DIR: runtimeDirectory,
};
const installed = path.join(work, "install");
const withoutOptional = path.join(work, "without-optional");
const nativeDirectory = path.join(installed, "node_modules", ...platform.name.split("/"));
const binary = path.join(nativeDirectory, "bin", "mara");
const project = path.join(work, "project");
// What `project validate` prints for the project in direct mode.
let directDiagnostics: string;

// What the running case started and has to be gone when it ends: its child processes, and daemons by
// the process ID that their status reports.
let started: { children: ChildProcess[]; daemons: number[] } = { children: [], daemons: [] };

// A command that ended, with its exit status, signal or the reason why it did not start.
interface Ran {
  command: string;
  status: number | string | null;
  stdout: string;
  stderr: string;
}

const indent = (text: string) => (text ? text.replace(/^(?=.)/gm, "    ") : "    (empty)\n");

const show = ({ command, status, stdout, stderr }: Ran) =>
  `  command: ${command}\n  status: ${status}\n` +
  `  stdout:\n${indent(stdout)}\n  stderr:\n${indent(stderr)}\n`;

// Fails the case with the problem and what it ran.
function check(condition: unknown, problem: string, ...details: (Ran | string)[]) {
  if (!condition) {
    const shown = details.map((detail) => (typeof detail === "string" ? detail : show(detail)));
    throw new Error([problem, ...shown].join("\n"));
  }
}

const checkNone = (problems: string[], ...details: string[]) =>
  check(problems.length === 0, problems.join("; "), ...details);

// Runs a command to its end, without blocking the staged registry that serves npx.
function execute(
  command: string,
  args: string[],
  {
    cwd = work,
    env = environment,
    input = "",
    timeout = 120_000,
  }: { cwd?: string; env?: NodeJS.ProcessEnv; input?: string; timeout?: number } = {},
): Promise<Ran> {
  return new Promise((resolve) => {
    const child = execFile(command, args, { cwd, env, timeout }, (error, stdout, stderr) =>
      resolve({
        command: [command, ...args].join(" "),
        status:
          child.pid === undefined
            ? (error?.message ?? null)
            : (child.exitCode ?? child.signalCode ?? null),
        stdout,
        stderr,
      }),
    );
    started.children.push(child);
    child.stdin?.on("error", () => {
      // An early exit is in the status.
    });
    child.stdin?.end(input);
  });
}

type Invoke = (args: string[], options?: { input?: string }) => Promise<Ran>;

const maraOf = (directory: string) => path.join(directory, "node_modules", ".bin", "mara");
const mara = (args: string[], options?: Parameters<typeof execute>[2]) =>
  execute(maraOf(installed), args, options);
const maraInProject: Invoke = (args) => mara(args, { cwd: project });

function executableOnPath(name: string, searchPath = "") {
  return searchPath
    .split(path.delimiter)
    .filter(Boolean)
    .map((directory) => path.join(directory, name))
    .find((file) => {
      try {
        accessSync(file, constants.X_OK);
        return true;
      } catch {
        return false;
      }
    });
}

// The executable of each running process, from `/proc` where it exists, else from `ps`.
function processExecutables() {
  if (existsSync("/proc/self/exe")) {
    return readdirSync("/proc").flatMap((entry) => {
      try {
        return /^\d+$/.test(entry)
          ? [{ pid: Number(entry), executable: readlinkSync(`/proc/${entry}/exe`) }]
          : [];
      } catch {
        // Ended meanwhile, or not ours to read.
        return [];
      }
    });
  }
  return execFileSync("ps", ["-A", "-o", "pid=", "-o", "comm="], { encoding: "utf8" })
    .split("\n")
    .flatMap((line) => {
      const match = line.trim().match(/^(\d+)\s+(.*)$/);
      return match === null ? [] : [{ pid: Number(match[1]), executable: match[2] }];
    });
}

const executableOf = (pid: number | undefined) =>
  processExecutables().find((entry) => entry.pid === pid)?.executable;

const isBelow = (file: string | undefined, directory: string) =>
  file?.startsWith(directory + path.sep) ?? false;

async function ends(isRunning: () => boolean) {
  const deadline = Date.now() + 5_000;
  while (isRunning()) {
    if (Date.now() > deadline) {
      return false;
    }
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  return true;
}

function parsed(text: string) {
  try {
    return JSON.parse(text);
  } catch {
    return undefined;
  }
}

// Whether the line of `--debug-stats` counts a run of the rules' program.
const ranProgram = ({ stderr }: Ran) =>
  stderr.split("\n").some((line) => parsed(line)?.program_runs >= 1);

// Fails the case unless `reply` is what `mara --format json project validate` prints for the project
// in direct mode, which the other hosts must give: the violation of the rule, with exit status 1.
async function checkSameAsPrinted(reply: unknown, ...details: (Ran | string)[]) {
  const printed = await maraInProject(["--no-daemon", "--format", "json", "project", "validate"]);
  const expected = parsed(printed.stdout);
  check(
    printed.status === 1 &&
      expected?.diagnostics?.some(({ code }: { code: string }) => code === "requirement-has-basis"),
    "mara --format json project validate printed no requirement-has-basis with exit 1",
    printed,
  );
  check(
    JSON.stringify(reply) === JSON.stringify(expected),
    "the result differs from what mara --format json project validate prints",
    printed,
    ...details,
  );
}

const initialize = {
  jsonrpc: "2.0",
  id: 1,
  method: "initialize",
  params: {
    protocolVersion: "2025-06-18",
    capabilities: {},
    clientInfo: { name: "mara-verify-install", version },
  },
};

// Installs the dispatcher into a new empty directory with lifecycle scripts off, with its native
// package or without optional dependencies. Tarballs install with npm's offline mode and an empty
// cache of the installation's own, so that npm fetches nothing from the registry.
async function install(directory: string, { native }: { native: boolean }) {
  mkdirSync(directory);
  const specs =
    registry === null
      ? ["--offline", tarballs.dispatcher, ...(native ? [tarballs.native] : [])]
      : [`${dispatcherName}@${version}`];
  const flags = [
    "--ignore-scripts",
    "--no-audit",
    "--no-fund",
    "--no-update-notifier",
    "--cache",
    `${directory}-npm-cache`,
    ...(native ? [] : ["--omit=optional"]),
  ];
  const ran = await execute("npm", ["install", ...flags, ...specs], {
    cwd: directory,
    env: process.env,
    timeout: 0,
  });
  check(ran.status === 0, "npm install failed", ran);
}

beforeAll(async () => {
  for (const tarball of registry === null ? Object.values(tarballs) : []) {
    check(
      existsSync(tarball),
      `no tarball ${tarball}: run nx run mara-npm:pack-dispatcher and ` +
        "nx run mara-npm:pack-native:release first",
    );
  }
  const socket = path.join(runtimeDirectory, "mara", "0123456789abcdef.sock");
  check(
    Buffer.byteLength(socket) < 108,
    `the daemon's socket path ${socket} is too long; use a shorter TMPDIR`,
  );
  const npm = executableOnPath("npm", process.env.PATH);
  if (npm === undefined) {
    throw new Error("npm is not on PATH");
  }
  mkdirSync(bin);
  mkdirSync(environment.HOME);
  mkdirSync(project);
  symlinkSync(realpathSync(process.execPath), path.join(bin, "node"));
  symlinkSync(realpathSync(npm), path.join(bin, "npm"));
  await install(installed, { native: true });
  await install(withoutOptional, { native: false });
});

beforeEach(() => {
  started = { children: [], daemons: [] };
});

// Nothing that the case started may still run. A leftover child or daemon is ended by its process ID
// with SIGTERM, awaited, and fails the case. Any other process whose executable lies in the
// verification's directory fails the case and is reported, never signalled.
afterEach(async () => {
  const problems: string[] = [];
  const tracked = new Set<number | undefined>();
  const end = async (what: string, pid: number, isRunning: () => boolean, kill: () => void) => {
    if (isRunning()) {
      tracked.add(pid);
      kill();
      const state = (await ends(isRunning)) ? "ended by SIGTERM" : "still runs after SIGTERM";
      problems.push(`${what} ran after the case, ${state}`);
    }
  };
  for (const child of started.children) {
    // A child without a process ID never started.
    if (child.pid !== undefined) {
      await end(
        `child ${child.pid} (${child.spawnfile})`,
        child.pid,
        () => child.exitCode === null && child.signalCode === null,
        () => child.kill("SIGTERM"),
      );
    }
  }
  for (const pid of started.daemons) {
    await end(
      `daemon ${pid} (${executableOf(pid)})`,
      pid,
      () => isBelow(executableOf(pid), work),
      () => process.kill(pid, "SIGTERM"),
    );
  }
  for (const { pid, executable } of processExecutables()) {
    if (isBelow(executable, work) && !tracked.has(pid)) {
      problems.push(`process ${pid} (${executable}) runs from the installed packages`);
    }
  }
  checkNone(problems);
});

// @mara verifies REQ-RUN-WITHOUT-TOOLCHAIN
test("no toolchain on the runtime PATH", () => {
  const tools = ["cargo", "rustc", "cc", "c++", "g++", "clang", "souffle"];
  const found = tools.filter((tool) => executableOnPath(tool, environment.PATH));
  check(found.length === 0, `found ${found.join(", ")} on ${environment.PATH}`);
});

test("mara --version", async () => {
  const ran = await mara(["--version"]);
  check(
    ran.status === 0 && ran.stdout === `mara ${version}\n`,
    `expected "mara ${version}" and exit 0`,
    ran,
  );
});

test("project validate evaluates an invariant with the bundled souffle", async () => {
  const init = await maraInProject(["--no-daemon", "project", "init"]);
  const create = await maraInProject([
    "--no-daemon",
    "item",
    "create",
    "requirement",
    "docs/requirements.mara.md",
    "--title",
    "Run anywhere",
    "--id",
    "REQ-RUN-ANYWHERE",
    "--field",
    "Status=Accepted",
    "--body",
    "Mara runs on every platform.",
  ]);
  const at = create.stdout.match(/ at (docs\/requirements\.mara\.md:\d+),/)?.[1];
  const validate = await maraInProject(["--no-daemon", "project", "validate", "--debug-stats"]);
  directDiagnostics = validate.stdout;
  check(init.status === 0, "project init failed", init);
  check(create.status === 0 && at !== undefined, "item create failed", create);
  check(validate.status === 1, "expected exit 1", validate);
  check(
    validate.stdout.includes(`${at}: error[requirement-has-basis]`),
    `no error of requirement-has-basis at ${at}`,
    validate,
  );
  check(ranProgram(validate), "the stats line counts no program run", validate);
});

test("mara mcp answers initialize at the dispatcher's PID", async () => {
  const command = maraOf(installed);
  const args = ["--no-daemon", "mcp"];
  const child = spawn(command, args, { cwd: project, env: environment });
  started.children.push(child);
  let stdout = "";
  let stderr = "";
  const closed = new Promise<number | string | null>((resolve) =>
    child.on("close", (status, signal) => resolve(status ?? signal)),
  );
  const answered = new Promise<void>((resolve, reject) => {
    child.on("error", reject);
    child.on("close", () => reject(new Error("mara mcp ended without an answer to initialize")));
    child.stdout.on("data", (chunk) => {
      stdout += chunk;
      if (stdout.includes("\n")) {
        resolve();
      }
    });
  });
  child.stderr.on("data", (chunk) => {
    stderr += chunk;
  });
  child.stdin.on("error", () => {
    // An early exit rejects `answered`.
  });
  try {
    child.stdin.write(`${JSON.stringify(initialize)}\n`);
    await within(answered, 60_000, "the answer to initialize");
    const server = parsed(stdout.split("\n")[0])?.result?.serverInfo;
    check(
      server?.name === "mara" && server?.version === version,
      `expected serverInfo mara ${version}`,
    );
    // While stdin is open the original PID must already be the installed native server.
    const executable = executableOf(child.pid);
    check(
      executable === binary,
      `expected PID ${child.pid} to run ${binary}, found ${executable ?? "no process"}`,
    );
    child.stdin.end();
    const status = await within(closed, 5_000, "the exit after the input closed");
    check(status === 0, `exited with ${status}`);
  } catch (error) {
    const status = child.exitCode ?? child.signalCode ?? "running";
    check(
      false,
      error instanceof Error ? error.message : String(error),
      show({ command: [command, ...args].join(" "), status, stdout, stderr }),
    );
  }
});

// The daemon of `invoke` runs from `directory` and serves one validation.
async function checkDaemon(invoke: Invoke, directory: string) {
  const start = await invoke(["daemon", "start"]);
  const startedPid = Number(start.stdout.match(/as process (\d+)/)?.[1]);
  if (startedPid > 0) {
    started.daemons.push(startedPid);
  }
  const validate = await invoke(["project", "validate"]);
  const status = await invoke(["--format", "json", "daemon", "status"]);
  const { pid, served } = parsed(status.stdout) ?? {};
  if (pid > 0 && pid !== startedPid) {
    started.daemons.push(pid);
  }
  const executable = executableOf(pid);
  const stop = await invoke(["daemon", "stop"]);
  const ended = await ends(() => isBelow(executableOf(pid), work));
  const ran = [start, validate, status, stop];
  check(start.status === 0, "daemon start failed", ...ran);
  check(
    validate.status === 1 && validate.stdout === directDiagnostics,
    "the validation's result differs from direct mode's",
    ...ran,
  );
  check(
    status.status === 0 && pid === startedPid && isBelow(executable, directory),
    `expected daemon ${startedPid} under ${directory}, found ${pid} (${executable})`,
    ...ran,
  );
  check(served === 1, `served is ${served}, not 1`, ...ran);
  check(stop.status === 0, "daemon stop failed", ...ran);
  check(ended, `the daemon's process ${pid} still runs 5 s after the stop`, ...ran);
}

test("the daemon serves a validation", () => checkDaemon(maraInProject, installed));

test("the Node library runs an operation embedded through the addon", async () => {
  const script = path.join(installed, "embedded.mjs");
  writeFileSync(script, embeddedScript);
  const ran = await execute(path.join(bin, "node"), [script, project], { cwd: installed });
  const answer = parsed(ran.stdout);
  const addon = path.join(nativeDirectory, "bin", "mara.node");
  check(ran.status === 0 && answer !== undefined, "expected exit 0 and the answer as JSON", ran);
  check(answer.mapped.includes(addon), `the process mapped no ${addon}`, ran);
  check(answer.stats?.program_runs >= 1, "the stats count no program run", ran);
  check(answer.error === undefined, "the library rejected the validation's result", ran);
  await checkSameAsPrinted(answer.result, ran);
});

interface PageGlobals {
  loadError?: string;
  mara: {
    createWorkspace(files: { path: string; contents: Uint8Array }[]): Promise<{
      run(operation: string, input: object, options: object): Promise<object>;
      close(): void;
    }>;
  };
}

test(`${dispatcherName}/browser runs an operation in a browser workspace in Chromium`, async () => {
  const executablePath = chromium.executablePath();
  check(
    existsSync(executablePath),
    `no Chromium at ${executablePath}: run pnpm exec playwright install chromium`,
  );
  // The module that the package's manifest exports as `./browser`, as Node resolves it.
  const packageRoot = path.join(installed, "node_modules", ...dispatcherName.split("/"));
  const entry = createRequire(path.join(installed, "resolve.cjs")).resolve(
    `${dispatcherName}/browser`,
  );
  const entryUrl = `/mara/${path.relative(packageRoot, entry).split(path.sep).join("/")}`;
  const page = `<!doctype html>
<html><head><meta charset="utf-8"><link rel="icon" href="data:,">
<script type="importmap">${JSON.stringify({ imports: { [`${dispatcherName}/browser`]: entryUrl } })}</script>
</head><body><script type="module">
import(${JSON.stringify(`${dispatcherName}/browser`)}).then(
  (module) => { window.mara = module; },
  (error) => { window.loadError = String(error); },
);
</script></body></html>`;
  const server = await startPackageServer(packageRoot, page);
  let browser: Awaited<ReturnType<typeof chromium.launch>> | undefined;
  try {
    browser = await chromium.launch({ executablePath, timeout: 60_000 });
    const tab = await browser.newPage();
    await tab.goto(server.url);
    await tab.waitForFunction(() => "mara" in globalThis || "loadError" in globalThis);
    // Playwright runs this function in the page.
    const validation = tab.evaluate(async (files: { path: string; contents: string }[]) => {
      const { mara, loadError } = globalThis as unknown as PageGlobals;
      if (loadError !== undefined) {
        return { loadError };
      }
      const decode = (text: string) => Uint8Array.from(atob(text), (c) => c.charCodeAt(0));
      const exported = Object.entries(mara)
        .filter(([, value]) => typeof value === "function")
        .map(([name]) => name);
      const workspace = await mara.createWorkspace(
        files.map((file) => ({ path: file.path, contents: decode(file.contents) })),
      );
      try {
        return {
          exported,
          ...(await workspace.run("project_validate", {}, { debugStats: true })),
        };
      } catch (error) {
        const { code, message, reply, stats } = error as Record<string, unknown>;
        return { exported, error: { code, message, reply }, stats };
      } finally {
        workspace.close();
      }
    }, projectFiles(project));
    const answer = await within(validation, 120_000, "the workspace's validation");
    const details =
      `  page: ${server.url}, ${dispatcherName}/browser at ${entryUrl}\n` +
      `  requests: ${server.requests.join(" ")}\n` +
      `  answer:\n${indent(`${JSON.stringify(answer, null, 2)}\n`)}`;
    check(
      answer.loadError === undefined,
      `the page could not import ${dispatcherName}/browser: ${answer.loadError}`,
      details,
    );
    for (const name of ["createWorkspace", "connectDaemon"]) {
      check(
        answer.exported.includes(name),
        `${dispatcherName}/browser exports no ${name}`,
        details,
      );
    }
    for (const file of ["browser/mara.wasm", "browser/souffle.wasm"]) {
      check(
        server.requests.includes(`/mara/${file}`),
        `the page loaded no ${file} of the installed package`,
        details,
      );
    }
    check(
      answer.stats?.program_runs >= 1,
      "the stats count no program run of Soufflé's module",
      details,
    );
    check(answer.error === undefined, "the workspace rejected the validation's result", details);
    await checkSameAsPrinted(answer.result, details);
  } finally {
    await browser?.close();
    await server.close();
  }
});

test("the native package is installed but its executable is missing", async () => {
  const saved = path.join(work, "saved-mara");
  renameSync(binary, saved);
  try {
    const ran = await mara(["--version"]);
    check(
      ran.status === 1 && ran.stdout === "" && ran.stderr.includes(binary),
      "expected exit 1 and a message naming the missing executable",
      ran,
    );
  } finally {
    renameSync(saved, binary);
  }
});

async function checkRefused(env: NodeJS.ProcessEnv) {
  const ran = await execute(maraOf(withoutOptional), ["--version"], { env });
  check(
    ran.status === 1 &&
      ran.stdout === "" &&
      ran.stderr.includes(`${platform.name}@${version}`) &&
      ran.stderr.includes(`Reinstall ${dispatcherName}@${version} with optional dependencies`),
    "expected exit 1 and a message naming the native package and how to reinstall, with the version",
    ran,
  );
}

test("the dispatcher without its native package", () => checkRefused(environment));

test("the dispatcher refuses a native package found only through NODE_PATH", () =>
  checkRefused({ ...environment, NODE_PATH: path.join(installed, "node_modules") }));

test.runIf(glibc).each([
  { name: "glibc 2.34", reported: "2.34", expected: [minimumGlibc, "2.34"] },
  {
    name: "no glibc",
    reported: undefined,
    expected: ["x64", "arm64"]
      .map((cpu) => `Linux ${cpu} with glibc ${minimumGlibc} or later`)
      .concat("Node reports no glibc"),
  },
])("the dispatcher on $name", async ({ name, reported, expected }) => {
  const preload = path.join(work, `${name}.cjs`);
  writeFileSync(
    preload,
    "const getReport = process.report.getReport.bind(process.report);\n" +
      "process.report.getReport = (...args) => {\n" +
      "  const value = getReport(...args);\n" +
      (reported === undefined
        ? "  delete value.header.glibcVersionRuntime;\n"
        : `  value.header.glibcVersionRuntime = ${JSON.stringify(reported)};\n`) +
      "  return value;\n};\n",
  );
  // NODE_OPTIONS splits at spaces outside double quotes, and reads backslash escapes inside them, as
  // JSON writes a string.
  const nodeOptions = `--require=${JSON.stringify(preload)}`;
  const ran = await mara(["--version"], { env: { ...environment, NODE_OPTIONS: nodeOptions } });
  check(
    ran.status === 1 && ran.stdout === "" && expected.every((text) => ran.stderr.includes(text)),
    `expected exit 1, no output of mara and a message naming ${expected.join(" and ")}`,
    `  NODE_OPTIONS: ${nodeOptions}`,
    ran,
  );
});

// The files that Git tracks under `docs/` at the checkout's HEAD are, in the release workflow's
// Verify install and Registry check jobs, those of the recorded commit.
// @mara verifies ADR-BUNDLED-DOCS
test("the installed dispatcher's docs/ equals the checkout's", () => {
  const directory = path.join(installed, "node_modules", ...dispatcherName.split("/"));
  const problems = installedDocsProblems(directory, dispatcherContents().blobs);
  // With --registry, a checkout at another version is the likely cause.
  if (problems.length > 0 && registry !== null) {
    const checkout = workspace().version;
    if (checkout !== version) {
      problems.push(
        `the checkout is at version ${checkout}, not ${version}: run from a checkout of ${version}'s commit`,
      );
    }
  }
  checkNone(
    problems,
    `  compared: ${path.join(directory, "docs")} with docs/ at HEAD of ${root}\n`,
  );
});

function checkFileList(
  tarball: string,
  files: Record<string, number>,
  blobs?: Map<string, string>,
) {
  const { problems, command, output } = tarballProblems(tarball, files, blobs);
  checkNone(problems, `  command: ${command}\n  stdout:\n${indent(output)}`);
}

test.runIf(registry === null)("the file list of the dispatcher's tarball", () => {
  const { files, blobs } = dispatcherContents();
  checkFileList(tarballs.dispatcher, files, blobs);
});

test.runIf(registry === null)("the file list of the native package's tarball", () =>
  checkFileList(tarballs.native, nativeFiles),
);

function isNewer(glibcVersion: string) {
  const [major, minor] = glibcVersion.split(".").map(Number);
  const [minimumMajor, minimumMinor] = minimumGlibc.split(".").map(Number);
  return major > minimumMajor || (major === minimumMajor && minor > minimumMinor);
}

test.runIf(glibc).each(["mara", "souffle", "mara.node"])(
  `bin/%s needs no GLIBC_ version above ${minimumGlibc}`,
  (name) => {
    const file = path.join(nativeDirectory, "bin", name);
    const symbols = execFileSync("objdump", ["-T", file], {
      encoding: "utf8",
      maxBuffer: 256 * 1024 * 1024,
    });
    const lines = symbols
      .split("\n")
      .filter((line) =>
        [...line.matchAll(/GLIBC_(\d+(?:\.\d+)*)/g)].some(([, needed]) => isNewer(needed)),
      );
    check(
      lines.length === 0,
      `${lines.length} symbols need a GLIBC_ version above ${minimumGlibc}`,
      `  command: objdump -T ${file}\n  those symbols:\n${indent(`${lines.join("\n")}\n`)}`,
    );
  },
);

// Versioned npx against a private registry of the two tarballs.
describe.runIf(registry === null)("staged npx", () => {
  const home = path.join(work, "npx");
  const cache = path.join(home, "cache");
  let staged: Awaited<ReturnType<typeof startStagedRegistry>>;
  let npx: string;

  beforeAll(async () => {
    npx = executableOnPath("npx", process.env.PATH) ?? "";
    check(npx !== "", "npx is not on PATH");
    // npm exec adds ancestor bin directories to PATH. Keep ambient installs out of the test.
    for (let directory = project; ; directory = path.dirname(directory)) {
      check(
        !existsSync(path.join(directory, "node_modules", ".bin")),
        `found node_modules/.bin under ${directory}; use an isolated TMPDIR`,
      );
      if (directory === path.dirname(directory)) {
        break;
      }
    }
    mkdirSync(home);
    // Stop npm's project discovery here, even when TMPDIR is inside another npm project.
    writeFileSync(path.join(work, "package.json"), "{}");
    staged = await startStagedRegistry(tarballs, platform, version);
  });

  afterAll(() => staged?.close());

  const invoke: Invoke = (args, options) =>
    execute(npx, ["--yes", "--ignore-scripts", `${dispatcherName}@${version}`, ...args], {
      ...options,
      cwd: project,
      env: {
        ...environment,
        HOME: home,
        TMPDIR: home,
        npm_config_prefix: path.join(home, "prefix"),
        npm_config_cache: cache,
        npm_config_userconfig: path.join(home, ".npmrc"),
        npm_config_globalconfig: path.join(home, "global.npmrc"),
        npm_config_registry: staged.url,
        npm_config_script_shell: "/bin/sh",
        npm_config_audit: "false",
        npm_config_update_notifier: "false",
        npm_config_fetch_retries: "0",
      },
    });

  // @mara verifies ADR-SCRIPT-FREE-NPM-PACKAGES
  // @mara verifies REQ-RUN-WITHOUT-TOOLCHAIN
  test("fetches both tarballs and runs mara without lifecycle scripts", async () => {
    const ran = await invoke(["--version"]);
    check(staged.missing.size === 0, `no download of ${[...staged.missing].join(", ")}`, ran);
    check(
      ran.status === 0 && ran.stdout === `mara ${version}\n`,
      `expected mara ${version} and exit 0`,
      ran,
    );
  });

  // @mara verifies REQ-RUN-WITHOUT-TOOLCHAIN
  test("evaluates the invariant with bundled Soufflé", async () => {
    const ran = await invoke(["--no-daemon", "project", "validate", "--debug-stats"]);
    check(
      ran.status === 1 && ran.stdout === directDiagnostics && ranProgram(ran),
      "expected the direct diagnostic, exit 1 and a program run",
      ran,
    );
  });

  // @mara verifies REQ-RUN-WITHOUT-TOOLCHAIN
  // @mara verifies REQ-CLI-MCP-PARITY
  test("returns the CLI validation over stdio MCP", async () => {
    const messages = [
      initialize,
      { jsonrpc: "2.0", method: "notifications/initialized" },
      {
        jsonrpc: "2.0",
        id: 2,
        method: "tools/call",
        params: { name: "project_validate", arguments: {} },
      },
    ];
    const ran = await invoke(["--no-daemon", "mcp"], {
      input: messages.map((message) => `${JSON.stringify(message)}\n`).join(""),
    });
    const replies = ran.stdout.trim().split("\n").map(parsed);
    const result = (id: number) => replies.find((reply) => reply?.id === id)?.result;
    const server = result(1)?.serverInfo;
    check(
      ran.status === 0 && server?.name === "mara" && server?.version === version,
      `expected serverInfo mara ${version} and exit 0`,
      ran,
    );
    check(!result(2)?.isError, "project_validate answered with an error", ran);
    const reply = parsed(result(2)?.content?.[0]?.text ?? "");
    check(reply !== undefined, "expected a response of project_validate", ran);
    await checkSameAsPrinted(reply, ran);
  });

  // @mara verifies REQ-RUN-WITHOUT-TOOLCHAIN
  test("starts, queries and stops the daemon", () => checkDaemon(invoke, cache));
});
