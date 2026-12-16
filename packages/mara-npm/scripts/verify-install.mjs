#!/usr/bin/env node
// Verify the installation on the host's platform.
//
//   verify-install.mjs [--tarballs <dir>]   the packed dispatcher and native package in <dir>,
//                                           by default dist/npm of the workspace
//   verify-install.mjs --registry <version> @convesoft/mara@<version> from the npm registry
//
// Tarball verification also runs versioned npx against a private registry of these archives.
// Both compare the installed dispatcher's `docs/` with the files that Git tracks under `docs/` at the
// checkout's HEAD, so they run from a checkout of the packed commit whose `docs/` Git reports clean:
// with --registry, the commit of that version.
//
// The browser case launches the Chromium of the checkout's Playwright, which
// `pnpm exec playwright install chromium` installs.
//
// It prints one line per case and exits 1 if any fails, naming the command and its output.

import { execFile, execFileSync, spawn, spawnSync } from "node:child_process";
import {
  accessSync,
  constants,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readlinkSync,
  realpathSync,
  renameSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { createRequire } from "node:module";
import os from "node:os";
import path from "node:path";
import { parseArgs } from "node:util";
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
} from "./packages.mjs";
import { startStagedRegistry } from "./staged-registry.mjs";
import { embeddedScript, projectFiles, startPackageServer, within } from "./verify-hosts.mjs";

const { values: options } = parseArgs({
  options: { tarballs: { type: "string" }, registry: { type: "string" } },
});
if (options.tarballs !== undefined && options.registry !== undefined) {
  console.error("verify-install.mjs: give --tarballs or --registry, not both");
  process.exit(2);
}

const platform = hostPlatform();
const version = options.registry ?? workspace().version;
const tarballDirectory = path.resolve(options.tarballs ?? path.join(root, "dist", "npm"));
const tarballs = {
  dispatcher: path.join(tarballDirectory, tarballName(dispatcherName, version)),
  native: path.join(tarballDirectory, tarballName(platform.name, version)),
};

const work = realpathSync(mkdtempSync(path.join(os.tmpdir(), "mara-verify-")));
// The daemon's socket lies under `XDG_RUNTIME_DIR`, so that directory sits directly in the
// temporary directory, where its path is shortest; `mkdtemp` makes it with mode 0700.
const runtimeDirectory = mkdtempSync(path.join(os.tmpdir(), "mr-"));
const failures = [];

function report(name, problem, details = "") {
  if (problem === undefined) {
    process.stdout.write(`ok      ${name}\n`);
  } else {
    process.stdout.write(`FAILED  ${name}: ${problem}\n${details}`);
    failures.push(name);
  }
}

function indent(text) {
  return text ? text.replace(/^(?=.)/gm, "    ") : "    (empty)\n";
}

function describe(command, args, result) {
  return (
    `  command: ${[command, ...args].join(" ")}\n` +
    `  status: ${result.status ?? result.signal ?? result.error?.message}\n` +
    `  stdout:\n${indent(result.stdout)}\n  stderr:\n${indent(result.stderr)}\n`
  );
}

// Runs a command of the caller's environment, such as `npm install`, and throws on failure.
function setup(command, args, cwd) {
  const result = spawnSync(command, args, { cwd, encoding: "utf8" });
  if (result.status !== 0) {
    throw new Error(`setup failed\n${describe(command, args, result)}`);
  }
  return result.stdout;
}

function executableOnPath(name, searchPath) {
  for (const directory of searchPath.split(path.delimiter).filter(Boolean)) {
    try {
      accessSync(path.join(directory, name), constants.X_OK);
      return path.join(directory, name);
    } catch {
      // Not in this directory.
    }
  }
  return undefined;
}

// The executable of each running process, from `/proc` where it exists, else from `ps`.
function processExecutables() {
  if (existsSync("/proc/self/exe")) {
    const processes = [];
    for (const entry of readdirSync("/proc")) {
      if (/^\d+$/.test(entry)) {
        try {
          processes.push({ pid: Number(entry), executable: readlinkSync(`/proc/${entry}/exe`) });
        } catch {
          // Ended meanwhile, or not ours to read.
        }
      }
    }
    return processes;
  }
  return execFileSync("ps", ["-A", "-o", "pid=", "-o", "comm="], { encoding: "utf8" })
    .split("\n")
    .map((line) => line.trim().match(/^(\d+)\s+(.*)$/))
    .filter((match) => match !== null)
    .map((match) => ({ pid: Number(match[1]), executable: match[2] }));
}

function runsFromTheVerification(pid) {
  return processExecutables().some(
    (entry) => entry.pid === pid && entry.executable.startsWith(`${work}${path.sep}`),
  );
}

async function processEnds(isRunning, milliseconds) {
  const deadline = Date.now() + milliseconds;
  while (isRunning()) {
    if (Date.now() > deadline) {
      return false;
    }
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  return true;
}

// What the running case started and has to be gone when it ends: children it still has to
// reap, and daemons by the process ID that their status reports. A child of `spawnSync` has
// ended and been reaped when the call returns, so it is never signalled: its process ID may
// already belong to another process.
let started;

// Runs one case and then checks that nothing it started still runs. A leftover child or daemon
// is ended by its process ID with SIGTERM, awaited, and fails the case. Any other process whose
// executable lies in the verification's directory fails the case and is reported, never signalled.
async function verifyCase(name, body) {
  started = { children: [], daemons: [] };
  let outcome;
  try {
    outcome = (await body()) ?? {};
  } catch (error) {
    outcome = { problem: error.message };
  }
  // Everything found is reported: the case's own failure, each leftover that it ended, and each
  // other process of the verification's directory.
  const problems = outcome.problem === undefined ? [] : [outcome.problem];
  const tracked = new Set();
  const state = (ended) => (ended ? "ended by SIGTERM" : "still runs after SIGTERM");
  for (const child of started.children) {
    if (child.exitCode === null && child.signalCode === null) {
      tracked.add(child.pid);
      child.kill("SIGTERM");
      const ended = await processEnds(
        () => child.exitCode === null && child.signalCode === null,
        5_000,
      );
      problems.push(`child ${child.pid} (${child.spawnfile}) ran after the case, ${state(ended)}`);
    }
  }
  for (const pid of started.daemons) {
    const executable = processExecutables().find((entry) => entry.pid === pid)?.executable;
    if (runsFromTheVerification(pid)) {
      tracked.add(pid);
      process.kill(pid, "SIGTERM");
      const ended = await processEnds(() => runsFromTheVerification(pid), 5_000);
      problems.push(`daemon ${pid} (${executable}) ran after the case, ${state(ended)}`);
    }
  }
  for (const entry of processExecutables()) {
    if (entry.executable.startsWith(`${work}${path.sep}`) && !tracked.has(entry.pid)) {
      problems.push(`process ${entry.pid} (${entry.executable}) runs from the installed packages`);
    }
  }
  const problem = problems.length > 0 ? problems.join("; ") : undefined;
  report(name, problem, outcome.details ?? "");
}

// Installs the dispatcher into a new empty directory with lifecycle scripts off, with its native
// package or without optional dependencies. Tarballs install with npm's offline mode and an empty
// cache of the installation's own, so that npm fetches nothing from the registry.
function install(name, { native }) {
  const directory = path.join(work, name);
  mkdirSync(directory);
  const specs =
    options.registry === undefined
      ? ["--offline", tarballs.dispatcher, ...(native ? [tarballs.native] : [])]
      : [`${dispatcherName}@${version}`];
  const cache = path.join(work, `npm-cache-${name}`);
  const flags = [
    "--ignore-scripts",
    "--no-audit",
    "--no-fund",
    "--no-update-notifier",
    "--cache",
    cache,
  ];
  setup("npm", ["install", ...flags, ...(native ? [] : ["--omit=optional"]), ...specs], directory);
  return directory;
}

function compareVersions(left, right) {
  const a = left.split(".").map(Number);
  const b = right.split(".").map(Number);
  for (let index = 0; index < Math.max(a.length, b.length); index += 1) {
    if ((a[index] ?? 0) !== (b[index] ?? 0)) {
      return (a[index] ?? 0) - (b[index] ?? 0);
    }
  }
  return 0;
}

function ranProgram(stderr) {
  const stats = stderr
    .split("\n")
    .map((line) => {
      try {
        return JSON.parse(line);
      } catch {
        return undefined;
      }
    })
    .find((value) => value?.program_runs !== undefined);
  return stats?.program_runs >= 1;
}

function initialize() {
  return {
    jsonrpc: "2.0",
    id: 1,
    method: "initialize",
    params: {
      protocolVersion: "2025-06-18",
      capabilities: {},
      clientInfo: { name: "mara-verify-install", version },
    },
  };
}

// Starts `mara --no-daemon mcp`, sends `initialize`, closes its standard input and waits for it to
// end. Settles on the child's `close`, or on its `error` when it cannot start.
function mcpInitialize(mara, binary, cwd, env) {
  const args = ["--no-daemon", "mcp"];
  return new Promise((resolve) => {
    const output = { stdout: "", stderr: "" };
    let problem;
    let answered = false;
    let closedAt;
    let settled = false;
    const settle = (result) => {
      if (!settled) {
        settled = true;
        clearTimeout(timer);
        resolve({ problem, details: describe(mara, args, { ...output, ...result }) });
      }
    };
    const child = spawn(mara, args, { cwd, env, stdio: ["pipe", "pipe", "pipe"] });
    started.children.push(child);
    const timer = setTimeout(() => {
      problem ??= answered
        ? "did not exit within 5 s of its input closing"
        : "no answer within 60 s";
      child.kill("SIGTERM");
    }, 60_000);
    child.on("error", (error) => {
      problem ??= `could not run: ${error.message}`;
      if (child.pid === undefined) {
        settle({ error });
      }
    });
    child.on("close", (status, signal) => {
      if (problem === undefined && !answered) {
        problem = "no answer to initialize";
      } else if (problem === undefined && status !== 0) {
        problem = `exited with ${status ?? signal}`;
      } else if (problem === undefined && Date.now() - closedAt > 5_000) {
        problem = "did not exit within 5 s of its input closing";
      }
      settle({ status, signal });
    });
    child.stdin.on("error", () => {
      // Reported through `close` or `error`.
    });
    child.stderr.on("data", (chunk) => {
      output.stderr += chunk;
    });
    child.stdout.on("data", (chunk) => {
      output.stdout += chunk;
      if (answered || !output.stdout.includes("\n")) {
        return;
      }
      answered = true;
      let serverInfo;
      try {
        serverInfo = JSON.parse(output.stdout.split("\n")[0]).result?.serverInfo;
      } catch {
        // Reported below.
      }
      if (serverInfo?.name !== "mara" || serverInfo?.version !== version) {
        problem = `expected serverInfo mara ${version}`;
      }
      // While stdin is open the original PID must already be the installed native server.
      const executable = processExecutables().find((entry) => entry.pid === child.pid)?.executable;
      if (executable !== binary) {
        problem ??= `expected PID ${child.pid} to run ${binary}, found ${executable ?? "no process"}`;
      }
      closedAt = Date.now();
      child.stdin.end();
      clearTimeout(timer);
      setTimeout(() => {
        if (child.exitCode === null && child.signalCode === null) {
          problem ??= "did not exit within 5 s of its input closing";
          child.kill("SIGTERM");
        }
      }, 5_000).unref();
    });
    child.stdin.write(`${JSON.stringify(initialize())}\n`);
  });
}

// @mara verifies ADR-SCRIPT-FREE-NPM-PACKAGES
// @mara verifies REQ-RUN-WITHOUT-TOOLCHAIN
async function verifyStagedNpx(
  environment,
  project,
  directDiagnostics,
  sameAsPrinted,
  checkDaemon,
) {
  const npx = executableOnPath("npx", process.env.PATH ?? "");
  if (!npx) {
    throw new Error("npx is not on PATH");
  }
  // npm exec adds ancestor bin directories to PATH. Keep ambient installs out of the test.
  for (let dir = project; ; dir = path.dirname(dir)) {
    if (existsSync(path.join(dir, "node_modules", ".bin"))) {
      throw new Error(`found node_modules/.bin under ${dir}; use an isolated TMPDIR`);
    }
    if (dir === path.dirname(dir)) break;
  }
  const home = path.join(work, "npx");
  mkdirSync(home);
  // Stop npm's project discovery here, even when TMPDIR is inside another npm project.
  writeFileSync(path.join(work, "package.json"), "{}");
  const registry = await startStagedRegistry(tarballs, platform, version);
  try {
    const env = {
      ...environment,
      HOME: home,
      TMPDIR: home,
      npm_config_prefix: path.join(home, "prefix"),
      npm_config_cache: path.join(home, "cache"),
      npm_config_userconfig: path.join(home, ".npmrc"),
      npm_config_globalconfig: path.join(home, "global.npmrc"),
      npm_config_registry: registry.url,
      npm_config_script_shell: "/bin/sh",
      npm_config_audit: "false",
      npm_config_update_notifier: "false",
      npm_config_fetch_retries: "0",
    };
    const prefix = ["--yes", "--ignore-scripts", `${dispatcherName}@${version}`];
    // Keep the event loop free to serve npm while npx runs.
    const invoke = (args, input = "") =>
      new Promise((resolve) => {
        const command = [...prefix, ...args];
        const child = execFile(
          npx,
          command,
          { cwd: project, env, timeout: 120_000 },
          (error, stdout, stderr) => {
            const result = { status: error ? error.code : 0, stdout, stderr, error };
            resolve({ result, details: describe("npx", command, result) });
          },
        );
        started.children.push(child);
        child.stdin.on("error", () => {
          // An early exit is reported by the callback.
        });
        child.stdin.end(input);
      });

    await verifyCase(`npx ${prefix.join(" ")} fetches both staged tarballs`, async () => {
      const { result, details } = await invoke(["--version"]);
      return {
        problem: registry.missing.size
          ? `no download of ${[...registry.missing].join(", ")}`
          : result.status !== 0 || result.stdout !== `mara ${version}\n`
            ? `expected mara ${version} and exit 0`
            : undefined,
        details,
      };
    });
    await verifyCase("staged npx evaluates the invariant with bundled Soufflé", async () => {
      const { result, details } = await invoke([
        "--no-daemon",
        "project",
        "validate",
        "--debug-stats",
      ]);
      return {
        problem:
          result.status === 1 && result.stdout === directDiagnostics && ranProgram(result.stderr)
            ? undefined
            : "expected the direct diagnostic, exit 1 and a program run",
        details,
      };
    });
    // @mara verifies REQ-CLI-MCP-PARITY
    await verifyCase("staged npx returns the CLI validation over stdio MCP", async () => {
      const messages = [
        initialize(),
        { jsonrpc: "2.0", method: "notifications/initialized" },
        {
          jsonrpc: "2.0",
          id: 2,
          method: "tools/call",
          params: { name: "project_validate", arguments: {} },
        },
      ];
      const { result, details } = await invoke(
        ["--no-daemon", "mcp"],
        messages.map((message) => JSON.stringify(message) + "\n").join(""),
      );
      try {
        const replies = result.stdout
          .trim()
          .split("\n")
          .map((line) => JSON.parse(line));
        const server = replies.find((reply) => reply.id === 1).result.serverInfo;
        const validation = replies.find((reply) => reply.id === 2).result;
        const reply = JSON.parse(validation.content[0].text);
        return {
          problem:
            result.status === 0 && server.name === "mara" && server.version === version
              ? sameAsPrinted(reply)
              : `expected serverInfo mara ${version} and exit 0`,
          details,
        };
      } catch {
        return { problem: "expected initialize and project_validate responses", details };
      }
    });
    await verifyCase("staged npx starts, queries and stops the daemon", () =>
      checkDaemon(invoke, env.npm_config_cache),
    );
  } finally {
    await registry.close();
  }
}

// @mara verifies REQ-RUN-WITHOUT-TOOLCHAIN
async function main() {
  if (options.registry === undefined) {
    for (const tarball of Object.values(tarballs)) {
      try {
        accessSync(tarball, constants.R_OK);
      } catch {
        throw new Error(
          `no tarball ${tarball}: run nx run mara-npm:pack-dispatcher and ` +
            "nx run mara-npm:pack-native:release first",
        );
      }
    }
  }

  // The runtime environment: a private PATH with links to node and npm only, a new HOME and the
  // private XDG_RUNTIME_DIR.
  const bin = path.join(work, "path");
  const home = path.join(work, "home");
  mkdirSync(bin);
  mkdirSync(home);
  const npm = executableOnPath("npm", process.env.PATH ?? "");
  if (npm === undefined) {
    throw new Error("npm is not on PATH");
  }
  symlinkSync(realpathSync(process.execPath), path.join(bin, "node"));
  symlinkSync(realpathSync(npm), path.join(bin, "npm"));
  const environment = { PATH: bin, HOME: home, XDG_RUNTIME_DIR: runtimeDirectory };
  const socket = path.join(runtimeDirectory, "mara", "0123456789abcdef.sock");
  if (Buffer.byteLength(socket) >= 108) {
    throw new Error(`the daemon's socket path ${socket} is too long; use a shorter TMPDIR`);
  }

  const found = ["cargo", "rustc", "cc", "c++", "g++", "clang", "souffle"].filter((tool) =>
    executableOnPath(tool, environment.PATH),
  );
  if (found.length > 0) {
    report("no toolchain on the runtime PATH", `found ${found.join(", ")} on ${environment.PATH}`);
    return;
  }
  report("no toolchain on the runtime PATH");

  const installed = install("install", { native: true });
  const withoutOptional = install("without-optional", { native: false });
  const mara = (directory) => path.join(directory, "node_modules", ".bin", "mara");
  const run = (args, { cwd = work, env = environment, directory = installed } = {}) => {
    const result = spawnSync(mara(directory), args, {
      cwd,
      env,
      encoding: "utf8",
      timeout: 120_000,
    });
    return { result, details: describe(mara(directory), args, result) };
  };

  await verifyCase("mara --version", () => {
    const { result, details } = run(["--version"]);
    return {
      problem:
        result.status === 0 && result.stdout === `mara ${version}\n`
          ? undefined
          : `expected "mara ${version}" and exit 0`,
      details,
    };
  });

  const project = path.join(work, "project");
  mkdirSync(project);
  let directDiagnostics;
  await verifyCase("project validate evaluates an invariant with the bundled souffle", () => {
    const init = run(["--no-daemon", "project", "init"], { cwd: project });
    const create = run(
      [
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
      ],
      { cwd: project },
    );
    const at = create.result.stdout.match(/ at (docs\/requirements\.mara\.md:\d+),/)?.[1];
    const validate = run(["--no-daemon", "project", "validate", "--debug-stats"], {
      cwd: project,
    });
    directDiagnostics = validate.result.stdout;
    return {
      problem:
        init.result.status !== 0
          ? "project init failed"
          : create.result.status !== 0 || at === undefined
            ? "item create failed"
            : validate.result.status !== 1
              ? "expected exit 1"
              : !validate.result.stdout.includes(`${at}: error[requirement-has-basis]`)
                ? `no error of requirement-has-basis at ${at}`
                : !ranProgram(validate.result.stderr)
                  ? "the stats line counts no program run"
                  : undefined,
      details: init.details + create.details + validate.details,
    };
  });

  const nativeDirectory = path.join(installed, "node_modules", ...platform.name.split("/"));
  const binary = path.join(nativeDirectory, "bin", "mara");
  await verifyCase("mara mcp answers initialize at the dispatcher's PID", () =>
    mcpInitialize(mara(installed), binary, project, environment),
  );

  async function checkDaemon(invoke, cache) {
    const start = await invoke(["daemon", "start"]);
    const startedPid = Number(start.result.stdout.match(/as process (\d+)/)?.[1]);
    if (startedPid > 0) {
      started.daemons.push(startedPid);
    }
    const validate = await invoke(["project", "validate"]);
    const status = await invoke(["--format", "json", "daemon", "status"]);
    let pid;
    let served;
    try {
      ({ pid, served } = JSON.parse(status.result.stdout));
    } catch {
      // Reported below.
    }
    if (pid > 0 && pid !== startedPid) {
      started.daemons.push(pid);
    }
    const executable = cache && processExecutables().find((entry) => entry.pid === pid)?.executable;
    const stop = await invoke(["daemon", "stop"]);
    const ended =
      pid !== undefined && (await processEnds(() => runsFromTheVerification(pid), 5_000));
    return {
      problem:
        start.result.status !== 0
          ? "daemon start failed"
          : validate.result.status !== 1 || validate.result.stdout !== directDiagnostics
            ? "the validation's result differs from direct mode's"
            : cache &&
                (status.result.status !== 0 ||
                  pid !== startedPid ||
                  !executable?.startsWith(cache + path.sep))
              ? `expected daemon ${startedPid} under ${cache}, found ${pid} (${executable})`
              : served !== 1
                ? `served is ${served}, not 1`
                : stop.result.status !== 0
                  ? "daemon stop failed"
                  : !ended
                    ? `the daemon's process ${pid} still runs 5 s after the stop`
                    : undefined,
      details: start.details + validate.details + status.details + stop.details,
    };
  }
  await verifyCase("the daemon serves a validation", () =>
    checkDaemon((args) => run(args, { cwd: project })),
  );

  // What `project validate` of the project prints with `--format json` in direct mode, which the
  // Node library and the browser workspace must give.
  const printed = run(["--no-daemon", "--format", "json", "project", "validate"], { cwd: project });
  let expected;
  try {
    expected = JSON.parse(printed.result.stdout);
  } catch {
    // Reported by each case below.
  }
  const sameAsPrinted = (reply) =>
    expected === undefined
      ? "mara --format json project validate printed no JSON"
      : JSON.stringify(reply) !== JSON.stringify(expected)
        ? "the result differs from what mara --format json project validate prints"
        : undefined;

  await verifyCase("the Node library runs an operation embedded through the addon", () => {
    if (expected === undefined) {
      return { problem: sameAsPrinted(), details: printed.details };
    }
    const script = path.join(installed, "embedded.mjs");
    writeFileSync(script, embeddedScript);
    const node = path.join(bin, "node");
    const args = [script, project];
    const result = spawnSync(node, args, {
      cwd: installed,
      env: environment,
      encoding: "utf8",
      timeout: 120_000,
    });
    let answer;
    try {
      answer = JSON.parse(result.stdout);
    } catch {
      // Reported below.
    }
    const addon = path.join(nativeDirectory, "bin", "mara.node");
    const reply = answer?.result ?? answer?.error?.reply;
    return {
      problem:
        result.status !== 0 || answer === undefined
          ? "expected exit 0 and the answer as JSON"
          : !answer.mapped.includes(addon)
            ? `the process mapped no ${addon}`
            : !(answer.stats?.program_runs >= 1)
              ? "the stats count no program run"
              : sameAsPrinted(reply),
      details: printed.details + describe(node, args, result),
    };
  });

  await verifyCase(
    `${dispatcherName}/browser runs an operation in a browser workspace in Chromium`,
    async () => {
      if (expected === undefined) {
        return { problem: sameAsPrinted(), details: printed.details };
      }
      let chromium;
      try {
        ({ chromium } = createRequire(path.join(root, "package.json"))("playwright"));
      } catch (error) {
        throw new Error(
          `Playwright's library is not installed in ${root}: run pnpm install --frozen-lockfile (${error.message})`,
        );
      }
      const executablePath = chromium.executablePath();
      if (!existsSync(executablePath)) {
        throw new Error(
          `no Chromium at ${executablePath}: run pnpm exec playwright install chromium`,
        );
      }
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
      let browser;
      try {
        browser = await within(chromium.launch({ executablePath }), 60_000, "Chromium's start");
        const tab = await browser.newPage();
        await tab.goto(server.url);
        await tab.waitForFunction(
          () => window.mara !== undefined || window.loadError !== undefined,
        );
        const answer = await within(
          tab.evaluate(async (files) => {
            if (window.loadError !== undefined) {
              return { loadError: window.loadError };
            }
            const decode = (text) => Uint8Array.from(atob(text), (c) => c.charCodeAt(0));
            const exported = Object.keys(window.mara).filter(
              (name) => typeof window.mara[name] === "function",
            );
            const workspace = await window.mara.createWorkspace(
              files.map((file) => ({ path: file.path, contents: decode(file.contents) })),
            );
            try {
              return {
                exported,
                ...(await workspace.run("project_validate", {}, { debugStats: true })),
              };
            } catch (error) {
              return {
                exported,
                error: { code: error.code, message: error.message, reply: error.reply },
                stats: error.stats,
              };
            } finally {
              workspace.close();
            }
          }, projectFiles(project)),
          120_000,
          "the workspace's validation",
        );
        const missing = ["createWorkspace", "connectDaemon"].filter(
          (name) => !answer.exported?.includes(name),
        );
        const served = ["browser/mara.wasm", "browser/souffle.wasm"].filter(
          (file) => !server.requests.includes(`/mara/${file}`),
        );
        return {
          problem:
            answer.loadError !== undefined
              ? `the page could not import ${dispatcherName}/browser: ${answer.loadError}`
              : missing.length > 0
                ? `${dispatcherName}/browser exports no ${missing.join(", ")}`
                : served.length > 0
                  ? `the page loaded no ${served.join(", ")} of the installed package`
                  : !(answer.stats?.program_runs >= 1)
                    ? "the stats count no program run of Soufflé's module"
                    : sameAsPrinted(answer.result ?? answer.error?.reply),
          details:
            printed.details +
            `  page: ${server.url}, ${dispatcherName}/browser at ${entryUrl}\n` +
            `  requests: ${server.requests.join(" ")}\n` +
            `  answer:\n${indent(`${JSON.stringify(answer, null, 2)}\n`)}`,
        };
      } finally {
        await browser?.close();
        await server.close();
      }
    },
  );

  await verifyCase("the native package is installed but its executable is missing", () => {
    const saved = path.join(work, "saved-mara");
    renameSync(binary, saved);
    try {
      const { result, details } = run(["--version"]);
      return {
        problem:
          result.status === 1 && result.stdout === "" && result.stderr.includes(binary)
            ? undefined
            : "expected exit 1 and a message naming the missing executable",
        details,
      };
    } finally {
      renameSync(saved, binary);
    }
  });

  const refused = (env, description) => {
    const { result, details } = run(["--version"], { directory: withoutOptional, env });
    return {
      problem:
        result.status === 1 &&
        result.stdout === "" &&
        result.stderr.includes(platform.name) &&
        result.stderr.includes("optional dependencies")
          ? undefined
          : "expected exit 1 and a message naming the native package and optional dependencies",
      details: description + details,
    };
  };
  await verifyCase("the dispatcher without its native package", () => refused(environment, ""));
  await verifyCase("the dispatcher refuses a native package found only through NODE_PATH", () => {
    const nodePath = path.join(installed, "node_modules");
    return refused({ ...environment, NODE_PATH: nodePath }, `  NODE_PATH: ${nodePath}\n`);
  });

  if (platform.libc === "glibc") {
    for (const [reported, expected] of [
      ["2.34", [minimumGlibc, "2.34"]],
      [undefined, [`glibc ${minimumGlibc} or later`]],
    ]) {
      await verifyCase(
        `the dispatcher on ${reported === undefined ? "no glibc" : `glibc ${reported}`}`,
        () => {
          const preload = path.join(work, `glibc-${reported ?? "none"}.cjs`);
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
          // NODE_OPTIONS splits at spaces outside double quotes, and reads backslash escapes
          // inside them, as JSON writes a string.
          const nodeOptions = `--require=${JSON.stringify(preload)}`;
          const { result, details } = run(["--version"], {
            env: { ...environment, NODE_OPTIONS: nodeOptions },
          });
          return {
            problem:
              result.status === 1 &&
              result.stdout === "" &&
              expected.every((text) => result.stderr.includes(text))
                ? undefined
                : `expected exit 1, no output of mara and a message naming ${expected.join(" and ")}`,
            details: `  NODE_OPTIONS: ${nodeOptions}\n${details}`,
          };
        },
      );
    }
  }

  // The dispatcher's `docs/` against the files that Git tracks under `docs/` at the checkout's HEAD,
  // which in the release workflow's Build and Registry check jobs is the recorded commit.
  let dispatcher;
  // @mara verifies ADR-BUNDLED-DOCS
  await verifyCase("the installed dispatcher's docs/ equals the checkout's", () => {
    dispatcher = dispatcherContents();
    const docs = path.join(installed, "node_modules", ...dispatcherName.split("/"));
    const problems = installedDocsProblems(docs, dispatcher.blobs);
    // With --registry, a checkout at another version is the likely cause. Its version is read only
    // now, and a failure to read it leaves the hint out.
    if (problems.length > 0 && options.registry !== undefined) {
      let checkout;
      try {
        checkout = workspace().version;
      } catch {
        // No hint.
      }
      if (checkout !== undefined && checkout !== version) {
        problems.push(
          `the checkout is at version ${checkout}, not ${version}: run from a checkout of ${version}'s commit`,
        );
      }
    }
    return {
      problem: problems.length > 0 ? problems.join("; ") : undefined,
      details: `  compared: ${path.join(docs, "docs")} with docs/ at HEAD of ${root}\n`,
    };
  });

  if (options.registry === undefined) {
    for (const [tarball, files, blobs] of [
      [tarballs.dispatcher, dispatcher?.files, dispatcher?.blobs],
      [tarballs.native, nativeFiles],
    ]) {
      await verifyCase(`the file list of ${path.basename(tarball)}`, () => {
        if (files === undefined) {
          throw new Error("the checkout's docs/ could not be read; see the case above");
        }
        const { problems, command, output } = tarballProblems(tarball, files, blobs);
        return {
          problem: problems.length > 0 ? problems.join("; ") : undefined,
          details: `  command: ${command}\n  stdout:\n${indent(output)}`,
        };
      });
    }
  }

  if (platform.libc === "glibc") {
    for (const name of ["mara", "souffle", "mara.node"]) {
      await verifyCase(`bin/${name} needs no GLIBC_ version above ${minimumGlibc}`, () => {
        const file = path.join(nativeDirectory, "bin", name);
        const symbols = execFileSync("objdump", ["-T", file], {
          encoding: "utf8",
          maxBuffer: 256 * 1024 * 1024,
        });
        const newer = (line) =>
          (line.match(/GLIBC_\d+(\.\d+)*/g) ?? []).some(
            (name) => compareVersions(name.slice(6), minimumGlibc) > 0,
          );
        const lines = symbols.split("\n").filter(newer);
        return {
          problem:
            lines.length > 0
              ? `${lines.length} symbols need a GLIBC_ version above ${minimumGlibc}`
              : undefined,
          details:
            `  command: objdump -T ${file}\n` +
            `  stdout, the lines that name a GLIBC_ version above ${minimumGlibc}:\n` +
            indent(`${lines.join("\n")}\n`),
        };
      });
    }
  }

  if (options.registry === undefined) {
    await verifyStagedNpx(environment, project, directDiagnostics, sameAsPrinted, checkDaemon);
  }
}

try {
  await main();
} catch (error) {
  report("setup", error.message);
}
if (failures.length > 0) {
  process.stdout.write(`\n${failures.length} failed; the files are in ${work}\n`);
  process.exitCode = 1;
} else {
  rmSync(work, { recursive: true, force: true });
  process.stdout.write("\nevery case passed\n");
}
rmSync(runtimeDirectory, { recursive: true, force: true });
