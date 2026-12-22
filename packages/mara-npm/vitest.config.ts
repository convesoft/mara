import { defineConfig } from "vitest/config";

export default defineConfig({
  root: import.meta.dirname,
  test: {
    include: ["tests/*.test.ts"],
    // The tests run npm, Cargo, Git and Nx. Node's runner set no limit either.
    testTimeout: 0,
    hookTimeout: 0,
  },
});
