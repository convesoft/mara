// The setup of the modules that compare the Node library and Chromium's pages with CLI direct mode:
// the library's installations, a daemon that listens for the pages, and the pages.

import assert from "node:assert/strict";
import { chmodSync, mkdirSync, mkdtempSync } from "node:fs";
import { join } from "node:path";
import type { Browser } from "playwright";
import { afterAll, beforeAll } from "vitest";

import { type Page, type Server, env, launchBrowser, openPage, startServer, testDir } from "./hosts.ts";
import { daemon, install, stopDaemons } from "./library.ts";
import { tools } from "../../../../../../packages/mara-browser/daemon.js";

/** The operations that the browser's daemon client declares, by MCP tool name. */
export const browserTools: Record<
  string,
  { arguments: string[]; options: Record<string, string>; required?: string[]; inProcess?: boolean }
> = tools;

/** The build's `mara`, whose daemon listens for the test's pages: no case of it needs the addon. */
export const maraBin = env("MARA_BIN");

export function emptyDir(name: string) {
  const parent = join(testDir, "empty");
  mkdirSync(parent, { recursive: true });
  return mkdtempSync(join(parent, `${name}-`));
}

/** `make()` once, on the first call; its failure fails every later call too. */
function once<T>(make: () => T) {
  let made: T | undefined;
  return () => (made ??= make());
}

/**
 * Starts a server before the tests of the `describe` that calls it. Its functions start the rest
 * for the first case that needs it, and after the tests everything ends. `projects` names the
 * projects that the pages may open through the daemon.
 */
export function paritySuite(projects: () => string[]) {
  const servers: Server[] = [];
  const pages: Page[] = [];
  let browser: Browser | undefined;

  const serve = async () => {
    const server = await startServer();
    servers.push(server);
    return server;
  };
  /** A page of `on`, a server of the test, in Chromium, which loads the browser package. */
  const open = async (on: Server) => {
    browser ??= await launchBrowser();
    const page = await openPage(browser, on);
    pages.push(page);
    return page;
  };
  /** The Node library installed twice: without `mara`, and with a copy of its own. */
  const node = once(async () => ({
    embedded: install(emptyDir("embedded"), { binary: false }),
    through: install(emptyDir("daemon")),
  }));
  /** The listening daemon, of the build's `mara`, outside every project, for the first server's pages. */
  const listening = once(async () => {
    const listener = daemon(maraBin, [
      "start",
      "--http",
      "--allow-origin",
      servers[0].url,
      ...projects().flatMap((project) => ["--allow-project", project]),
    ]);
    assert.equal(typeof listener.token, "string", JSON.stringify(listener));
    return { url: `http://127.0.0.1:${listener.port}`, token: listener.token as string };
  });

  beforeAll(async () => {
    await serve();
  });

  afterAll(async () => {
    for (const page of pages) {
      await page.close();
    }
    await browser?.close();
    for (const server of servers) {
      await server.close();
    }
    const binaries = [maraBin];
    try {
      const { through } = await node();
      chmodSync(through.mara, 0o755);
      binaries.push(through.mara);
    } catch {
      // No installation: its daemon never ran.
    }
    await stopDaemons(binaries);
  });

  return {
    /** Another server, whose origin the daemon does not allow. */
    serve,
    open,
    node,
    listening,
    /** The page of the first server. */
    page: once(() => open(servers[0])),
  };
}
