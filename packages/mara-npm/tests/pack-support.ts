// What the tests of the packaging script and of the install verification share: a disposable
// workspace, a Git repository with a copy of packages/mara-npm and the browser workspace's sources,
// a Cargo workspace whose `cargo metadata` gives the version, and stand-ins of the builds in its
// `target/`. Every child starts in the test's temporary directory, so that no project `.npmrc` of
// the caller applies. Each call makes a workspace of its own, so no test depends on another.

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import type { TestContext } from "vitest";
import type { JsonTestResults } from "vitest/node";
import { fromTarListing, hostPlatform, root, tarballName } from "../scripts/packages.mjs";
import { environment, run, temporaryDirectory } from "./support.ts";

export const version = "0.0.1";
const dispatcher = tarballName("@convesoft/mara", version);
export const pages = {
  "docs/index.mara.md": "# Index\n",
  "docs/rules/index.mara.md": "# Rules\n",
  // npm reads brackets in a manifest's `files` as a pattern; tar lists é and \ escaped in the C
  // locale.
  "docs/[id].md": "# By ID\n",
  "docs/démarrage.md": "# Démarrage\n",
  "docs/back\\slash.md": "# Backslash\n",
};

// A WebAssembly module that exports `memory` and the functions `names`, each taking and returning
// nothing: a stand-in of the engine's module for the packer's check of its exports.
export function wasmModule(names: string[]) {
  const vector = (items: number[][]) => [items.length, ...items.flat()];
  const section = (id: number, content: number[]) => [id, content.length, ...content];
  const text = (name: string) => [name.length, ...Buffer.from(name)];
  // The magic number and version 1.
  const magic = [0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
  return Buffer.from([
    ...magic,
    ...section(1, vector([[0x60, 0x00, 0x00]])),
    ...section(3, vector(names.map(() => [0x00]))),
    ...section(5, vector([[0x00, 0x01]])),
    ...section(
      7,
      vector([
        [...text("memory"), 0x02, 0x00],
        ...names.map((name, index) => [...text(name), 0x00, index]),
      ]),
    ),
    ...section(10, vector(names.map(() => [0x02, 0x00, 0x0b]))),
  ]);
}
export const engineExports = ["mara_alloc", "mara_call", "mara_answer", "mara_answer_length"];
export const engine = "target/wasm32-unknown-unknown/release/mara_wasm.wasm";

type Files = Record<string, string | Buffer>;
export type Fixture = ReturnType<typeof workspace>;

// The workspace, committed, with `pages` under docs/ and `extra` files anywhere, and the builds that
// `pack.mjs dispatcher` reads in `target/`, which Git ignores.
export function workspace(
  t: TestContext,
  extra: Files = {},
  cargoVersion = version,
  builds: Files = {},
) {
  const directory = temporaryDirectory(t);
  const repo = path.join(directory, "repo");
  const env = environment(directory, { LC_ALL: "C" });
  const project = path.join(repo, "packages", "mara-npm");
  for (const folder of ["bin", "scripts", "lib", "licenses"]) {
    fs.cpSync(path.join(root, "packages", "mara-npm", folder), path.join(project, folder), {
      recursive: true,
    });
  }
  fs.cpSync(
    path.join(root, "packages", "mara-npm", "tests", "install"),
    path.join(project, "tests", "install"),
    { recursive: true },
  );
  // `run` starts a script by its path.
  for (const name of ["pack.mjs", "verify-install.mjs"]) {
    fs.chmodSync(path.join(project, "scripts", name), 0o755);
  }
  const sources = [
    "rust-toolchain.toml",
    "README.md",
    "LICENSE-MIT",
    "LICENSE-APACHE",
    // The sources of the browser workspace; the packer takes the built files from `target/`.
    ...["index.js", "index.d.ts", "errors.js", "daemon.js", "worker.js", "souffle-worker.js"].map(
      (file) => `packages/mara-browser/${file}`,
    ),
    "packages/mara-browser/output-limit.js",
  ];
  for (const file of sources) {
    fs.mkdirSync(path.dirname(path.join(repo, file)), { recursive: true });
    fs.copyFileSync(path.join(root, file), path.join(repo, file));
  }
  const crate = (name: string, main: boolean) => ({
    [`crates/${name}/Cargo.toml`]:
      `[package]\nname = "${name}"\nversion = "${cargoVersion}"\nedition = "2024"\n` +
      `repository = "https://example.invalid/mara"\n`,
    [`crates/${name}/src/${main ? "main" : "lib"}.rs`]: main ? "fn main() {}\n" : "\n",
  });
  const files: Files = {
    ".gitignore": "/target/\n",
    "Cargo.toml": `[workspace]\nmembers = ["crates/*"]\nresolver = "3"\n`,
    ...crate("mara", true),
    ...crate("mara-node", false),
    ...crate("mara-wasm", false),
    ...pages,
    ...extra,
  };
  const built: Files = {
    [engine]: wasmModule(engineExports),
    "target/souffle-2.5-wasm/souffle.js": "export default () => {};\n",
    "target/souffle-2.5-wasm/souffle.wasm": "souffle.wasm\n",
    "target/souffle-2.5-wasm/LICENSE": "The licence of Soufflé\n",
    ...builds,
  };
  for (const [file, contents] of Object.entries({ ...files, ...built })) {
    fs.mkdirSync(path.dirname(path.join(repo, file)), { recursive: true });
    fs.writeFileSync(path.join(repo, file), contents);
  }
  // The licence inventory reads the workspace with `--locked`.
  execFileSync("cargo", ["generate-lockfile", "--offline"], { cwd: repo, env, stdio: "ignore" });
  const git = (...args: string[]) =>
    execFileSync("git", ["-C", repo, ...args], { cwd: directory, env, encoding: "utf8" });
  git("init", "--quiet");
  git("add", ".");
  git("commit", "--quiet", "--message", "workspace");
  // The verification runs with the checkout's Vitest and Playwright.
  fs.symlinkSync(path.join(root, "node_modules"), path.join(repo, "node_modules"));
  const script = (name: string) => path.join(project, "scripts", name);
  return { directory, repo, env, git, script };
}

export const extractBytes = (tarball: string, file: string, { directory }: Fixture) =>
  execFileSync("tar", ["-xzOf", tarball, `package/${file}`], { cwd: directory });
export const extract = (tarball: string, file: string, fixture: Fixture) =>
  extractBytes(tarball, file, fixture).toString("utf8");

export async function pack({ directory, repo, env, script }: Fixture) {
  const out = path.join(directory, "out");
  const souffleWasm = path.join(repo, "target", "souffle-2.5-wasm");
  const result = await run(script("pack.mjs"), ["dispatcher", souffleWasm, out], {
    cwd: directory,
    env,
  });
  return { ...result, tarball: path.join(out, dispatcher), out };
}

export const listing = (tarball: string, { directory, env }: Fixture) =>
  execFileSync("tar", ["-tzf", tarball], { cwd: directory, env, encoding: "latin1" })
    .split("\n")
    .filter(Boolean)
    .map((name) => fromTarListing(name).replace(/^package\//, ""));

// A native package for the host whose `bin/mara` only prints the version: enough for npm to install
// the dispatcher with it, so that the install verification reaches the dispatcher's cases.
export function nativeTarball({ directory, env }: Fixture, out: string) {
  const platform = hostPlatform();
  const stage = path.join(directory, "native");
  fs.mkdirSync(path.join(stage, "bin"), { recursive: true });
  fs.writeFileSync(
    path.join(stage, "package.json"),
    JSON.stringify({
      name: platform.name,
      version,
      os: [platform.os],
      cpu: [platform.cpu],
      ...(platform.libc === undefined ? {} : { libc: [platform.libc] }),
    }),
  );
  fs.writeFileSync(path.join(stage, "bin", "mara"), `#!/bin/sh\necho "mara ${version}"\n`, {
    mode: 0o755,
  });
  execFileSync("npm", ["pack", stage, "--pack-destination", out, "--ignore-scripts", "--offline"], {
    cwd: directory,
    env,
    stdio: "ignore",
  });
}

export async function verify({ directory, repo, env, script }: Fixture, args: string[]) {
  // The verifier retains a failed installation. Keep it inside the disposable fixture.
  const result = await run(script("verify-install.mjs"), args, {
    cwd: directory,
    env: { ...env, TMPDIR: directory },
  });
  const report: JsonTestResults = JSON.parse(
    fs.readFileSync(path.join(repo, "dist", "verify-install.json"), "utf8"),
  );
  const cases = report.testResults.flatMap((file) => file.assertionResults);
  // The case's status and failures, by its suites and title.
  const verified = (name: string) => {
    const found = cases.find((entry) => entry.fullName === name);
    assert.ok(found, `no case ${name}\n${result.output}`);
    return { status: found.status, failure: found.failureMessages?.join("\n") ?? "" };
  };
  return {
    result,
    verified,
    docs: verified("the installed dispatcher's docs/ equals the checkout's"),
    files: verified("the file list of the dispatcher's tarball"),
  };
}
