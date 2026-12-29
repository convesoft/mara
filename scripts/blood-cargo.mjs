// How scripts/blood-evidence.mjs starts Cargo and nextest: with the pinned toolchain and without any
// configuration but its own (ADR-PORT-REPORTS). Both read configuration in their current directory, in
// every directory above it and in Cargo's home. nextest also reads it in the source and in the
// user's configuration directory.

import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileHash, run, stop } from "./blood-process.mjs";

// The directory with the fewest above it. No source and no scratch directory is as safe, because the
// user's home, which can hold `.cargo`, is above both.
const nowhere = path.parse(process.cwd()).root;

/**
 * All of nextest's configuration, which writes `default/junit.xml` below `store`. As in the default
 * profile of .config/nextest.toml, a test that measures time gets every thread, after the others.
 * There, the filter also names the binary, which nextest refuses in a source without it.
 */
export const nextestConfiguration = (store) => `[store]
dir = ${JSON.stringify(store)}

[profile.default.junit]
path = "junit.xml"

[[profile.default.overrides]]
filter = 'test(=library_timing)'
priority = -1
threads-required = "num-test-threads"
success-output = "immediate"
`;

/** The directory of the toolchain that rust-toolchain.toml of `checkout` pins. */
async function toolchainOf(checkout) {
  const file = path.join(checkout, "rust-toolchain.toml");
  const text = fs.existsSync(file) ? fs.readFileSync(file, "utf8") : "";
  const pin = /^channel = "(\d+\.\d+\.\d+)"$/m.exec(text)?.[1];
  if (pin === undefined) stop("no evidence: rust-toolchain.toml pins no version of Rust");
  // There, rustup selects the pinned toolchain, and installs it with its targets if it is absent.
  const inCheckout = { cwd: checkout };
  const toolchain = (await run("rustc", ["--print", "sysroot"], inCheckout)).stdout.trim();
  const rustc = path.join(toolchain, "bin", "rustc");
  const version = (await run(rustc, ["--version"], inCheckout)).stdout.trim();
  if (version.split(" ")[1] !== pin) stop(`the source pins Rust ${pin}, and ${version} ran`);
  return toolchain;
}

/**
 * Makes Cargo's home `home`, which holds only the index of the user's registries and the crates that
 * `lock` names. Cargo trusts a crate that it finds there, so each has its checksum. It downloads the rest.
 */
async function makeHome(home, lock) {
  const registry = path.join(home, "registry");
  fs.mkdirSync(registry, { recursive: true });
  const user = path.join(process.env.CARGO_HOME || path.join(os.homedir(), ".cargo"), "registry");
  const index = path.join(user, "index");
  if (fs.existsSync(index)) await run("cp", ["-a", "--reflink=auto", index, registry]);
  const crates = [
    ...lock.matchAll(/^name = "(.+)"\nversion = "(.+)"\nsource = .+\nchecksum = "(.+)"$/gm),
  ];
  const cache = path.join(user, "cache");
  for (const source of fs.existsSync(cache) ? fs.readdirSync(cache) : []) {
    const copies = path.join(registry, "cache", source);
    fs.mkdirSync(copies, { recursive: true });
    for (const [, name, version, checksum] of crates) {
      const file = path.join(cache, source, `${name}-${version}.crate`);
      if (!fs.existsSync(file)) continue;
      const copy = path.join(copies, path.basename(file));
      fs.copyFileSync(file, copy, fs.constants.COPYFILE_FICLONE);
      if (fileHash(copy) !== checksum) fs.rmSync(copy);
    }
  }
}

/** Cargo and nextest for the source in `checkout`. All that they need is in the new `directory`. */
export async function prepareCargo(checkout, directory) {
  // Also a link that leads nowhere yet.
  if (fs.lstatSync(path.join(nowhere, ".cargo"), { throwIfNoEntry: false })) {
    stop(`no evidence: Cargo would read the configuration in ${path.join(nowhere, ".cargo")}`);
  }
  const toolchain = await toolchainOf(checkout);
  const home = path.join(directory, "home");
  await makeHome(home, fs.readFileSync(path.join(checkout, "Cargo.lock"), "utf8"));
  const store = path.join(directory, "nextest");
  const configuration = path.join(directory, "nextest.toml");
  fs.writeFileSync(configuration, nextestConfiguration(store));

  const cargo = path.join(toolchain, "bin", "cargo");
  const env = { CARGO: cargo, CARGO_HOME: home, RUSTC: path.join(toolchain, "bin", "rustc") };
  // Cargo also reads the user's configuration of Git.
  const buildEnv = { ...env, HOME: home, XDG_CONFIG_HOME: home };
  // An alias in Cargo's configuration cannot replace this command, unlike `cargo nextest`.
  const nextest = ([command, ...args], options) => {
    const own = ["--config-file", configuration, "--user-config-file", "none"];
    const profile = ["--profile", "default", "--ignore-default-filter"];
    const all = ["nextest", command, ...own, ...profile, ...args];
    return run("cargo-nextest", all, { cwd: nowhere, ...options });
  };
  return {
    directory,
    report: path.join(store, "default", "junit.xml"),
    /** What Cargo says of the workspace in `source`. */
    metadata: async (source, ...args) => {
      const manifest = ["--manifest-path", path.join(source, "Cargo.toml")];
      const command = ["metadata", "--format-version", "1", "--locked", ...manifest, ...args];
      return (await run(cargo, command, { cwd: nowhere, env: buildEnv })).stdout;
    },
    /** Starts nextest to build. */
    build: (args) => nextest(args, { env: buildEnv }),
    /** Starts nextest on the files of a build. The tests get the user's home. */
    start: (args, options = {}) => nextest(args, { ...options, env: { ...env, ...options.env } }),
  };
}
