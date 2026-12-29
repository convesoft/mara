// THIRD-PARTY-LICENSES covers the dependencies Cargo resolves for mara and mara-node on the
// native host or for mara-wasm on wasm32-unknown-unknown, then the bundled Soufflé build.

import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

// A licence file at the top of a crate, such as `LICENSE`, `LICENSE-MIT`, `COPYING`, `NOTICE` or
// `UNLICENSE`, or a file in a top-level `LICENSES` folder.
const licenceFile = /^(licen[cs]e|copying|copyright|notice|unlicen[cs]e)($|[-._])/i;
const licenceFolder = /^licen[cs]es$/i;

export function hostTriple(root) {
  const output = execFileSync("rustc", ["-vV"], { cwd: root, encoding: "utf8" });
  const triple = output.match(/^host: (\S+)$/m)?.[1];
  if (triple === undefined) {
    throw new Error(`rustc -vV names no host triple:\n${output}`);
  }
  return triple;
}

function licenceFiles(crate) {
  const directory = path.dirname(crate.manifest_path);
  const files = [];
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    if (entry.isFile() && licenceFile.test(entry.name)) {
      files.push(path.join(directory, entry.name));
    } else if (entry.isDirectory() && licenceFolder.test(entry.name)) {
      for (const inner of readdirSync(path.join(directory, entry.name), { withFileTypes: true })) {
        if (inner.isFile()) {
          files.push(path.join(directory, entry.name, inner.name));
        }
      }
    }
  }
  if (crate.license_file) {
    files.push(path.resolve(directory, crate.license_file));
  }
  return [...new Set(files)].sort();
}

// Review these paths when updating the crates. A recursive search also matches Rust source
// such as copying.rs. On Linux, tree-sitter's wasm feature includes the scanner stdlib header.
const nestedLicences = new Map([
  [
    "granit-parser",
    [
      ".licenses/ChenYuheng-Apache",
      ".licenses/ChenYuheng-MIT",
      ".licenses/Ethiraric-Apache",
      ".licenses/Ethiraric-MIT",
    ],
  ],
  ["regex-syntax", ["src/unicode_tables/LICENSE-UNICODE"]],
  [
    "ring",
    [
      "src/polyfill/once_cell/LICENSE-APACHE",
      "src/polyfill/once_cell/LICENSE-MIT",
      "third_party/fiat/LICENSE",
    ],
  ],
  ["tree-sitter", ["src/unicode/LICENSE", "src/wasm-stdlib/libc/LICENSE"]],
]);

// The crates that ship no licence file, each with the crate of the same upstream repository whose
// licence files apply to it. Both must be in the build and declare the same licence. Wasmtime
// publishes its internal crates without its `LICENSE`.
const licenceFilesOf = {
  "cranelift-assembler-x64": "wasmtime",
  "cranelift-assembler-x64-meta": "wasmtime",
  "cranelift-bitset": "wasmtime",
  "cranelift-isle": "wasmtime",
  "cranelift-srcgen": "wasmtime",
  "pulley-interpreter": "wasmtime",
  "pulley-macros": "wasmtime",
  "wasmtime-c-api-impl": "wasmtime",
  "wasmtime-internal-c-api-macros": "wasmtime",
  "wasmtime-internal-component-util": "wasmtime",
  "wasmtime-internal-core": "wasmtime",
  "wasmtime-internal-jit-debug": "wasmtime",
  "wasmtime-internal-jit-icache-coherence": "wasmtime",
  "wasmtime-internal-versioned-export-macros": "wasmtime",
};

// The licence files that a crate's upstream repository holds and none of its crates ships, kept in
// `packages/mara-npm/licenses/` as that repository holds them: each with the repository, the
// licence that its crates declare and those crates. napi-rs's `LICENSE` is the file of
// https://github.com/napi-rs/napi-rs at commit daef59f39df631efb888d43205b6ed8fd7e00707.
const keptLicences = {
  "napi-rs-LICENSE": {
    repository: "https://github.com/napi-rs/napi-rs",
    license: "MIT",
    crates: ["napi", "napi-build", "napi-derive", "napi-derive-backend", "napi-sys"],
  },
};
const keptLicenceFolder = path.resolve(
  path.dirname(fileURLToPath(import.meta.url)),
  "..",
  "licenses",
);

// The kept licence file that applies to `crate`, which declares the licence and names the
// repository of its entry, or undefined.
function keptLicence(crate) {
  const repository = (crate.repository ?? "").replace(/(\.git)?\/?$/, "");
  for (const [file, entry] of Object.entries(keptLicences)) {
    if (
      entry.crates.includes(crate.name) &&
      entry.repository === repository &&
      entry.license === crate.license
    ) {
      return path.join(keptLicenceFolder, file);
    }
  }
  return undefined;
}

function cargoMetadata(root, triple) {
  return JSON.parse(
    execFileSync(
      "cargo",
      ["metadata", "--format-version", "1", "--locked", "--offline", "--filter-platform", triple],
      { cwd: root, encoding: "utf8", maxBuffer: 256 * 1024 * 1024 },
    ),
  );
}

// The crates that Cargo builds for the workspace members `packageNames` on `triple`: their normal
// and build dependencies, transitively, without workspace members. `cargo metadata` resolves the
// features of the whole workspace, so the set may hold more crates than a build. For wasm32 it leaves
// out the build dependencies that `workspace-hack` declares for the Linux hosts: Cargo compiles
// them, but its build script is empty, so nothing of them ships (ADR-HAKARI-FEATURES).
// Fetch the workspace dependencies for the target during build setup so packing works offline.
function buildCrates(metadata, packageNames) {
  const members = new Set(metadata.workspace_members);
  const packages = new Map(metadata.packages.map((crate) => [crate.id, crate]));
  const nodes = new Map(metadata.resolve.nodes.map((node) => [node.id, node]));
  const pending = packageNames.map((packageName) => {
    const start = metadata.packages.find(
      (crate) => crate.name === packageName && members.has(crate.id),
    );
    if (start === undefined) {
      throw new Error(`the workspace has no member ${packageName}`);
    }
    return start.id;
  });
  const seen = new Set();
  while (pending.length > 0) {
    const id = pending.pop();
    if (seen.has(id)) {
      continue;
    }
    seen.add(id);
    for (const dependency of nodes.get(id).deps) {
      if (dependency.dep_kinds.some((kind) => kind.kind === null || kind.kind === "build")) {
        pending.push(dependency.pkg);
      }
    }
  }
  return [...seen]
    .filter((id) => !members.has(id))
    .map((id) => packages.get(id))
    .sort((a, b) => a.name.localeCompare(b.name) || a.version.localeCompare(b.version));
}

// `metadata` is what `cargo metadata` says of `root` for `triple`.
export function thirdPartyLicenses(
  root,
  packageNames,
  version,
  triple,
  metadata = cargoMetadata(root, triple),
) {
  const crates = buildCrates(metadata, packageNames).map((crate) => ({
    crate,
    files: licenceFiles(crate),
  }));

  const missing = [];
  for (const entry of crates) {
    if (entry.files.length > 0) {
      continue;
    }
    const kept = keptLicence(entry.crate);
    const source = crates.find(({ crate }) => crate.name === licenceFilesOf[entry.crate.name]);
    if (kept !== undefined) {
      entry.files = [kept];
    } else if (
      source !== undefined &&
      source.files.length > 0 &&
      source.crate.license === entry.crate.license
    ) {
      entry.files = source.files;
    } else {
      missing.push(
        `${entry.crate.name} ${entry.crate.version} (${entry.crate.license ?? "no licence"})`,
      );
    }
  }
  if (missing.length > 0) {
    throw new Error(
      `these crates ship no licence file: ${missing.join(", ")}. Give each the crate of its ` +
        "upstream repository whose licence files apply to it, in licenceFilesOf of " +
        "packages/mara-npm/scripts/third-party-licenses.mjs, or that repository's licence file " +
        "in keptLicences, after reading its licence",
    );
  }

  // Only add nested notices after checking each crate's own licence.
  const texts = new Map();
  for (const { crate, files } of crates) {
    const directory = path.dirname(crate.manifest_path);
    const nested = (nestedLicences.get(crate.name) ?? []).map((name) => path.join(directory, name));
    const label = `${crate.name} ${crate.version}`;
    for (const file of files.concat(nested)) {
      let text;
      try {
        text = readFileSync(file, "utf8").replace(/\r\n/g, "\n").trimEnd();
      } catch (error) {
        throw new Error(`cannot read licence for ${label}: ${error.message}`);
      }
      if (!text && nested.includes(file)) {
        throw new Error(`empty licence for ${label}: ${file}`);
      }
      const users = texts.get(text) ?? [];
      users.push(label);
      texts.set(text, users);
    }
  }

  const rule = "=".repeat(80);
  const lines = [
    `Third-party licences of ${packageNames.join(" and ")} ${version} for ${triple}`,
    "",
    `The licence inventory covers these ${crates.length} resolved normal and build dependencies.`,
    "",
    ...crates.map(
      ({ crate }) => `- ${crate.name} ${crate.version}: ${crate.license ?? "no licence declared"}`,
    ),
    "",
    "Their licence files follow, each text once, after the crates that ship it.",
  ];
  for (const [text, users] of texts) {
    lines.push("", rule, `Used by: ${[...new Set(users)].join(", ")}`, rule, "", text);
  }
  return `${lines.join("\n")}\n` + souffleLicenses(triple);
}

// Keep upstream line endings and whitespace, even when two components share a text.
function notice(file, component) {
  const location = path.join(keptLicenceFolder, file);
  let text;
  try {
    text = readFileSync(location, "utf8");
  } catch (error) {
    throw new Error(`cannot read notice for ${component}: ${error.message}`);
  }
  if (!text.trim()) {
    throw new Error(`empty notice for ${component}: ${location}`);
  }
  return `\n${component}\n\n${text}\n`;
}

export function souffleLicenses(triple) {
  const common = [
    "\nBundled Soufflé 2.5 and third-party sources\n",
    "https://github.com/souffle-lang/souffle/tree/2.5\n",
    notice("souffle/SOUFFLE-UPL.txt", "licenses/SOUFFLE-UPL.txt"),
    notice("souffle/JSON11.txt", "licenses/JSON11.txt"),
    notice("souffle/TINYFORMAT.txt", "licenses/TINYFORMAT.txt"),
    notice("souffle/TCBRINDLE SPAN.txt", "licenses/TCBRINDLE SPAN.txt"),
    notice(
      "souffle/NOTICES",
      "Soufflé span and profiler headers (Chartist, tooltip plugin, Tablesort)",
    ),
    notice(
      "souffle/Chartist-LICENSE-MIT",
      "Chartist.js 0.10.0 https://github.com/gionkunz/chartist-js/blob/v0.10.0/LICENSE-MIT",
    ),
    notice(
      "souffle/Tablesort-LICENCE",
      "Tablesort 4.1.0 https://github.com/tristen/tablesort/blob/72481c2bed958bf7728f092445a0e4dfb4f45936/LICENCE",
    ),
  ];
  if (triple === "wasm32-unknown-unknown") {
    return [
      ...common,
      "\nEmscripten 6.0.12 runtime for browser/souffle.js and browser/souffle.wasm\n",
      "https://github.com/emscripten-core/emscripten/tree/6.0.12\n",
      notice("emscripten/LICENSE", "Emscripten LICENSE"),
      notice("emscripten/system/lib/libc/musl/COPYRIGHT", "system/lib/libc/musl/COPYRIGHT"),
      notice("emscripten/musl-NOTICES", "musl source notices"),
      ...["libcxx", "libcxxabi", "compiler-rt", "llvm-libc", "libunwind"].map((name) => {
        const file = `system/lib/${name}/LICENSE.TXT`;
        return notice(`emscripten/${file}`, name === "libunwind" ? `${file} (headers)` : file);
      }),
      notice(
        "emscripten/NOTICES",
        "Emscripten JavaScript, dlmalloc (CC0) and libc++ source notices",
      ),
    ].join("");
  }
  if (triple !== "x86_64-unknown-linux-gnu" && triple !== "aarch64-unknown-linux-gnu") {
    throw new Error(`review Soufflé runtime notices for ${triple}`);
  }
  return [
    ...common,
    "\nStatic libstdc++ and libgcc for bin/souffle (Linux GCC builds)\n",
    "Reference texts from https://github.com/gcc-mirror/gcc/tree/releases/gcc-11.4.0\n",
    notice("gcc/NOTICES", "GCC runtime source notices"),
    notice("gcc/COPYING3", "GCC COPYING3"),
    notice("gcc/COPYING.RUNTIME", "GCC COPYING.RUNTIME"),
  ].join("");
}
