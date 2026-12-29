// The files that a build or a test of the Blood workspace reads, and copies of them for the checks
// that must not touch this checkout. Every check that copies the workspace uses this one list.

import fs from "node:fs";
import path from "node:path";

/** The Rust suite whose helper the tests of the sandbox build. */
export const SANDBOX_SUITE = "crates/mara/src/rules/sandbox/tests.rs";
/**
 * All that a build or a test of the Blood workspace reads. A new input of scripts/blood, such as the
 * source of another generated file, belongs here too.
 */
const INPUTS = [
  "blood",
  "scripts/blood",
  "scripts/blood-resources.mjs",
  "Cargo.toml",
  "crates/mara-engine/src/config.rs",
  "crates/mara/src/cli/code/catalog.toml",
  "crates/mara/src/cli/guide.md",
  "crates/mara/src/cli/guide.rs",
  "crates/mara/src/cli/init.rs",
  "crates/mara/src/cli/results/reporters.toml",
  "crates/mara/templates",
  "queries",
  // Read by the tests of the sandbox. `dev setup` puts Soufflé there.
  SANDBOX_SUITE,
  "target/souffle-2.5/souffle",
];
/** Whether scripts/blood ignores `file`, as a note beside the queries. */
const ignored = (file) => file.startsWith("queries/") && !file.endsWith(".scm");
/** What scripts/blood writes there, also while it does. */
const GENERATED = /^blood\/(engine\/release|mara\/resources)\.blood(\.\d+)?$/;

/** The directories above `file`, the outermost first: `a` and `a/b` for `a/b/c`. */
function parentsOf(file) {
  const parts = file.split("/").slice(0, -1);
  return parts.map((_, index) => parts.slice(0, index + 1).join("/"));
}

/** What is at `file` below `root` itself, not behind a link, or undefined when nothing is. */
const statOf = (root, file) => fs.lstatSync(path.join(root, file), { throwIfNoEntry: false });

function requireAbsolute(root) {
  if (!path.isAbsolute(root)) throw new Error(`${root} is no absolute path`);
}

/**
 * The files that a build or a test of the workspace in the project at `from` reads, as paths relative
 * to it and as Blood and scripts/blood find them: also those that Git ignores, but no hidden ones, no
 * other files beside the queries, and none that scripts/blood generates. Refuses a link, also in
 * place of a directory above an input, as Blood does, since a check that edits a copy could write
 * through it.
 */
export function inputsOf(from) {
  requireAbsolute(from);
  const known = (file) => {
    const stat = statOf(from, file);
    if (!stat) throw new Error(`${file} is missing in ${from}`);
    if (!stat.isDirectory() && !stat.isFile())
      throw new Error(`${file} is a link or another special file; use a regular file`);
    return stat;
  };
  for (const input of INPUTS) [...parentsOf(input), input].forEach(known);
  known("blood/workspace.blood");
  const workspace = fs.readFileSync(path.join(from, "blood/workspace.blood"), "utf8");
  // Blood reads another repository inside a member, but not one beside the members.
  const unrelated = (directory, name) =>
    directory === "blood" &&
    fs.existsSync(path.join(from, directory, name, ".git")) &&
    !workspace.includes(`"${name}"`);
  const files = [];
  const visit = (file) => {
    if (GENERATED.test(file)) return;
    if (known(file).isFile()) {
      if (!ignored(file)) files.push(file);
      return;
    }
    for (const name of fs.readdirSync(path.join(from, file)))
      if (!name.startsWith(".") && !unrelated(file, name)) visit(`${file}/${name}`);
  };
  INPUTS.forEach(visit);
  return files;
}

/**
 * Copies the files of `inputsOf(from)` to the same paths below `to`, a directory that may be missing
 * and may hold other files, and returns them. Overwrites nothing: refuses, before it writes, a `to`
 * that has something at the path of an input, or a link above one. The copy has no generated file,
 * so its own scripts/blood writes them from the sources beside it.
 */
export function copyWorkspace(from, to) {
  requireAbsolute(to);
  const files = inputsOf(from);
  for (const input of INPUTS) {
    if (statOf(to, input)) throw new Error(`${to} already has ${input}`);
    for (const parent of parentsOf(input))
      if (statOf(to, parent)?.isDirectory() === false)
        throw new Error(`${parent} in ${to} is no directory of its own`);
  }
  const { COPYFILE_EXCL, COPYFILE_FICLONE } = fs.constants;
  for (const file of files) {
    const target = path.join(to, file);
    fs.mkdirSync(path.dirname(target), { recursive: true });
    fs.copyFileSync(path.join(from, file), target, COPYFILE_EXCL | COPYFILE_FICLONE);
  }
  return files;
}
