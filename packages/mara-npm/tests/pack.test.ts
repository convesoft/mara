// The real packaging script on the packages' files (ADR-BUNDLED-DOCS): what the dispatcher holds, and
// the builds and docs that it refuses. Each test runs it in a workspace of its own.

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { test } from "vitest";
import { browserFiles, libraryFiles } from "../scripts/packages.mjs";
import { souffleLicenses } from "../scripts/third-party-licenses.mjs";
import {
  engine,
  engineExports,
  extract,
  extractBytes,
  listing,
  pack,
  pages,
  version,
  wasmModule,
  workspace,
} from "./pack-support.ts";

test("the packaging script packs the docs that Git tracks in the C locale", async (t) => {
  const fixture = workspace(t);
  const result = await pack(fixture);
  assert.equal(result.status, 0, result.stderr);
  const tracked = fixture.git("ls-files", "-z", "docs").split("\0").filter(Boolean).sort();
  assert.deepEqual(tracked, Object.keys(pages).sort());
  const packed = listing(result.tarball, fixture);
  assert.deepEqual(packed.filter((name) => name.startsWith("docs/")).sort(), tracked);
  const manifest = JSON.parse(extract(result.tarball, "package.json", fixture));
  assert.deepEqual(manifest.files, [
    "bin/mara.cjs",
    ...Object.keys(libraryFiles),
    ...Object.keys(browserFiles),
    "README.md",
    "LICENSE-MIT",
    "LICENSE-APACHE",
    "LICENSE-SOUFFLE",
    "THIRD-PARTY-LICENSES",
    "docs",
  ]);
});

test("the dispatcher holds the Node library, the browser workspace with both modules, and their licences", async (t) => {
  const fixture = workspace(t);
  const result = await pack(fixture);
  assert.equal(result.status, 0, result.stderr);
  const manifest = JSON.parse(extract(result.tarball, "package.json", fixture));
  assert.equal(manifest.license, "(MIT OR Apache-2.0) AND UPL-1.0");
  assert.deepEqual(manifest.engines, { node: ">=26.1.0" });
  assert.equal(manifest.type, "module");
  assert.deepEqual(manifest.exports, {
    ".": { types: "./lib/index.d.ts", default: "./lib/index.js" },
    "./browser": { types: "./browser/index.d.ts", default: "./browser/index.js" },
  });
  assert.equal(manifest.scripts, undefined);
  assert.equal(manifest.dependencies, undefined);
  const same = (file: string, source: string) =>
    assert.ok(
      extractBytes(result.tarball, file, fixture).equals(
        fs.readFileSync(path.join(fixture.repo, source)),
      ),
      `${file} differs from ${source}`,
    );
  same("browser/mara.wasm", engine);
  same("browser/souffle.js", "target/souffle-2.5-wasm/souffle.js");
  same("browser/souffle.wasm", "target/souffle-2.5-wasm/souffle.wasm");
  same("LICENSE-SOUFFLE", "target/souffle-2.5-wasm/LICENSE");
  same("browser/worker.js", "packages/mara-browser/worker.js");
  same("browser/operations.d.ts", "packages/mara-npm/lib/operations.d.ts");
  same("lib/index.js", "packages/mara-npm/lib/index.js");
  const installed = path.join(fixture.directory, "node_modules", "@convesoft", "mara");
  fs.mkdirSync(installed, { recursive: true });
  execFileSync("tar", ["-xzf", result.tarball, "--strip-components=1"], { cwd: installed });
  const script = `
    import assert from "node:assert/strict";
    import { MaraError } from "@convesoft/mara";
    import { MaraError as BrowserError } from "@convesoft/mara/browser";
    assert.equal(typeof MaraError, "function");
    assert.equal(MaraError, BrowserError);
  `;
  execFileSync(process.execPath, ["--input-type=module", "-e", script], {
    cwd: fixture.directory,
    env: fixture.env,
  });
  const notices = extract(result.tarball, "THIRD-PARTY-LICENSES", fixture);
  assert.ok(notices.endsWith(souffleLicenses("wasm32-unknown-unknown")));
  assert.match(
    notices,
    new RegExp(`^Third-party licences of mara-wasm ${version} for wasm32-unknown-unknown\n`),
  );
});

for (const [name, contents, problem] of [
  ["that is no WebAssembly module", "not wasm\n", /mara_wasm\.wasm is no WebAssembly module/],
  [
    "without a function that the worker calls",
    wasmModule(engineExports.filter((name) => name !== "mara_call")),
    /mara_wasm\.wasm does not export mara_call/,
  ],
] as const) {
  test(`the packaging script refuses an engine module ${name} and writes no tarball`, async (t) => {
    const fixture = workspace(t, {}, version, { [engine]: contents });
    const result = await pack(fixture);
    assert.equal(result.status, 1, result.stdout);
    assert.match(result.stderr, problem);
    assert.equal(fs.existsSync(result.tarball), false);
  });
}

test("the packaging script refuses a Cargo target directory other than target/ and writes no tarball", async (t) => {
  const fixture = workspace(t);
  // Cargo would write the module there, while Nx restores mara-wasm:build's module to target/.
  const redirected = path.join(fixture.repo, "target", "custom");
  const moved = path.join(redirected, "wasm32-unknown-unknown", "release", "mara_wasm.wasm");
  fs.mkdirSync(path.dirname(moved), { recursive: true });
  fs.copyFileSync(path.join(fixture.repo, engine), moved);
  const result = await pack({ ...fixture, env: { ...fixture.env, CARGO_TARGET_DIR: redirected } });
  assert.equal(result.status, 1, result.stdout);
  assert.match(result.stderr, /Cargo writes to .*target\/custom, not .*target, .*mara-6z7bjs/);
  assert.equal(fs.existsSync(result.tarball), false);
});

// Each path reads as `target/` of the workspace once its `..` is dropped as text, and does not exist.
for (const [name, folder] of [
  ["behind a symbolic link to another folder", "redirect"],
  ["below a folder that does not exist", "missing"],
] as const) {
  test(`the packaging script refuses a Cargo target directory ${name} and writes no tarball`, async (t) => {
    const fixture = workspace(t);
    const elsewhere = path.join(fixture.directory, "elsewhere", "folder");
    fs.mkdirSync(elsewhere, { recursive: true });
    fs.symlinkSync(elsewhere, path.join(fixture.repo, "redirect"));
    // `path.join` would drop the `..`.
    const redirected = `${fixture.repo}/${folder}/../target`;
    const result = await pack({
      ...fixture,
      env: { ...fixture.env, CARGO_TARGET_DIR: redirected },
    });
    assert.equal(result.status, 1, result.stdout);
    assert.ok(result.stderr.includes(`Cargo writes to ${redirected}, not `), result.stderr);
    assert.equal(fs.existsSync(result.tarball), false);
  });
}

test("the packaging script refuses modified docs and writes no tarball", async (t) => {
  const fixture = workspace(t);
  fs.appendFileSync(path.join(fixture.repo, "docs", "index.mara.md"), "x");
  const result = await pack(fixture);
  assert.equal(result.status, 1, result.stdout);
  assert.match(result.stderr, /docs\/ in the working tree differs from HEAD/);
  assert.ok(result.stderr.includes("docs/index.mara.md"), result.stderr);
  assert.equal(fs.existsSync(result.tarball), false);
});

test("the packaging script fails, naming it, on a tracked page that npm never packs", async (t) => {
  const fixture = workspace(t, { "docs/notes.orig": "x" });
  const result = await pack(fixture);
  assert.equal(result.status, 1, result.stdout);
  assert.match(
    result.stderr,
    /the tarball of @convesoft\/mara is wrong: missing docs\/notes\.orig/,
  );
  assert.equal(fs.existsSync(result.tarball), false);
});
