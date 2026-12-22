import { defineConfig } from "vitest/config";
import type { Reporter } from "vitest/node";

// Vitest passes a file whose tests are all skipped.
const someTestRan: Reporter = {
  onTestRunEnd(modules) {
    const tests = modules.flatMap((module) => [...module.children.allTests()]);
    if (tests.every((test) => test.result().state === "skipped")) {
      console.error("no test ran");
      process.exitCode = 1;
    }
  },
};

// `hosts/node.rs` starts each file on its own.
export default defineConfig({
  root: import.meta.dirname,
  test: {
    include: ["**/*.test.ts"],
    // A forgotten `.only` would leave out tests of a file that then passes.
    allowOnly: false,
    // The files of the checkout stay as they are.
    cache: false,
    maxWorkers: 1,
    // Tests and suites that need a limit set their own, for each test. A hook starts a browser or
    // stops daemons.
    testTimeout: 0,
    hookTimeout: 300_000,
    reporters: ["verbose", someTestRan],
  },
});
