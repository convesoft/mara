// Send every document operation to the Node library, embedded and through the daemon, to Chromium
// through the daemon and to a browser workspace, and compare each answer and the files it leaves
// with direct CLI calls on independent project copies. It is a module of its own because this
// one case takes longer than all of `parity.test.ts`, and nextest runs the two side by side.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { beforeAll, describe, test } from "vitest";

import { agentWork } from "../support/agent-work.ts";
import { NO_WORK, copy, encode, filesOf, fixture, requireSouffle } from "../support/hosts.ts";
import {
  clientEnv,
  daemon,
  daemonsOfTest,
  install,
  pathWithoutMara,
  startClient,
  status,
  typecheck,
  waitFor,
} from "../support/library.ts";
import {
  type Host,
  Lockstep,
  type Printed,
  diskHost,
  printedModule,
  toolList,
  workspaceHost,
} from "../support/lockstep.ts";
import { browserTools, emptyDir, maraBin, paritySuite } from "../support/parity.ts";

const served = (name: string) => !browserTools[name].inProcess;

/**
 * The daemon's `served` rose by `count` across each call, under the same process. With
 * `nonExecutable`, `mara` cannot be executed while the call runs.
 */
function servedBy(mara: string, pid: number, { nonExecutable = false } = {}): Host["served"] {
  return {
    before: () => {
      const now = status(mara);
      assert.equal(now.pid, pid);
      if (nonExecutable) {
        chmodSync(mara, 0o644);
      }
      return now.served;
    },
    after: (before, count, shown) => {
      if (nonExecutable) {
        chmodSync(mara, 0o755);
      }
      const now = status(mara);
      assert.equal(now.pid, pid);
      assert.equal(now.served - before, count, `${shown}: the requests the daemon answered`);
    },
  };
}

function checkPrintedTypes(printed: Printed[]) {
  // Only the declarations: an installation without the native package's files would do.
  const dir = emptyDir("printed");
  const { dispatcher } = install(dir, { binary: false, addon: false });
  assert.ok(dispatcher);
  writeFileSync(join(dir, "printed.ts"), printedModule(printed));
  typecheck(dir, "printed.ts");
}

describe("the Node and browser hosts answer as CLI direct mode", { timeout: 1_800_000 }, () => {
  const corpus = fixture("corpus");
  const roots: Record<string, string> = {};
  const { node, listening, page } = paritySuite(() => [roots.http]);

  beforeAll(() => {
    roots.direct = copy(corpus.root);
    roots.embedded = copy(corpus.root);
    roots.daemon = copy(corpus.root);
    roots.http = copy(corpus.root);
  });

  test("each document operation gives the CLI result and files on all four hosts", async () => {
    requireSouffle();
    const { url, token } = await listening();
    const browserPage = await page();
    const httpPid = status(maraBin).pid;
    assert.deepEqual(await browserPage.harness("connect", url, token, roots.http), {});
    const supplied = filesOf(roots.direct);
    assert.deepEqual(await browserPage.harness("create", encode(supplied)), {});
    // The Rust operation table rejects unavailable operations before checking arguments.
    for (const name of Object.keys(browserTools)) {
      const { error } = await browserPage.harness("run", name, [1], { debugStats: true });
      assert.equal(error?.code, served(name) ? "invalid-argument" : "unavailable-operation", name);
      assert.deepEqual(error.stats, NO_WORK, name);
    }

    const { embedded, through } = await node();
    daemon(through.mara, ["start"]);
    // The session of the daemon client's copy, opened by a CLI read of the package.
    const opened = spawnSync(through.mara, ["--format", "json", "item", "list", "--limit", "1"], {
      cwd: roots.daemon,
      env: clientEnv(),
      encoding: "utf8",
    });
    assert.equal(opened.status, 0, opened.stderr);
    await waitFor("the daemon's session", () =>
      status(through.mara).sessions.includes(roots.daemon) ? true : undefined,
    );
    const pid = status(through.mara).pid;
    const embeddedClient = startClient(embedded, {
      options: { project: roots.embedded, noDaemon: true },
      env: clientEnv({ PATH: pathWithoutMara() }),
    });
    const daemonClient = startClient(through, { options: { project: roots.daemon } });
    try {
      const { mtimeMs, size } = statSync(through.mara);
      const lockstep = new Lockstep(roots.direct, [
        diskHost("embedded", roots.embedded, (name, args) => embeddedClient.run(name, args)),
        diskHost("through the daemon", roots.daemon, (name, args) => daemonClient.run(name, args), {
          served: servedBy(through.mara, pid, { nonExecutable: true }),
        }),
        diskHost("Chromium through the daemon", roots.http, (name, args) => browserPage.harness("daemonRun", name, args), {
          served: servedBy(maraBin, httpPid),
        }),
        workspaceHost("browser workspace", browserPage, supplied),
      ]);
      await agentWork(lockstep);
      checkPrintedTypes(lockstep.printed);

      const tools = toolList(roots.direct).map((tool) => tool.name);
      const documentOperations = tools.filter(served);
      assert.deepEqual([...lockstep.sent].sort(), documentOperations.sort(), "the operations sent");

      // Every operation with an undeclared option: rejected before it runs.
      for (const name of tools) {
        for (const client of [embeddedClient, daemonClient]) {
          const before = status(through.mara).served;
          const answer = await client.run(name, { undeclared: "x" });
          assert.equal(answer.promised, true, name);
          assert.equal(answer.error?.code, "invalid-argument", `${name}: ${JSON.stringify(answer)}`);
          assert.equal(answer.error.maraError, true, name);
          assert.equal(status(through.mara).served, before, `${name}: the daemon ran it`);
        }
      }
      const unchangedBinary = statSync(through.mara);
      assert.deepEqual([unchangedBinary.mtimeMs, unchangedBinary.size], [mtimeMs, size]);
    } finally {
      chmodSync(through.mara, 0o755);
      await embeddedClient.close();
      await daemonClient.close();
    }
    assert.equal(status(through.mara).pid, pid, "the package's daemon is the one that served");
    assert.ok(daemonsOfTest().includes(pid));
  });
});
