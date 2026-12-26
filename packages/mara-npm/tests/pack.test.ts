// The real packaging script and install verification on the packages' files (ADR-BUNDLED-DOCS).
// Run in a disposable workspace, a Git repository with a copy of
// packages/mara-npm and the browser workspace's sources, a Cargo workspace whose `cargo metadata`
// gives the version, and stand-ins of the builds in its `target/`. Every child starts in the
// test's temporary directory, so that no project `.npmrc` of the caller applies.

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { type TestContext, test } from "vitest";
import type { JsonTestResults } from "vitest/node";
import {
  browserFiles,
  fromTarListing,
  hostPlatform,
  libraryFiles,
  nativeFiles,
  root,
  tarballName,
} from "../scripts/packages.mjs";
import { startStagedRegistry } from "../scripts/staged-registry.mjs";
import { souffleLicenses } from "../scripts/third-party-licenses.mjs";
import { environment, run, sha256, startRegistry, temporaryDirectory } from "./support.ts";

const version = "0.0.1";
const dispatcher = tarballName("@convesoft/mara", version);
const pages = {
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
function wasmModule(names: string[]) {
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
const engineExports = ["mara_alloc", "mara_call", "mara_answer", "mara_answer_length"];
const engine = "target/wasm32-unknown-unknown/release/mara_wasm.wasm";

type Files = Record<string, string | Buffer>;
type Fixture = ReturnType<typeof workspace>;

// The workspace, committed, with `pages` under docs/ and `extra` files anywhere, and the builds that
// `pack.mjs dispatcher` reads in `target/`, which Git ignores.
function workspace(t: TestContext, extra: Files = {}, cargoVersion = version, builds: Files = {}) {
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

const extractBytes = (tarball: string, file: string, { directory }: Fixture) =>
  execFileSync("tar", ["-xzOf", tarball, `package/${file}`], { cwd: directory });
const extract = (tarball: string, file: string, fixture: Fixture) =>
  extractBytes(tarball, file, fixture).toString("utf8");

async function pack({ directory, repo, env, script }: Fixture) {
  const out = path.join(directory, "out");
  const souffleWasm = path.join(repo, "target", "souffle-2.5-wasm");
  const result = await run(script("pack.mjs"), ["dispatcher", souffleWasm, out], {
    cwd: directory,
    env,
  });
  return { ...result, tarball: path.join(out, dispatcher), out };
}

const listing = (tarball: string, { directory, env }: Fixture) =>
  execFileSync("tar", ["-tzf", tarball], { cwd: directory, env, encoding: "latin1" })
    .split("\n")
    .filter(Boolean)
    .map((name) => fromTarListing(name).replace(/^package\//, ""));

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
  const packed = listing(result.tarball, fixture);
  const exported = Object.values<Record<string, string>>(manifest.exports);
  for (const file of exported.flatMap((entry) => Object.values(entry))) {
    assert.ok(packed.includes(path.posix.normalize(file)), `the package exports no file ${file}`);
  }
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

// `pack.mjs native` on stand-ins of `release/mara`, which prints the version, of the addon
// `release/libmara_node.so` and of Soufflé.
async function packNative(fixture: Fixture, { addon = true } = {}) {
  const release = path.join(fixture.repo, "target", "release");
  fs.mkdirSync(release, { recursive: true });
  fs.writeFileSync(path.join(release, "mara"), `#!/bin/sh\necho "mara ${version}"\n`, {
    mode: 0o755,
  });
  if (addon) {
    fs.writeFileSync(path.join(release, "libmara_node.so"), "the addon\n", { mode: 0o755 });
  }
  const souffle = path.join(fixture.directory, "souffle");
  fs.writeFileSync(souffle, "souffle\n", { mode: 0o755 });
  const licence = path.join(fixture.directory, "LICENSE");
  fs.writeFileSync(licence, "The licence of Soufflé\n");
  const out = path.join(fixture.directory, "out");
  const result = await run(fixture.script("pack.mjs"), ["native", souffle, licence, out], {
    cwd: fixture.directory,
    env: fixture.env,
  });
  return { ...result, tarball: path.join(out, tarballName(hostPlatform().name, version)) };
}

test("review bundled notices when the Soufflé archive or SDK changes", () => {
  for (const script of ["build-souffle.sh", "build-souffle-wasm.sh"]) {
    const source = fs.readFileSync(path.join(root, "scripts", script), "utf8");
    const pins = [
      "VERSION=2.5",
      "SHA256=5d009ad6c74ccec10207d865c059716afac625759bff7c8070e529bd80385067",
    ];
    if (script === "build-souffle-wasm.sh") {
      pins.push("EMSDK_VERSION=6.0.12");
      assert.match(source, /^ +-fexceptions$/m);
    } else {
      assert.match(source, /-static-libstdc\+\+ -static-libgcc/);
    }
    assert.deepEqual(source.match(/^(?:VERSION|SHA256|EMSDK_VERSION)=.*$/gm), pins, script);
  }
});

test("Soufflé notices include each reviewed text verbatim for its target", () => {
  const wasm = souffleLicenses("wasm32-unknown-unknown");
  const linux = souffleLicenses("x86_64-unknown-linux-gnu");
  assert.equal(souffleLicenses("aarch64-unknown-linux-gnu"), linux);
  for (const group of ["souffle", "emscripten", "gcc"]) {
    const folder = path.join(root, "packages/mara-npm/licenses", group);
    for (const entry of fs.readdirSync(folder, { recursive: true, withFileTypes: true })) {
      if (!entry.isFile()) continue;
      const file = path.join(entry.parentPath, entry.name);
      const text = fs.readFileSync(file, "utf8");
      assert.equal(wasm.includes(text), group !== "gcc", file);
      assert.equal(linux.includes(text), group !== "emscripten", file);
    }
  }
  // Pin the reviewed credits, source paths and revisions as well as the complete texts.
  assert.equal(sha256(wasm), "4480a3151524fdfee450ccedc8127d1277f15b315a0d6b2479ca705f756ed4fd");
  assert.equal(sha256(linux), "7bc0c152819817f28d69ce36fddd60966a6041cf5c0be898bd31e786fff47e68");
});

for (const [file, component, packTarget] of [
  ["souffle/NOTICES", "Soufflé span", pack],
  ["emscripten/system/lib/libcxx/LICENSE.TXT", "libcxx", pack],
  ["gcc/COPYING.RUNTIME", "GCC", packNative],
] as const) {
  test(`packing fails for missing and empty ${file}`, async (t) => {
    const fixture = workspace(t);
    const location = path.join(fixture.repo, "packages/mara-npm/licenses", file);
    fs.unlinkSync(location);
    for (const problem of ["cannot read", "empty"]) {
      const result = await packTarget(fixture);
      assert.equal(result.status, 1, result.stdout);
      assert.ok(result.stderr.includes(`${problem} notice`), result.stderr);
      assert.ok(result.stderr.includes(component), result.stderr);
      assert.ok(result.stderr.includes(location), result.stderr);
      assert.equal(fs.existsSync(result.tarball), false);
      fs.writeFileSync(location, " \n");
    }
  });
}

test("a native package holds the addon as bin/mara.node beside bin/mara", async (t) => {
  const fixture = workspace(t);
  const result = await packNative(fixture);
  assert.equal(result.status, 0, result.stderr);
  assert.deepEqual(listing(result.tarball, fixture).sort(), Object.keys(nativeFiles).sort());
  assert.equal(extract(result.tarball, "bin/mara.node", fixture), "the addon\n");
  const modes = execFileSync("tar", ["-tvzf", result.tarball], { encoding: "utf8" });
  assert.match(modes, /^-rw-r--r-- .* package\/bin\/mara\.node$/m);
  const manifest = JSON.parse(extract(result.tarball, "package.json", fixture));
  assert.equal(manifest.license, "(MIT OR Apache-2.0) AND UPL-1.0");
  assert.equal(manifest.scripts, undefined);
  assert.equal(extract(result.tarball, "LICENSE-SOUFFLE", fixture), "The licence of Soufflé\n");
  const notices = extract(result.tarball, "THIRD-PARTY-LICENSES", fixture);
  assert.ok(notices.endsWith(souffleLicenses("x86_64-unknown-linux-gnu")));
  assert.match(notices, new RegExp(`^Third-party licences of mara and mara-node ${version} for `));
});

function noticeWorkspace(t: TestContext) {
  const files: Record<string, string> = {
    "Cargo.toml": '[workspace]\nmembers = ["crates/*"]\nexclude = ["vendor"]\nresolver = "3"\n',
    "crates/mara-node/Cargo.toml": `[package]\nname = "mara-node"\nversion = "${version}"\n[dependencies]\n`,
    "vendor/granit-parser/.licenses/ChenYuheng-Apache": "ChenYuheng-Apache\n",
    "vendor/granit-parser/.licenses/ChenYuheng-MIT": "ChenYuheng-MIT\n",
    "vendor/granit-parser/.licenses/Ethiraric-Apache": "Ethiraric-Apache\n",
    "vendor/granit-parser/.licenses/Ethiraric-MIT": "Ethiraric-MIT\n",
    "vendor/regex-syntax/src/unicode_tables/LICENSE-UNICODE": "Unicode data\n",
    "vendor/ring/src/polyfill/once_cell/LICENSE-APACHE": "Shared text\r\n",
    "vendor/ring/src/polyfill/once_cell/LICENSE-MIT": "once_cell MIT\n",
    "vendor/ring/third_party/fiat/LICENSE": "Fiat\n",
    "vendor/tree-sitter/src/unicode/LICENSE": "ICU\n",
    "vendor/tree-sitter/src/wasm-stdlib/libc/LICENSE": "Scanner libc\n",
    "vendor/tree-sitter/src/copying.rs": "Unrelated Rust source\n",
  };
  for (const [name, release] of [
    ["granit-parser", "1.3.0"],
    ["regex-syntax", "0.8.11"],
    ["ring", "0.17.14"],
    ["tree-sitter", "0.27.2"],
  ]) {
    files["crates/mara-node/Cargo.toml"] += `${name} = { path = "../../vendor/${name}" }\n`;
    files[`vendor/${name}/Cargo.toml`] = `[package]\nname = "${name}"\nversion = "${release}"\n`;
    files[`vendor/${name}/src/lib.rs`] = "";
    files[`vendor/${name}/LICENSE`] =
      name === "regex-syntax" ? "Shared text\n" : `${name} licence\n`;
  }
  return workspace(t, files);
}

test("the package credits each crate for its nested notices and prints shared text once", async (t) => {
  const fixture = noticeWorkspace(t);
  const result = await packNative(fixture);
  assert.equal(result.status, 0, result.stderr);
  const notices = extract(result.tarball, "THIRD-PARTY-LICENSES", fixture);
  const rule = "=".repeat(80);
  for (const [users, text] of [
    ["granit-parser 1.3.0", "granit-parser licence"],
    ["granit-parser 1.3.0", "ChenYuheng-Apache"],
    ["granit-parser 1.3.0", "ChenYuheng-MIT"],
    ["granit-parser 1.3.0", "Ethiraric-Apache"],
    ["granit-parser 1.3.0", "Ethiraric-MIT"],
    ["regex-syntax 0.8.11", "Unicode data"],
    ["regex-syntax 0.8.11, ring 0.17.14", "Shared text"],
    ["ring 0.17.14", "once_cell MIT"],
    ["ring 0.17.14", "Fiat"],
    ["tree-sitter 0.27.2", "ICU"],
    ["tree-sitter 0.27.2", "Scanner libc"],
  ]) {
    assert.ok(notices.includes(`Used by: ${users}\n${rule}\n\n${text}\n`), text);
  }
  assert.equal(notices.match(/Shared text/g)?.length, 1);
  assert.doesNotMatch(notices, /Unrelated Rust source/);
});

for (const [crate, file, problem] of [
  ["granit-parser", ".licenses/Ethiraric-MIT", /granit-parser 1\.3\.0.*\.licenses\/Ethiraric-MIT/],
  [
    "tree-sitter",
    "src/wasm-stdlib/libc/LICENSE",
    /tree-sitter 0\.27\.2.*src\/wasm-stdlib\/libc\/LICENSE/,
  ],
  ["tree-sitter", "LICENSE", /these crates ship no licence file: tree-sitter 0\.27\.2/],
] as const) {
  test(`packing fails without ${crate}'s ${file}`, async (t) => {
    const fixture = noticeWorkspace(t);
    fs.unlinkSync(path.join(fixture.repo, "vendor", crate, file));
    const result = await packNative(fixture);
    assert.equal(result.status, 1, result.stdout);
    assert.match(result.stderr, problem);
    assert.equal(fs.existsSync(result.tarball), false);
  });
}

test("packing refuses an empty nested notice", async (t) => {
  const fixture = noticeWorkspace(t);
  fs.writeFileSync(path.join(fixture.repo, "vendor/ring/third_party/fiat/LICENSE"), "  \n");
  const result = await packNative(fixture);
  assert.equal(result.status, 1, result.stdout);
  assert.match(result.stderr, /empty licence for ring 0\.17\.14.*third_party\/fiat\/LICENSE/);
  assert.equal(fs.existsSync(result.tarball), false);
});

test("packing a native package without the addon fails and writes no tarball", async (t) => {
  const fixture = workspace(t);
  const result = await packNative(fixture, { addon: false });
  assert.equal(result.status, 1, result.stdout);
  assert.match(result.stderr, /no release build of the Node addon mara-node at .*libmara_node\.so/);
  assert.equal(fs.existsSync(result.tarball), false);
});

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

// A native package for the host whose `bin/mara` only prints the version: enough for npm to install
// the dispatcher with it, so that the install verification reaches the dispatcher's cases.
function nativeTarball({ directory, env }: Fixture, out: string) {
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

async function verify({ directory, repo, env, script }: Fixture, args: string[]) {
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

test("staged npx fetches both archives privately and rejects a version-only executable", async (t) => {
  const fixture = workspace(t);
  const packed = await pack(fixture);
  assert.equal(packed.status, 0, packed.stderr);
  nativeTarball(fixture, packed.out);
  const ambient = await startRegistry(t);
  fixture.env.npm_config_registry = ambient.url;
  fs.writeFileSync(fixture.env.npm_config_userconfig, `@convesoft:registry=${ambient.url}\n`);
  const { result, verified } = await verify(fixture, ["--tarballs", packed.out]);
  assert.deepEqual(ambient.log, []);
  assert.equal(result.status, 1, result.output);
  const command = `npx --yes --ignore-scripts @convesoft/mara@${version}`;
  const fetched = verified(
    "staged npx fetches both tarballs and runs mara without lifecycle scripts",
  );
  assert.equal(fetched.status, "passed", fetched.failure);
  for (const [name, commands] of [
    [
      "evaluates the invariant with bundled Soufflé",
      ["--no-daemon project validate --debug-stats"],
    ],
    ["returns the CLI validation over stdio MCP", ["--no-daemon mcp"]],
    [
      "starts, queries and stops the daemon",
      ["daemon start", "project validate", "--format json daemon status", "daemon stop"],
    ],
  ] as const) {
    const { status, failure } = verified(`staged npx ${name}`);
    assert.equal(status, "failed", name);
    for (const args of commands) {
      assert.ok(failure.includes(`${command} ${args}\n`), failure);
    }
  }
});

test("the staged registry refuses a dispatcher in place of the host archive", async (t) => {
  const fixture = workspace(t);
  const packed = await pack(fixture);
  assert.equal(packed.status, 0, packed.stderr);
  const platform = hostPlatform();
  await assert.rejects(
    startStagedRegistry({ dispatcher: packed.tarball, native: packed.tarball }, platform, version),
    { message: `expected ${platform.name}@${version} in ${packed.tarball}` },
  );
});

test("the install verification compares the dispatcher's docs/ with the checkout's HEAD", async (t) => {
  const fixture = workspace(t);
  const packed = await pack(fixture);
  assert.equal(packed.status, 0, packed.stderr);
  nativeTarball(fixture, packed.out);

  // The stand-in binary fails the cases that run mara, but not the dispatcher's.
  const same = await verify(fixture, ["--tarballs", packed.out]);
  for (const { status, failure } of [same.docs, same.files]) {
    assert.equal(status, "passed", failure);
  }

  // HEAD moves on: one page changed, one removed, so the tarball's copy is changed and extra.
  fs.writeFileSync(path.join(fixture.repo, "docs", "[id].md"), "# Changed\n");
  fixture.git("rm", "--quiet", "docs/démarrage.md");
  fixture.git("commit", "--quiet", "--all", "--message", "change");
  const moved = await verify(fixture, ["--tarballs", packed.out]);
  for (const { status, failure } of [moved.docs, moved.files]) {
    assert.equal(status, "failed");
    assert.ok(failure.includes("docs/[id].md differs from the packed commit's"), failure);
    assert.ok(failure.includes("unexpected docs/démarrage.md"), failure);
  }
});

test("with --registry, a docs mismatch at another version names both versions", async (t) => {
  const registry = await startRegistry(t);
  const fixture = workspace(t, {}, "0.0.2");
  // The dispatcher of 0.0.1, from a workspace at 0.0.1 whose pages differ.
  const old = workspace(t);
  fs.writeFileSync(path.join(old.repo, "docs", "index.mara.md"), "# Older\n");
  old.git("commit", "--quiet", "--all", "--message", "older");
  const packed = await pack(old);
  assert.equal(packed.status, 0, packed.stderr);
  registry.add(
    "@convesoft/mara",
    { version, bin: { mara: "bin/mara.cjs" } },
    fs.readFileSync(packed.tarball),
  );

  const { docs, verified } = await verify(
    { ...fixture, env: { ...fixture.env, npm_config_registry: registry.url } },
    [`--registry=${version}`],
  );
  const staged = verified(
    "staged npx fetches both tarballs and runs mara without lifecycle scripts",
  );
  assert.equal(staged.status, "skipped");
  assert.equal(docs.status, "failed");
  assert.ok(
    docs.failure.includes("docs/index.mara.md differs from the packed commit's"),
    docs.failure,
  );
  assert.ok(
    docs.failure.includes(
      `the checkout is at version 0.0.2, not ${version}: run from a checkout of ${version}'s commit`,
    ),
    docs.failure,
  );
});
