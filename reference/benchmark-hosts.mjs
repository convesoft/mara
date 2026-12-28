// Times the Node addon or the module of the browser workspace beside other builds of the same file,
// in any language (ADR-BENCHMARK-CLI, docs/performance.mara.md, Compare addons and browser modules).
//
//   dev benchmark addon [NAME=PATH...] [-- [--only CASE]... [--size ITEMS]...]
//   dev benchmark browser [NAME=PATH...] [-- [--only CASE]... [--size ITEMS]...]
//
// `mara` is the release build of this checkout. Each other addon needs its `mara` and `souffle`
// beside it, as the native package has them. Each other module runs in this checkout's browser
// package, with its workers and its Soufflé. Each build must first give the same answers and write
// the same files.

import assert from "node:assert/strict";
import { fork } from "node:child_process";
import fs from "node:fs";
import http from "node:http";
import os from "node:os";
import path from "node:path";
import { parseArgs } from "node:util";
import { launchBrowser } from "../crates/mara/tests/hosts/node/support/browser.mts";
import { LEAN_RUST } from "./cases.mjs";
import { cacheGrammars, changes, checkout, normalize, snapshot } from "./support.mjs";
import {
  environment,
  generate,
  median,
  named,
  peakMemory,
  remove,
  rounds,
  SAVED,
  scratchDirectory,
  settle,
  SIZES,
  withDaemon,
} from "./timing.mjs";

const DOCUMENT = "docs/area3/part3.mara.md";
/** Untimed calls before those of each round, in which V8 also optimizes a WebAssembly module. */
const WARM_UP = 3;
/** How many times the runs of a slower case a `quick` one has. */
const QUICK = 5;
const GET = { name: "get", args: { node: "REQ-3-2" } };
const READ_SAVED = { name: "get", args: { node: "RISK-3" } };
const OPERATIONS = {
  search: { name: "search", args: { query: "needle" } },
  list: { name: "item_list", args: { limit: 100 } },
  validate: { name: "project_validate", args: {} },
  grounding: { name: "query_view", args: { name: "grounding", id: ["REQ-3-6"] } },
};
const UPDATE = { name: "item_update", args: { item: "REQ-3-2", title: "A new title" } };

/**
 * The cases of each host. `load` times the first call of a new process or page with the loading,
 * `warm` calls the daemon, `saved` appends a line to the document before each call, and `restored`
 * gives it its first bytes again. A `quick` case takes a few milliseconds at most, so it has more
 * runs.
 */
const CASES = {
  addon: {
    load: { ...GET, load: true },
    get: GET,
    "get-warm": { ...GET, warm: true, quick: true },
    "get-after-edit": { ...READ_SAVED, warm: true, saved: true, quick: true },
    ...OPERATIONS,
    update: { ...UPDATE, restored: true },
  },
  browser: {
    load: { ...GET, load: true },
    get: { ...GET, quick: true },
    "get-after-edit": { ...READ_SAVED, saved: true, quick: true },
    search: { ...OPERATIONS.search, quick: true },
    list: { ...OPERATIONS.list, quick: true },
    // A workspace keeps what it derived, so without an edit these would only read it again.
    validate: { ...OPERATIONS.validate, saved: true },
    grounding: { ...OPERATIONS.grounding, saved: true },
    update: { ...UPDATE, restored: true, quick: true },
  },
};

/** The calls of one process or page. Only a line that differs each time proves a fresh answer. */
function calls(test, count, original) {
  return Array.from({ length: count }, (_, n) => ({
    name: test.name,
    args: test.args,
    direct: !test.warm,
    contents: test.saved ? `${original}\n${SAVED} ${n}\n` : test.restored ? original : undefined,
  }));
}

/** Runs addons, each in Node processes of its own. */
function addonHost(builds, scratch) {
  for (const [index, build] of builds.entries()) {
    build.addon = build.file;
    // Its executable serves as its daemon.
    build.file = path.join(path.dirname(build.addon), "mara");
    build.home = path.join(scratch, `home-${index}`);
    fs.mkdirSync(path.join(build.home, "run"), { recursive: true, mode: 0o700 });
  }
  const grammars = path.join(checkout, "crates/mara/tests/fixtures/grammars");
  const homes = builds.map(({ home }) => home);
  assert.equal(cacheGrammars(LEAN_RUST[".mara/config.toml"], grammars, homes), 1);

  const inChild = async (build, root, test, sent) => {
    const child = fork(path.join(import.meta.dirname, "addon-child.mjs"), [build.addon], {
      cwd: root,
      env: environment(build, test),
    });
    try {
      const answered = new Promise((resolve, reject) => {
        child.once("message", resolve);
        child.once("error", reject);
        child.once("exit", (code, signal) =>
          reject(new Error(`${build.name}: its Node process ended with ${code ?? signal}`)),
        );
      });
      child.send({ root, calls: sent });
      const answer = await answered;
      return { ...answer, memory: peakMemory(child.pid) };
    } finally {
      child.kill();
    }
  };
  return {
    async run(build, root, test, count) {
      const file = path.join(root, DOCUMENT);
      const original = fs.readFileSync(file, "utf8");
      const before = test.checked && snapshot(root);
      const sent = calls(test, count, original).map(({ contents, ...call }) => ({
        ...call,
        save: contents === undefined ? undefined : { file, contents },
      }));
      try {
        const result = test.warm
          ? await withDaemon(build, root, async (_, daemon) => {
              const answered = await inChild(build, root, test, sent);
              const { served } = await daemon("status");
              assert.ok(served >= count, `${build.name}: its calls did not reach the daemon`);
              return answered;
            })
          : await inChild(build, root, test, sent);
        return { ...result, files: test.checked && changes(before, snapshot(root)) };
      } finally {
        if (fs.readFileSync(file, "utf8") !== original) fs.writeFileSync(file, original);
      }
    },
    close() {},
  };
}

/** Runs modules in the browser package of this checkout, each in pages of its own. */
async function browserHost(builds, scratch) {
  const directory = path.join(checkout, "packages/mara-browser");
  const types = { ".js": "text/javascript", ".wasm": "application/wasm", ".json": "text/plain" };
  const server = http.createServer((request, response) => {
    // `/<index of the build>/<file of the package>` or `/projects/<size>.json`
    const [, first, name = ""] = request.url.match(/^\/([^/]+)\/([\w.-]+)$/) ?? [];
    const file =
      first === "projects"
        ? path.join(scratch, name)
        : name === "mara.wasm"
          ? builds[first]?.file
          : path.join(directory, name);
    const page = name === "page";
    if (!page && !(name && fs.existsSync(file))) return response.writeHead(404).end();
    response.writeHead(200, {
      "content-type": page ? "text/html" : types[path.extname(name)],
      // These isolate the page, which gives its clock a resolution of 5 µs instead of 100 µs.
      "cross-origin-opener-policy": "same-origin",
      "cross-origin-embedder-policy": "require-corp",
    });
    response.end(page ? "<!doctype html>" : fs.readFileSync(file));
  });
  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
  const browser = await launchBrowser();
  const origin = `http://127.0.0.1:${server.address().port}`;
  return {
    async run(build, root, test, count) {
      const project = path.join(scratch, `${path.basename(root)}.json`);
      if (!fs.existsSync(project)) {
        const names = fs.readdirSync(root, { recursive: true, withFileTypes: true });
        const files = names
          .filter((entry) => entry.isFile())
          .map((entry) => path.join(entry.parentPath, entry.name))
          .map((file) => [path.relative(root, file), fs.readFileSync(file, "utf8")]);
        fs.writeFileSync(project, JSON.stringify(files));
      }
      const context = await browser.newContext();
      try {
        const page = await context.newPage();
        await page.goto(`${origin}/${builds.indexOf(build)}/page`);
        return await page.evaluate(inPage, {
          project: `/projects/${path.basename(project)}`,
          document: DOCUMENT,
          calls: calls(test, count, fs.readFileSync(path.join(root, DOCUMENT), "utf8")),
          load: test.load,
        });
      } catch (error) {
        throw new Error(`${build.name}: ${error.message}`, { cause: error });
      } finally {
        await context.close();
      }
    },
    async close() {
      await browser.close();
      server.close();
    },
  };
}

/** Runs in the page. It uses the public functions of the package, so the workers count too. */
async function inPage({ project, document, calls, load }) {
  const encoder = new TextEncoder();
  const files = (await (await fetch(project)).json()).map(([path, text]) => ({
    path,
    contents: encoder.encode(text),
  }));
  const { createWorkspace } = await import(new URL("index.js", location.href).href);
  const loading = performance.now();
  const workspace = await createWorkspace(files);
  const times = [];
  const answers = [];
  for (const { name, args, contents } of calls) {
    if (contents !== undefined) await workspace.write(document, encoder.encode(contents));
    const start = load ? loading : performance.now();
    const answer = await workspace.run(name, args);
    times.push(performance.now() - start);
    answers.push(answer);
  }
  const decoder = new TextDecoder();
  const exported = (await workspace.export()).map(({ path, contents, base }) => [
    path,
    contents && decoder.decode(contents),
    base,
  ]);
  workspace.close();
  return { times, answers, files: exported };
}

/** Runs a case and fails unless every one of its calls succeeded and read the last edit. */
async function run(host, build, root, [name, test], count) {
  const result = await host.run(build, root, test, count);
  assert.equal(result.answers.length, count, `${build.name}: ${name} has missing answers`);
  for (const [n, answer] of result.answers.entries()) {
    const text = JSON.stringify(answer);
    assert.ok(!answer.failed, `${build.name}: ${name} failed: ${text}`);
    if (test.name === READ_SAVED.name && test.saved)
      assert.ok(text.includes(`${SAVED} ${n}`), `${build.name}: old answer`);
  }
  return result;
}

/** Fails unless each build answers and writes as the first one does. */
async function verify(host, builds, root, tests) {
  const supplied = JSON.stringify(snapshot(root));
  for (const [name, test] of tests) {
    let expected;
    for (const build of builds) {
      const count = test.load ? 1 : 2;
      const checked = { ...test, checked: true };
      const { answers, files } = await run(host, build, root, [name, checked], count);
      const actual = normalize(JSON.stringify([answers, files], null, 1), root, supplied);
      expected ??= actual;
      assert.equal(actual, expected, `${build.name}: wrong result of \`${name}\``);
    }
  }
}

async function main() {
  const { values, positionals } = parseArgs({
    allowPositionals: true,
    options: { only: { type: "string", multiple: true }, size: { type: "string", multiple: true } },
  });
  const [kind, ...others] = positionals;
  const own = {
    addon: "target/release/libmara_node.so",
    browser: "packages/mara-browser/mara.wasm",
  }[kind];
  assert.ok(own, "name a host, `addon` or `browser`");
  const builds = [
    { name: "mara", file: path.join(checkout, own) },
    ...others.map(named).map(([name, file]) => ({
      name,
      file: path.resolve(process.env.INIT_CWD ?? checkout, file),
    })),
  ];
  assert.equal(new Set(builds.map(({ name }) => name)).size, builds.length, "names must differ");
  for (const only of values.only ?? []) assert.ok(CASES[kind][only], `unknown case ${only}`);
  for (const size of values.size ?? []) assert.ok(SIZES[size], `sizes are ${Object.keys(SIZES)}`);
  const tests = Object.entries(CASES[kind]).filter(([name]) => values.only?.includes(name) ?? true);
  const sizes = Object.entries(SIZES).filter(([size]) => values.size?.includes(size) ?? true);
  const files = builds.map(({ file }) => file);
  for (const file of files) fs.accessSync(file);

  const scratch = scratchDirectory();
  // The profile of the browser goes there too.
  process.env.TMPDIR = scratch;
  let host;
  try {
    host = await { addon: addonHost, browser: browserHost }[kind](builds, scratch);
    const processor = `${os.cpus()[0].model}, ${os.availableParallelism()} threads`;
    console.log(`Node ${process.version}, ${processor}, load ${os.loadavg()[0].toFixed(2)}`);
    for (const [index, { name }] of builds.entries()) {
      const size = (fs.statSync(files[index]).size / 2 ** 20).toFixed(1);
      console.log(`${name}: ${files[index]}, ${size} MiB`);
    }
    const memory = kind === "addon";
    const plans = sizes.map(([size, runs]) => ({ size, runs, root: path.join(scratch, size) }));
    for (const { size, root } of plans) {
      generate(root, Number(size));
      await verify(host, builds, root, tests);
    }
    for (const { size, runs, root } of plans) {
      const count = rounds(builds.length);
      console.log(`\n${size} items, times in ms\n`);
      console.log(
        `| Case | Build | Runs | Median | Range |${memory ? " Memory of Node in MiB |" : ""} Time against mara |`,
      );
      console.log(`| --- | --- | --- | --- | --- |${memory ? " --- |" : ""} --- |`);
      for (const [name, test] of tests) {
        const measured = builds.map(() => ({ times: [], memory: [] }));
        // Every round sends the same calls, so each one must give the answers of the first.
        let expected;
        await settle(root);
        for (let round = 0; round < count; round++) {
          for (let turn = 0; turn < builds.length; turn++) {
            const index = (turn + round) % builds.length;
            // A module loads once in a process or page, so each run of `load` has its own.
            const parts = test.load ? runs : 1;
            for (let part = 0; part < parts; part++) {
              const calls = test.load ? 1 : WARM_UP + (test.quick ? QUICK * runs : runs);
              const result = await run(host, builds[index], root, [name, test], calls);
              const answers = JSON.stringify(result.answers);
              expected ??= answers;
              assert.equal(
                answers,
                expected,
                `${builds[index].name}: wrong answer in a timed run of \`${name}\``,
              );
              measured[index].times.push(...result.times.slice(test.load ? 0 : WARM_UP));
              measured[index].memory.push(result.memory);
            }
          }
        }
        const reference = median(measured[0].times);
        for (const [index, { times, memory: peaks }] of measured.entries()) {
          const cells = [
            `\`${name}\``,
            builds[index].name,
            times.length,
            median(times).toFixed(2),
            `${Math.min(...times).toFixed(2)} to ${Math.max(...times).toFixed(2)}`,
            ...(memory ? [median(peaks).toFixed(1)] : []),
            `${(median(times) / reference).toFixed(2)}×`,
          ];
          console.log(`| ${cells.join(" | ")} |`);
        }
      }
    }
  } finally {
    await host?.close();
    remove(scratch);
  }
}

await main();
