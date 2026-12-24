import path from "node:path";
import { configDefaults, defineConfig } from "vitest/config";

// Only scripts/test-evidence.mjs sets the variable, to a file in a new directory. So no other run
// replaces that report, and none is there to remove first, as the `test` target does for the usual one.
const report =
  process.env.MARA_NPM_TEST_REPORT ||
  path.join(import.meta.dirname, "../../target/vitest/mara-npm.json");

export default defineConfig({
  root: import.meta.dirname,
  test: {
    include: ["tests/*.test.ts"],
    // The tests run npm, Cargo, Git and Nx. Node's runner set no limit either.
    testTimeout: 0,
    hookTimeout: 0,
    // `mara` fits each case to its test by the line.
    includeTaskLocation: true,
    reporters: [...configDefaults.reporters, ["json", { outputFile: report }]],
  },
});
