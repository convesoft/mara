// The native package that the real packaging script writes, and the licences and notices that it
// bundles or refuses to pack without. Each test runs it in a workspace of its own.

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { type TestContext, test } from "vitest";
import { hostPlatform, nativeFiles, root, tarballName } from "../scripts/packages.mjs";
import { souffleLicenses } from "../scripts/third-party-licenses.mjs";
import { type Fixture, extract, listing, pack, version, workspace } from "./pack-support.ts";
import { run, sha256 } from "./support.ts";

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
