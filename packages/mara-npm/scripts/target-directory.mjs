// The check of Cargo's target directory that `pack.mjs dispatcher` and
// `packages/mara-browser/copy-module.mjs` share. Both scripts read the built WebAssembly module
// from `target/` of the workspace. When Cargo writes elsewhere, through `CARGO_TARGET_DIR` or
// `build.target-dir`, the module in `target/` may be older than this build, so both refuse
// (mara-6z7bjs).

import { realpathSync } from "node:fs";
import path from "node:path";

// A path with its symbolic links resolved, or as it is where it does not exist. It is not normalized:
// a `..` after a symbolic link leads elsewhere than the text of the path says.
function real(file) {
  try {
    return realpathSync(file);
  } catch {
    return file;
  }
}

// Why the module cannot be taken when Cargo writes to `targetDirectory`, or undefined when that is
// `target/` of the workspace at `root`. `action` is what to do again without the redirection.
export function targetDirectoryProblem(root, targetDirectory, action) {
  const expected = path.join(root, "target");
  if (real(targetDirectory) === real(expected)) {
    return undefined;
  }
  return (
    `Cargo writes to ${targetDirectory}, not ${expected}, where the browser module is read ` +
    "from, so the package could get a module that this build did not write. " +
    `${action} without CARGO_TARGET_DIR or build.target-dir (mara-6z7bjs).`
  );
}
