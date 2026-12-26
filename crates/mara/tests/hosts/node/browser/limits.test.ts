// Browser evaluation deadlines: at the time limit the workspace's worker
// terminates Soufflé's worker, which holds nothing of the workspace. The workspace keeps every
// unexported edit, and the next request works. After a conversion fault the same worker runs
// the corrected input. The time limit also stops a load of Soufflé's module that does not end,
// and a Soufflé worker that cannot be started is a fault of each run.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { describe, test } from "vitest";

import {
  type Json,
  type Page,
  browserSuite,
  cli,
  cliStats,
  env,
  openPage,
} from "../support/hosts.ts";
import { LONG, PROGRAMS_LINE, admitted, bothSeverities, config, declare, onlyFault } from "../support/programs.ts";
import { Compared } from "../support/workspace.ts";

/**
 * Seconds for the long chains of joins, which end after about 3 s on an idle machine. Their tests
 * compare results, not the limit, whose default of 10 s of wall time a busy machine can exceed.
 */
const CHAIN_LIMIT = 60;

/** Waits until `holds()` is true, at most `ms`. */
async function until(holds: () => boolean, ms = 10_000) {
  const end = Date.now() + ms;
  while (!holds() && Date.now() < end) {
    await sleep(20);
  }
  return holds();
}

/** Unexported edits of `workspace`: an item that Mara writes and a document that the caller writes. */
async function edit(workspace: Compared) {
  await workspace.request("item_create", {
    type: "requirement",
    path: "docs/a.mara.md",
    title: "Kept",
    field: ["status=draft"],
    body: "An edit that no evaluation may lose.",
  });
  await workspace.write("docs/notes.mara.md", "# Notes\n\nWritten by the caller.\n");
}

/** `project validate` of `workspace` must stop at the time limit of 1 s, its only fault. */
async function stopsAtTheLimit(workspace: Compared) {
  const started = Date.now();
  const fault = onlyFault(await workspace.browser("project_validate"));
  const elapsed = Date.now() - started;
  assert.ok(elapsed >= 1000 && elapsed < 10_000, `${elapsed} ms`);
  assert.deepEqual([fault.path, fault.line], [".mara/config.toml", PROGRAMS_LINE]);
  assert.match(fault.message, /time limit of 1 s/);
}

/**
 * A workspace on `page` with unexported edits and a program whose only fault has a message that
 * matches `expected`, and its change set before that evaluation.
 */
async function faulted(page: Page, expected: RegExp) {
  const workspace = await Compared.create(page, "programs");
  await edit(workspace);
  await declare(workspace, admitted(""), bothSeverities("p.dl", "bad"));
  const before = await workspace.export();
  const fault = onlyFault(await workspace.browser("project_validate"));
  assert.deepEqual([fault.path, fault.line], [".mara/config.toml", PROGRAMS_LINE]);
  assert.match(fault.message, expected);
  return { workspace, before };
}

describe("an evaluation stopped in Soufflé's worker loses nothing of the workspace", { timeout: 300_000 }, () => {
  const suite = browserSuite({ souffle: true });

  test("at the time limit Soufflé's worker is terminated, the edits are kept and the next requests work", async () => {
    const workspace = await Compared.create(suite.page, "programs");
    await edit(workspace);
    await declare(workspace, LONG, bothSeverities("p.dl", "bad"), { timeLimit: 1 });
    const before = await workspace.export();
    await stopsAtTheLimit(workspace);
    const souffle = suite.page.souffleWorkers();
    assert.equal(souffle.length, 1, JSON.stringify(souffle));
    assert.ok(await until(() => souffle[0].closed), "Soufflé's worker was not terminated");
    assert.deepEqual(await workspace.export(), before);
    await workspace.request("item_list");
    // A program that ends: another Soufflé worker evaluates it.
    await declare(workspace, admitted(""), bothSeverities("p.dl", "bad"));
    const validated = await workspace.request("project_validate");
    assert.equal(validated.diagnostics.filter((d: Json) => d.code === "as-error").length, 2, JSON.stringify(validated));
    assert.equal(suite.page.souffleWorkers().length, 2);
    await workspace.sameFiles();
  });

  for (const shape of ["connected", "disconnected"]) {
    test(`a ${shape} chain of joins returns the CLI rows in one run and keeps the edits`, async () => {
      const workspace = await Compared.create(suite.page, "programs");
      await edit(workspace);
      const workers = suite.page.souffleWorkers().length;
      const args = { name: "as-query" };
      const rule = shape === "connected" ? "bad(x0) :- " : 'bad(m) :- item(m, _, _, "accepted", _, _), ';
      const count = shape === "connected" ? 800 : 1000;
      for (const operator of ["=", "!="]) {
        const hops = Array.from({ length: count }, (_, i) => `hop(x${i}, x${i + 1})`);
        const program =
          '.include "mara.dl"\n.decl hop(a: Mid, b: Mid)\nhop(m, m) :- item(m, _, _, "accepted", _, _).\n' +
          `.decl bad(m: Mid)\n${rule}${hops.join(", ")}, x0 ${operator} x${count}.\n`;
        await declare(workspace, program, bothSeverities("p.dl", "bad"), { timeLimit: CHAIN_LIMIT });
        const before = await workspace.export();
        const evaluated = await workspace.browser("query_execute", args, { debugStats: true });
        const expected = cli(workspace.root, "query_execute", args);
        assert.equal(expected.status, 0, JSON.stringify(expected));
        assert.equal(expected.json.rows.length, operator === "=" ? 2 : 0);
        assert.deepEqual(
          evaluated.result,
          expected.json,
          `${shape}, ${count} joins, x0 ${operator} x${count}: ${JSON.stringify(evaluated.error)}`,
        );
        assert.deepEqual([evaluated.stats.program_runs, evaluated.stats.subprocess_spawns], [1, 0]);
        const native = cliStats(workspace.root, "query_execute", args);
        assert.deepEqual([native.program_runs, native.subprocess_spawns], [1, 1]);
        assert.deepEqual(await workspace.export(), before);
      }
      await declare(workspace, admitted(""), bothSeverities("p.dl", "bad"));
      const next = await workspace.request("query_execute", args);
      assert.equal(next.rows.length, 2);
      assert.deepEqual(suite.page.souffleWorkers().slice(workers).map((worker) => worker.closed), [false]);
      await workspace.sameFiles();
    });
  }

  test("a thousand numeric joins produce both validation diagnostics and keep the edit", async () => {
    const workspace = await Compared.create(suite.page, "programs");
    await workspace.request("item_update", { item: "NEED-ONE", field: ["status=draft"] });
    const hops = Array.from({ length: 1000 }, (_, i) => `hop(x${i}, x${i + 1})`);
    const program =
      admitted(`, ${hops.join(", ")}, x0 = 0, x1000 = 0`) + ".decl hop(a: number, b: number)\nhop(0, 0).\n";
    await declare(workspace, program, bothSeverities("p.dl", "bad"), { timeLimit: CHAIN_LIMIT });
    const before = await workspace.export();
    const validated = await workspace.browser("project_validate", {}, { debugStats: true });
    const expected = cli(workspace.root, "project_validate");
    assert.deepEqual(expected.json.diagnostics.map((d: Json) => d.code).sort(), ["as-error", "as-warning"]);
    assert.deepEqual(validated.result, expected.json);
    assert.deepEqual([validated.stats.program_runs, validated.stats.subprocess_spawns], [1, 0]);
    const native = cliStats(workspace.root, "project_validate");
    assert.deepEqual([native.program_runs, native.subprocess_spawns], [1, 1]);
    assert.deepEqual(await workspace.export(), before);
    await declare(workspace, admitted(""), bothSeverities("p.dl", "bad"));
    await workspace.request("project_validate");
    await workspace.sameFiles();
  });

  test("a successful disconnected join stops its scan before the next conversion", async () => {
    const workspace = await Compared.create(suite.page, "programs");
    // The second tuple faults if the first lookup did not end the scan.
    const program = (first: string) =>
      admitted(", pick(i, v), lookup(i, x), to_number(v) = x") +
      `.decl pick(i: number, v: symbol)\npick(0, "${first}").\npick(1, "bad").\n` +
      ".decl lookup(i: number, x: number)\nlookup(0, 0).\nlookup(1, 1).\n";
    await declare(workspace, program("2"), bothSeverities("p.dl", "bad"));
    const fault = onlyFault({ result: await workspace.request("project_validate") });
    assert.match(fault.message, /to_number\("bad"\)/);
    await declare(workspace, program("0"), bothSeverities("p.dl", "bad"));
    const next = await workspace.request("query_execute", { name: "as-query" });
    assert.equal(next.rows.length, 2);
  });

  test("a conversion fault keeps edits and the same worker evaluates the corrected field", async () => {
    const workspace = await Compared.create(suite.page, "programs");
    await edit(workspace);
    const program = '.include "mara.dl"\n.decl bad(m: Mid)\nbad(m) :- field(m, "owner", v), to_number(v) > 0.\n';
    await declare(workspace, program, bothSeverities("p.dl", "bad"));
    const before = await workspace.export();
    const workers = suite.page.souffleWorkers().length;
    const validated = await workspace.browser("project_validate", {}, { debugStats: true });
    const fault = onlyFault(validated);
    assert.deepEqual([fault.path, fault.line], [".mara/rules/p.dl", 3]);
    assert.match(fault.message, /to_number\("abc"\)/);
    assert.deepEqual([validated.stats.program_runs, validated.stats.subprocess_spawns], [1, 0]);
    const native = cliStats(workspace.root, "project_validate");
    assert.deepEqual([native.program_runs, native.subprocess_spawns], [1, 1]);
    assert.deepEqual(await workspace.export(), before);
    await workspace.request("item_list");
    await workspace.request("item_update", { item: "REQ-A", field: ["owner=0"] });
    const corrected = await workspace.request("project_validate");
    assert.equal(corrected.valid, true, JSON.stringify(corrected));
    const started = suite.page.souffleWorkers().slice(workers);
    assert.deepEqual(
      started.map((state) => state.closed),
      [false],
      "one Soufflé worker ran both evaluations",
    );
    await workspace.sameFiles();
  });

  for (const [failure, rejection, expected] of [
    ["out of memory", 'Promise.reject(new RangeError("Out of memory: wasm memory"))', /memory limit of 1024 MiB/],
    ["missing imports", "instantiate(module, {})", /Soufflé's worker failed: .*Import/],
  ] as const) {
    test(`Soufflé instantiation fails with ${failure} and the next evaluation works`, async () => {
      // Fail only the first instantiation in the real worker. The next run uses the same compiled module.
      suite.server.answer("/package/souffle-worker.js", (response) => {
        response.writeHead(200, { "content-type": "text/javascript; charset=utf-8" });
        response.write(`
          const instantiate = WebAssembly.instantiate;
          WebAssembly.instantiate = (module) => {
            WebAssembly.instantiate = instantiate;
            return ${rejection};
          };
        `);
        response.end(readFileSync(join(env("MARA_BROWSER_PACKAGE"), "souffle-worker.js")));
      });
      const fresh = await openPage(suite.browser, suite.server);
      try {
        const { workspace, before } = await faulted(fresh, expected);
        assert.deepEqual(await workspace.export(), before);
        await workspace.request("project_validate");
        await workspace.sameFiles();
      } finally {
        suite.server.answer("/package/souffle-worker.js", null);
        await fresh.close();
      }
    });
  }

  test("an output that cannot be read after exit status 0 is a fault that names it; the next evaluation works", async () => {
    // The real module, whose first instance cannot read a file through the filesystem's own API.
    suite.server.answer("/package/real-souffle.js", (response) => {
      response.writeHead(200, { "content-type": "text/javascript; charset=utf-8" });
      response.end(readFileSync(join(env("MARA_BROWSER_PACKAGE"), "souffle.js")));
    });
    suite.server.answer("/package/souffle.js", (response) => {
      response.writeHead(200, { "content-type": "text/javascript; charset=utf-8" });
      response.end(`
        import create from "./real-souffle.js";
        let failing = true;
        export default (instance) => {
          if (failing) {
            failing = false;
            instance.preRun.push(({ FS }) => {
              FS.readFile = () => {
                throw new FS.ErrnoError(29);
              };
            });
          }
          return create(instance);
        };
      `);
    });
    const fresh = await openPage(suite.browser, suite.server);
    try {
      const { workspace, before } = await faulted(
        fresh,
        /Soufflé's worker failed: cannot read Soufflé's output \/run\/out\/\S+: error 29 of the in-memory filesystem/,
      );
      assert.deepEqual(await workspace.export(), before);
      await workspace.request("project_validate");
      await workspace.sameFiles();
    } finally {
      suite.server.answer("/package/souffle.js", null);
      suite.server.answer("/package/real-souffle.js", null);
      await fresh.close();
    }
  });

  test("a load of Soufflé's module that does not end stops at the time limit; the workspace goes on", async () => {
    // The server never answers the module: its worker waits for it.
    suite.server.answer("/package/souffle.wasm", () => {});
    const fresh = await openPage(suite.browser, suite.server);
    try {
      const workspace = await Compared.create(fresh, "programs");
      await edit(workspace);
      const entries = bothSeverities("p.dl", "bad");
      await declare(workspace, admitted(""), entries, { timeLimit: 1 });
      const before = await workspace.export();
      await stopsAtTheLimit(workspace);
      assert.deepEqual(await workspace.export(), before);
      suite.server.answer("/package/souffle.wasm", null);
      // The recovery request must download and compile the module on a cold worker.
      await workspace.write(".mara/config.toml", config(entries));
      const validated = await workspace.request("project_validate");
      assert.equal(validated.diagnostics.filter((d: Json) => d.code === "as-error").length, 2, JSON.stringify(validated));
      await workspace.sameFiles();
    } finally {
      suite.server.answer("/package/souffle.wasm", null);
      await fresh.close();
    }
  });

  test("a Soufflé worker that cannot be started is a fault of each run; the workspace goes on", async () => {
    // The workspace's worker may start no worker: its own policy forbids them.
    suite.server.answer("/package/worker.js", (response) => {
      response.writeHead(200, {
        "content-type": "text/javascript; charset=utf-8",
        "content-security-policy": "worker-src 'none'",
      });
      response.end(readFileSync(join(env("MARA_BROWSER_PACKAGE"), "worker.js")));
    });
    const fresh = await openPage(suite.browser, suite.server);
    try {
      const { workspace, before } = await faulted(fresh, /Soufflé's worker/);
      const failed = await workspace.browser("query_execute", { name: "as-query" });
      assert.equal(failed.error?.code, "program-failed", JSON.stringify(failed));
      assert.deepEqual(await workspace.export(), before);
      await workspace.request("item_list");
    } finally {
      suite.server.answer("/package/worker.js", null);
      await fresh.close();
    }
  });
});
