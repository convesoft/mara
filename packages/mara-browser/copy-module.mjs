// `dev browser` (`crates/dev.toml`): copies the WebAssembly module that `mara-wasm` built into
// this folder for the host tests, with Soufflé's module that `souffle/dev.toml` built, and the
// operations' types of the Node library, which the folder shares. `dev pack-dispatcher` packs the
// same builds from where they were built.

import { execFileSync } from "node:child_process";
import { copyFileSync } from "node:fs";
import path from "node:path";
import { targetDirectoryProblem } from "../mara-npm/scripts/target-directory.mjs";

const root = path.resolve(import.meta.dirname, "../..");
const metadata = JSON.parse(
  execFileSync("cargo", ["metadata", "--format-version", "1", "--no-deps", "--locked"], {
    cwd: root,
    encoding: "utf8",
    maxBuffer: 64 << 20,
  }),
);
const problem = targetDirectoryProblem(
  root,
  metadata.target_directory,
  "Build the browser package",
);
if (problem !== undefined) {
  console.error(`dev browser: ${problem}`);
  process.exit(1);
}
const target = path.join(root, "target");
const packageDir = path.join(root, "packages", "mara-browser");
copyFileSync(
  path.join(target, "wasm32-unknown-unknown", "release", "mara_wasm.wasm"),
  path.join(packageDir, "mara.wasm"),
);
copyFileSync(
  path.join(root, "packages", "mara-npm", "lib", "operations.d.ts"),
  path.join(packageDir, "operations.d.ts"),
);
for (const name of ["souffle.js", "souffle.wasm"]) {
  copyFileSync(path.join(target, "souffle-2.5-wasm", name), path.join(packageDir, name));
}
