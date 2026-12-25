// Browser queries over long chains of joins: Soufflé's worker returns the CLI's rows in one run, and
// the workspace keeps its edits. `limits.test.ts` validates with such a chain. nextest runs the two
// modules side by side, because the chains take most of their time.

import assert from "node:assert/strict";
import { describe, test } from "vitest";

import { browserSuite, cli, cliStats } from "../support/hosts.ts";
import { CHAIN_LIMIT, admitted, bothSeverities, declare, edit } from "../support/programs.ts";
import { Compared } from "../support/workspace.ts";

describe("an evaluation stopped in Soufflé's worker loses nothing of the workspace", { timeout: 300_000 }, () => {
  const suite = browserSuite({ souffle: true });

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
});
