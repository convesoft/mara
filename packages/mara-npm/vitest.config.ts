import path from "node:path";
import { configDefaults, defineConfig } from "vitest/config";

export default defineConfig({
  root: import.meta.dirname,
  test: {
    include: ["tests/*.test.ts"],
    // The tests run npm, Cargo, Git and Nx. Node's runner set no limit either.
    testTimeout: 0,
    hookTimeout: 0,
    // `mara` fits each case to its test by the line.
    includeTaskLocation: true,
    reporters: [
      ...configDefaults.reporters,
      ["json", { outputFile: path.join(import.meta.dirname, "../../target/vitest/mara-npm.json") }],
    ],
  },
});
