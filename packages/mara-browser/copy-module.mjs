// `nx run mara-browser:build`: copies the WebAssembly module that `mara-wasm:build` wrote into
// this folder for the host tests, with Soufflé's module that `cargo-workspace:souffle-wasm` built
// (ADR-NX-RUST-TASKS), and the operations' types of the Node library, which the folder shares.
// `mara-npm:pack-dispatcher` packs the same builds from where they were built.

import { execFileSync } from "node:child_process";
import { copyFileSync } from "node:fs";
import { join } from "node:path";
import { targetDirectoryProblem } from "../mara-npm/scripts/target-directory.mjs";

const root = process.cwd();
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
  console.error(`mara-browser:build: ${problem}`);
  process.exit(1);
}
const target = join(root, "target");
const packageDir = join(root, "packages", "mara-browser");
copyFileSync(
  join(target, "wasm32-unknown-unknown", "release", "mara_wasm.wasm"),
  join(packageDir, "mara.wasm"),
);
copyFileSync(
  join(root, "packages", "mara-npm", "lib", "operations.d.ts"),
  join(packageDir, "operations.d.ts"),
);
for (const name of ["souffle.js", "souffle.wasm"]) {
  copyFileSync(join(target, "souffle-2.5-wasm", name), join(packageDir, name));
}
