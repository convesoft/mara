#!/usr/bin/env node
// Verify the installation on the host's platform: run `tests/install/verify-install.test.ts` with
// Vitest.
//
//   verify-install.mjs [--tarballs <dir>]   the packed dispatcher and native package in <dir>,
//                                           by default dist/npm of the workspace
//   verify-install.mjs --registry <version> @convesoft/mara@<version> from the npm registry
//
// Both compare the installed dispatcher's `docs/` with the files that Git tracks under `docs/` at
// the checkout's HEAD, so they run from a checkout of the packed commit whose `docs/` Git reports
// clean: with --registry, the commit of that version.
//
// It writes Vitest's JSON report to dist/verify-install.json, which `mara` reads as test results,
// and exits 1 if a case or the setup fails. It then keeps the installed files.

import { mkdtempSync, realpathSync, rmSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import { parseArgs } from "node:util";
import { startVitest } from "vitest/node";
import { project, root } from "./packages.mjs";

const { values: options } = parseArgs({
  options: { tarballs: { type: "string" }, registry: { type: "string" } },
});
if (options.tarballs !== undefined && options.registry !== undefined) {
  console.error("verify-install.mjs: give --tarballs or --registry, not both");
  process.exit(2);
}

// The report of an earlier run must not stand for a run that ends before it writes its own.
const report = path.join(root, "dist", "verify-install.json");
rmSync(report, { force: true });

const work = realpathSync(mkdtempSync(path.join(os.tmpdir(), "mara-verify-")));
// The daemon's socket lies under `XDG_RUNTIME_DIR`, so that directory sits directly in the
// temporary directory, where its path is shortest; `mkdtemp` makes it with mode 0700.
const runtimeDirectory = mkdtempSync(path.join(os.tmpdir(), "mr-"));
let passed = false;
try {
  const vitest = await startVitest([], {
    // No configuration file: Vitest would write a compiled copy into `node_modules`.
    config: false,
    root: project,
    include: ["tests/install/*.test.ts"],
    watch: false,
    cache: false,
    maxWorkers: 1,
    // npm and the commands of the cases have limits of their own.
    testTimeout: 0,
    hookTimeout: 0,
    reporters: ["verbose", "json"],
    outputFile: { json: report },
    // `mara` fits each case to its test by the line.
    includeTaskLocation: true,
    provide: {
      verification: {
        registry: options.registry ?? null,
        tarballs: path.resolve(options.tarballs ?? path.join(root, "dist", "npm")),
        work,
        runtimeDirectory,
      },
    },
  });
  await vitest.close();
  // Vitest sets the exit code when a test, a hook or the run itself fails.
  passed = !process.exitCode;
} finally {
  rmSync(runtimeDirectory, { recursive: true, force: true });
  if (passed) {
    rmSync(work, { recursive: true, force: true });
  } else {
    process.exitCode ||= 1;
    console.log(`\nThe verification failed. Its files are in ${work}`);
  }
}
