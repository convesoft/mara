// Checks the native libraries that scripts/native/build.sh builds for the port in blood/
// (docs/distribution.mara.md, ADR-PORT-TARGETS, ADR-PORT-GRAMMARS and ADR-PORT-LIBRARIES).
//
//   dev verify native
//
// It builds what is missing in target/native/, then `mara` and scripts/native/probe/ with
// scripts/blood in disposable copies, and runs both in the stock Ubuntu 22.04 for x64 and arm64,
// the one that is not this machine's under QEMU. The probe parses with every pinned grammar and
// connects to servers on this machine. It compares the collected license texts with the pinned
// archives. Controls that must fail: programs for a newer glibc, with relative relocations or for a
// newer CPU, and changed sources. A build elsewhere, among settings of the user that change code, must
// give the same files, and go on after a move. A build that lost a file, a link, a permission or a part
// of its own record must repair that part alone. This does not show that the kernel of a real arm64
// machine accepts `mara` when it runs on x64, nor which code of curl and OpenSSL was audited.
//
// Needs the tools of scripts/native/build.sh, a glibc above 2.35, Blood, the pinned Soufflé that `dev`
// builds first, OpenSSL, rootless Podman, and QEMU's static user emulation with its binfmt entry for the
// other architecture. Each run downloads the images of Ubuntu, and the first also the sources. Not part
// of `dev checks`.
//
// Duration: 2 min on 8 CPUs of a busy machine, and 1 to 3 min more for the first build.
// Checks: 61. It prints one JSON array with a row {id, expected, actual} for each, writes it to
// target/verify/native.json, and exits as `dev verify cli` does.
//
// With the argument `startup` it only starts the servers, pulls the images and cleans up, which the
// check of a failed start uses.
//
// @mara verifies ADR-PORT-TARGETS
// @mara verifies ADR-PORT-GRAMMARS
// @mara verifies ADR-PORT-LIBRARIES

import { execFile } from "node:child_process";
import { createHash } from "node:crypto";
import { once } from "node:events";
import fs from "node:fs";
import https from "node:https";
import os from "node:os";
import path from "node:path";
import { gunzipSync, gzipSync } from "node:zlib";
import { copyWorkspace } from "./blood-workspace.mjs";
import { checkout } from "./support.mjs";

/** ubuntu:22.04 for each target. Its C library is the floor. */
const TARGETS = {
  x64: {
    triple: "x86_64-unknown-linux-gnu",
    image:
      "docker.io/library/ubuntu@sha256:9040fa528ca1bf83869d9572c53fa2047335e980ac5606774b369d3363d97591",
    platform: "linux/amd64",
    qemu: "/usr/bin/qemu-x86_64-static",
    // The first processors of the architecture, but for the few instructions that Wasmtime asks for.
    cpu: "qemu64",
  },
  arm64: {
    triple: "aarch64-unknown-linux-gnu",
    image:
      "docker.io/library/ubuntu@sha256:477286735e8d748f06cd3ed2891148bf5cdd1cd1651f1ec6931b79b5d308c056",
    platform: "linux/arm64",
    qemu: "/usr/bin/qemu-aarch64-static",
    cpu: "cortex-a53",
  },
};
const ROWS = path.join(checkout, "target/verify/native.json");
/** Where scripts/native/build.sh keeps each archive, by its checksum. */
const DOWNLOADS = path.join(
  process.env.XDG_CACHE_HOME || path.join(os.homedir(), ".cache"),
  "mara-build/native",
);
const PROBE = "blood/native_probe";
/** The arguments of scripts/blood for the release builds of the probe and of `mara`. */
const PROBE_PROGRAM = ["build", "native_probe.main", "--release"];
const MARA_PROGRAM = ["program", "release"];

/** A source for each pinned grammar, which it reads without an error. */
const GRAMMARS = {
  apex: "public class One { void two() { } }\n",
  blood: "namespace one\n\npub fn two() -> u8 { 1 }\n",
  css: ".one { color: red; }\n",
  go: "package one\n\nfunc two() {}\n",
  html: '<h1 id="one">Two</h1>\n',
  javascript: "function one() { return `a${1}`; }\n",
  lean: "def one := 1\n",
  postgres: "CREATE TABLE one (two integer);\n",
  python: "def one():\n    return 1\n",
  rust: 'fn one() -> &\'static str { r#"two"# }\n',
  shell: "one() {\n  cat <<END\ntwo\nEND\n}\n",
  typescript: "function one(): number { return 1; }\n",
  yaml: "one:\n  - two\n",
};

const rows = [];
/** Records a check and explains a mismatch. */
function row(id, expected, actual) {
  rows.push({ id, expected, actual });
  if (JSON.stringify(expected) !== JSON.stringify(actual))
    console.error(
      `${id}\n  expected: ${JSON.stringify(expected)}\n  actual:   ${JSON.stringify(actual)}`,
    );
}

/** Runs `file` to its end, whatever its status. */
function command(file, args, { env = process.env, cwd = checkout, timeout = 300_000 } = {}) {
  return new Promise((resolve, reject) => {
    const settings = { cwd, env, timeout, maxBuffer: 2 ** 28 };
    const child = execFile(file, args, settings, (error, stdout, stderr) => {
      if (error && typeof error.code !== "number") reject(error);
      else resolve({ status: error?.code ?? 0, stdout, stderr });
    });
    child.stdin.end();
  });
}

/** As Promise.all, but after a failure waits for the others, so that none outlives its cleanup. */
async function all(promises) {
  const settled = await Promise.allSettled(promises);
  const broken = settled.find(({ status }) => status === "rejected");
  if (broken) throw broken.reason;
  return settled.map(({ value }) => value);
}

async function must(file, args, options) {
  const result = await command(file, args, options);
  if (result.status !== 0)
    throw new Error(`${file} ${args.join(" ")}: ${result.stdout}${result.stderr}`);
  return result.stdout;
}

const native = (target, ...names) => path.join(checkout, "target/native", target, ...names);

const sha256 = (bytes) => createHash("sha256").update(bytes).digest("hex");
const crateUrl = (name, version) =>
  `https://static.crates.io/crates/${name}/${name}-${version}.crate`;

/**
 * The archive with the checksum `sum` among the downloads of scripts/native/build.sh. A finished build
 * does not need it again, so it may be gone: then it is downloaded.
 */
async function archive(sum, url, folder = DOWNLOADS) {
  const file = path.join(folder, sum);
  if (!fs.existsSync(file)) {
    const part = fs.mkdtempSync(path.join(folder, "new."));
    const got = path.join(part, sum);
    try {
      await must("curl", ["-fsSL", "--retry", "3", "--proto", "=https", "-o", got, url]);
      if (sha256(fs.readFileSync(got)) !== sum) throw new Error(`checksum mismatch for ${url}`);
      fs.renameSync(got, file);
    } finally {
      fs.rmSync(part, { recursive: true, force: true });
    }
  }
  if (sha256(fs.readFileSync(file)) !== sum) throw new Error(`${file} is damaged: delete it`);
  return file;
}

/** Replaces the only occurrence of `from` in a file of a copy. */
function edit(file, from, to) {
  const text = fs.readFileSync(file, "utf8");
  if (text.split(from).length !== 2) throw new Error(`${file} does not hold ${from} once`);
  fs.writeFileSync(
    file,
    text.replace(from, () => to),
  );
}

/** A copy of the Blood workspace with the probe as another member, and a store of its own. */
class Workspace {
  constructor(scratch, name) {
    this.root = path.join(scratch, name);
    this.env = { ...process.env, XDG_CACHE_HOME: path.join(scratch, `${name}-cache`) };
    copyWorkspace(checkout, this.root);
    fs.cpSync(path.join(checkout, "scripts/native/probe"), this.file(PROBE), { recursive: true });
    edit(this.file("blood/workspace.blood"), "members: [", 'members: ["native_probe", ');
  }

  file(name) {
    return path.join(this.root, name);
  }

  /** Builds a program with `args` of scripts/blood and returns its path. */
  async build(args, target, clang) {
    const name = args === MARA_PROGRAM ? "mara" : "native_probe";
    const more = ["--target", TARGETS[target].triple, "-o", `../${name}`];
    const env = { ...this.env, BLOOD_CC: clang };
    await must(this.file("scripts/blood"), [...args, ...more], { env, cwd: this.root });
    return this.file(name);
  }
}

/** What scripts/native/check-elf.sh says about a program. */
async function elf(target, file) {
  const script = path.join(checkout, "scripts/native/check-elf.sh");
  const { status, stdout } = await command(script, [target, file]);
  const refused = stdout.split("\n").filter((line) => line.startsWith("refused: "));
  return { status, refused: refused.map((line) => line.slice("refused: ".length)) };
}

/** Rootless podman with storage of its own, not the user's. */
class Containers {
  constructor(scratch) {
    this.storage = path.join(scratch, "podman");
    const runtime = process.env.XDG_RUNTIME_DIR || scratch;
    this.state = fs.mkdtempSync(path.join(runtime, "mara-native-"));
    this.options = ["--root", this.storage, "--runroot", this.state];
  }

  async pull() {
    for (const { image, platform } of Object.values(TARGETS))
      await must("podman", [...this.options, "pull", "--quiet", "--platform", platform, image]);
  }

  /** Runs `args` in the image of `target`, which sees `folder` as /w, on processor `cpu`. */
  run(target, folder, args, { cpu, env = {} } = {}) {
    const { image, platform, qemu } = TARGETS[target];
    const emulator = cpu ? ["/qemu", "-cpu", cpu] : [];
    const options = [...this.options, "run", "--rm", "--timeout", "120", "--network", "host"];
    options.push("--platform", platform);
    options.push("--pull", "never");
    if (cpu) options.push("--volume", `${qemu}:/qemu:ro`);
    for (const [name, value] of Object.entries(env)) options.push("--env", `${name}=${value}`);
    options.push("--volume", `${folder}:/w:ro`, image);
    // Not as the first process, which would ignore a fatal signal of its own.
    options.push("sh", "-c", '"$0" "$@"; exit $?', ...emulator, ...args);
    return command("podman", options);
  }

  async remove() {
    // Files of other users of the image, which only podman's own namespace can delete.
    if (fs.existsSync(this.storage))
      await command("podman", ["unshare", "rm", "-rf", this.storage]);
    fs.rmSync(this.state, { recursive: true, force: true });
  }
}

/** Writes throwaway certificates into `folder`. */
async function certificates(folder) {
  const openssl = (text, ...more) =>
    must("openssl", [...text.split(" "), ...more], { cwd: folder });
  const key = "-newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes";
  const authority = (name) =>
    openssl(
      `req -x509 ${key} -keyout ${name}.key -out ${name}.pem -days 2 -subj /CN=${name}`,
      "-addext",
      "keyUsage=critical,keyCertSign",
    );
  const leaf = async (name, host, dates) => {
    fs.writeFileSync(
      path.join(folder, `${name}.ext`),
      `subjectAltName=DNS:${host}\nbasicConstraints=CA:FALSE\nauthorityKeyIdentifier=keyid\n`,
    );
    await openssl(`req ${key} -keyout ${name}.key -out ${name}.csr -subj /CN=${name}`);
    const signer = "-CA roots.pem -CAkey roots.key";
    await openssl(
      `x509 -req -in ${name}.csr ${signer} -out ${name}.pem -extfile ${name}.ext ${dates}`,
    );
  };
  await all([authority("roots"), authority("other-roots")]);
  await all([
    leaf("trusted", "localhost", "-days 2"),
    leaf("wrong-name", "other.example", "-days 2"),
    leaf("expired", "localhost", "-not_before 20200101000000Z -not_after 20200201000000Z"),
  ]);
}

/** The HTTPS servers that the probe asks. */
class Servers {
  started = [];
  ports = {};

  /** Starts them with the certificates in `folder`. Some may run when this fails. */
  async start(folder) {
    await certificates(folder);
    const read = (name) => ({
      key: fs.readFileSync(path.join(folder, `${name}.key`)),
      cert: fs.readFileSync(path.join(folder, `${name}.pem`)),
    });
    // Node offers TLS 1.1 only below its default level of security.
    const old = { minVersion: "TLSv1", maxVersion: "TLSv1.1", ciphers: "DEFAULT@SECLEVEL=0" };
    const settings = {
      trusted: read("trusted"),
      "wrong-name": read("wrong-name"),
      expired: read("expired"),
      "old-tls": { ...read("trusted"), ...old },
    };
    for (const [name, options] of Object.entries(settings)) {
      const server = https.createServer(options, (_, response) => response.end("hello"));
      this.started.push(server);
      await once(server.listen(0, "127.0.0.1"), "listening");
      this.ports[name] = server.address().port;
    }
  }

  close() {
    for (const server of this.started) {
      server.close();
      server.closeAllConnections();
    }
  }
}

const REFUSED = "fetch refused 60: SSL peer certificate or SSH remote key was not OK";
const FETCHED = "fetch 200, 5 bytes, verified 0";

/** The requests of the probe for TLS: the server, the roots, and the answer. */
const FETCHES = {
  trusted: ["trusted", "/w/roots.pem", FETCHED],
  "unknown-roots": ["trusted", "/w/other-roots.pem", REFUSED],
  // Whatever SSL_CERT_FILE names.
  "no-roots": ["trusted", "-", REFUSED],
  "wrong-name": ["wrong-name", "/w/roots.pem", REFUSED],
  expired: ["expired", "/w/roots.pem", REFUSED],
  "old-tls": ["old-tls", "/w/roots.pem", "fetch refused 35: SSL connect error"],
  // The server works: only the checks above refuse.
  "trusted-again": ["trusted", "/w/roots.pem", FETCHED],
};

/** Writes what the probe reads into `folder`, and returns its arguments. */
function requests(folder, ports) {
  const fixtures = path.join(checkout, "crates/mara/tests/fixtures/grammars");
  const pinned = fs.readdirSync(fixtures).filter((name) => name !== "README.md");
  row("grammars/all-pinned", pinned.sort(), Object.keys(GRAMMARS));
  const args = [];
  for (const [name, source] of Object.entries(GRAMMARS)) {
    const fixture = path.join(fixtures, name);
    const wasm = fs.readdirSync(fixture).find((file) => file.endsWith(".wasm"));
    const own = path.join(fixture, "tags.scm");
    const query = fs.existsSync(own) ? own : path.join(checkout, "queries", name, "tags.scm");
    fs.copyFileSync(path.join(fixture, wasm), path.join(folder, `${name}.wasm`));
    fs.copyFileSync(query, path.join(folder, `${name}.scm`));
    fs.writeFileSync(path.join(folder, `${name}.txt`), source);
    // The function that the module exports has the name of its file.
    const symbol = wasm.slice("tree-sitter-".length, -".wasm".length).replaceAll("-", "_");
    args.push("grammar", symbol, `/w/${name}.wasm`, `/w/${name}.scm`, `/w/${name}.txt`);
  }
  for (const [server, roots] of Object.values(FETCHES))
    args.push("fetch", `https://localhost:${ports[server]}/`, roots);
  return args;
}

/** Compares a run of the probe with what it must answer, and returns what it said of grammars. */
function answers(id, { status, stdout, stderr }) {
  const [versions, ...lines] = stdout.trimEnd().split("\n");
  const pinned = fs.readFileSync(path.join(checkout, "scripts/native/sources.tsv"), "utf8");
  const version = (name) => pinned.match(new RegExp(`/${name}-(\\d+\\.\\d+\\.\\d+)\\.tar`))[1];
  const [curl, openssl] = [version("curl"), version("openssl")];
  row(
    `${id}/versions`,
    {
      status: 0,
      stderr: "",
      versions: `glibc 2.35, libcurl/${curl} OpenSSL/${openssl}, OpenSSL ${openssl.split(".")[0]}`,
    },
    { status, stderr, versions },
  );
  const parsed = lines.slice(0, Object.keys(GRAMMARS).length);
  // At least one definition, and no error in the tree.
  const clean = parsed.filter((line) => /^grammar \w+ clean, [1-9]\d* matches, /.test(line));
  row(`${id}/grammars`, parsed, clean);
  row(`${id}/grammars-read`, Object.keys(GRAMMARS).length, clean.length);
  const fetched = lines.slice(parsed.length);
  row(
    `${id}/tls`,
    Object.fromEntries(Object.entries(FETCHES).map(([name, [, , answer]]) => [name, answer])),
    Object.fromEntries(Object.keys(FETCHES).map((name, index) => [name, fetched[index]])),
  );
  return parsed;
}

/** The programs of one target, in the format that its loader takes and in its stock system. */
async function checkTarget(scratch, target, containers, args, folder) {
  const workspace = new Workspace(scratch, target);
  const clang = native(target, "bin/clang");
  const probe = await workspace.build(PROBE_PROGRAM, target, clang);
  const mara = await workspace.build(MARA_PROGRAM, target, clang);
  const accepted = { status: 0, refused: [] };
  row(`${target}/elf-libraries`, accepted, await elf(target, probe));
  row(`${target}/elf-mara`, accepted, await elf(target, mara));

  const inside = path.join(folder, target);
  fs.mkdirSync(inside);
  fs.copyFileSync(probe, path.join(inside, "probe"));
  fs.copyFileSync(mara, path.join(inside, "mara"));
  const env = { SSL_CERT_FILE: "/w/roots.pem" };
  const { cpu } = TARGETS[target];
  const [stock, oldest, version] = await all([
    containers.run(target, folder, [`/w/${target}/probe`, ...args], { env }),
    containers.run(target, folder, [`/w/${target}/probe`, ...args], { env, cpu }),
    containers.run(target, folder, [`/w/${target}/mara`, "--version"]),
  ]);
  const [, release] = fs
    .readFileSync(path.join(checkout, "Cargo.toml"), "utf8")
    .match(/^\[workspace\.package\]\nversion = "([^"]+)"$/m);
  row(
    `${target}/run-mara`,
    { status: 0, stdout: `mara ${release}\n` },
    { status: version.status, stdout: version.stdout },
  );
  const parsed = answers(`${target}/stock`, stock);
  row(`${target}/oldest-cpu/same-trees`, parsed, answers(`${target}/oldest-cpu`, oldest));
  return { probe, parsed };
}

/** Programs that the floor must refuse, in the check of the file and in the stock system. */
async function checkControls(scratch, containers, folder) {
  const inside = path.join(folder, "controls");
  fs.mkdirSync(inside);
  // The architecture of this machine has the same name in Node. Its own Clang and C library build for
  // no other one.
  const host = os.arch();
  const build = async (name, target, compiler, change) => {
    const workspace = new Workspace(scratch, name);
    change?.(workspace);
    const built = await workspace.build(PROBE_PROGRAM, target, compiler);
    const file = path.join(inside, name);
    fs.copyFileSync(built, file);
    return elf(target, file);
  };
  const run = async (name, target, options) => {
    const args = [`/w/controls/${name}`, "grammar", "rust", "/w/rust.wasm", "/w/rust.scm"];
    return containers.run(target, folder, [...args, "/w/rust.txt"], options);
  };
  const wrapper = (name, line) => {
    const file = path.join(scratch, name);
    fs.writeFileSync(file, `#!/bin/sh\n${line}\n`, { mode: 0o755 });
    return file;
  };

  const relocations = async () => {
    // Blood asks for these relocations when it builds for its own machine, and against them for another
    // one. That is measured on x64 alone, so elsewhere this turns the answer round if need be.
    // Not named for Clang: then Blood would run the linker itself.
    const clang = native(host, "bin/clang");
    const turned =
      'for a; do shift; [ "$a" != -Wl,-z,nopack-relative-relocs ] || a=-Wl,-z,pack-relative-relocs; ' +
      `set -- "$@" "$a"; done; exec "${clang}" "$@"`;
    const packing = host === "x64" ? clang : wrapper("packing-cc", turned);
    const found = await build("relr", host, packing, (workspace) =>
      edit(workspace.file("scripts/blood"), "BLOOD_NO_RELR=1", "BLOOD_NO_RELR=0"),
    );
    row(
      "controls/elf-relocations",
      { status: 1, refused: ["version GLIBC_ABI_DT_RELR", "DT_RELR"] },
      { status: found.status, refused: found.refused },
    );
    const { status, stdout, stderr } = await run("relr", host);
    row(
      "controls/run-relocations",
      { status: 1, stdout: "", says: true },
      { status, stdout, says: stderr.includes("`GLIBC_ABI_DT_RELR' not found") },
    );
  };
  // This machine's own C library and shared libgcc, with the same libraries.
  const newer = async () => {
    const flags = `-isystem "${native(host, "include")}" -L"${native(host, "lib")}"`;
    const { status, refused } = await build(
      "newer",
      host,
      wrapper("host-clang", `exec clang ${flags} "$@"`),
    );
    const above = refused.filter((text) => /^GLIBC_[\d.]+ is above 2\.35$/.test(text));
    row(
      "controls/elf-newer-glibc",
      { status: 1, above: true, shared: true },
      { status, above: above.length > 0, shared: refused.includes("library libgcc_s.so.1") },
    );
    const answer = await run("newer", host);
    row(
      "controls/run-newer-glibc",
      { status: 1, stdout: "", says: true },
      {
        status: answer.status,
        stdout: answer.stdout,
        says: /`GLIBC_[\d.]+' not found/.test(answer.stderr),
      },
    );
  };
  // For x64 on every machine, since the emulator chooses the processor.
  const processor = async () => {
    await build("cpu", "x64", native("x64", "bin/clang"), (workspace) =>
      edit(workspace.file("scripts/blood"), "BLOOD_CPU=generic", "BLOOD_CPU=x86-64-v3"),
    );
    const { status, stdout } = await run("cpu", "x64", { cpu: TARGETS.x64.cpu });
    // SIGILL
    row("controls/run-newer-cpu", { status: 128 + 4, stdout: "" }, { status, stdout });
  };
  await all([relocations(), newer(), processor()]);
}

/** The libraries of rust-std that Rust itself is the source of. */
const RUST_OWN = [
  "alloc",
  "compiler_builtins",
  "core",
  "panic_abort",
  "panic_unwind",
  "proc_macro",
  "profiler_builtins",
  "rustc_std_workspace_alloc",
  "rustc_std_workspace_core",
  "rustc_std_workspace_std",
  "std",
  "std_detect",
  "sysroot",
  "test",
  "unwind",
];

const LICENSE = /(^|\/)(licen[cs]es?|copying|copyright|notice|unlicen[cs]e)([-._][^/]*)?$/i;

/**
 * The license texts of a build, compared with the pinned archives themselves: those of every crate
 * that Cargo compiled, by the checksum of Cargo.lock, and of the sources in sources.tsv.
 */
async function checkLicenses(target) {
  const folder = native(target, "licenses");
  const read = (name) => fs.readFileSync(path.join(folder, name), "utf8");
  const normal = (text) => text.replace(/\r\n/g, "\n").trimEnd();

  const lock = fs.readFileSync(path.join(checkout, "Cargo.lock"), "utf8");
  const { packages } = JSON.parse(fs.readFileSync(native(target, "work/metadata.json"), "utf8"));
  const messages = fs.readFileSync(native(target, "work/cargo.json"), "utf8");
  const built = new Set(messages.match(/(?<="package_id":")registry\+[^"]+/g));
  const crates = packages.filter(({ id }) => built.has(id));
  const texts = [];
  await all(
    crates.map(async ({ name, version }) => {
      const [, pin] = lock.match(
        new RegExp(
          `name = "${name}"\nversion = "${RegExp.escape(version)}"\n.*\nchecksum = "(\\w+)"`,
        ),
      );
      const packed = await archive(pin, crateUrl(name, version));
      const files = (await must("tar", ["-tzf", packed])).split("\n");
      for (const file of files.filter((file) => LICENSE.test(file) && !file.endsWith(".rs")))
        texts.push([file, normal(await must("tar", ["-xzOf", packed, file]))]);
    }),
  );
  const list = read("crates.txt");
  const missing = (from) => texts.filter(([, text]) => !from.includes(text)).map(([file]) => file);
  const credited = new Set(
    [...list.matchAll(/^Used by: (.*)$/gm)].flatMap(([, users]) => users.split(", ")),
  );
  const uncredited = crates
    .map(({ name, version }) => `${name} ${version}`)
    .filter((crate) => !credited.has(crate));
  row(
    `licenses/${target}/crates`,
    { built: built.size, missing: [], uncredited: [] },
    { built: crates.length, missing: missing(list).sort(), uncredited },
  );
  // The control: the same comparison finds a text that is gone.
  const [file, text] = texts.find(([name]) => /^tree-sitter-\d[^/]*\/LICENSE$/.test(name));
  row(
    `licenses/${target}/lost-text-is-found`,
    true,
    missing(list.replace(text, "")).includes(file),
  );

  const pins = fs.readFileSync(path.join(checkout, "scripts/native/sources.tsv"), "utf8");
  const source = (name) => {
    const [, sum, url] = pins.match(
      new RegExp(`^(?:any|${target})\t(\\w+)\t${name}\t(\\S+)$`, "m"),
    );
    return archive(sum, url);
  };
  const member = async (name, pattern) => {
    const wildcards = ["--wildcards", "--no-wildcards-match-slash", pattern];
    return must("tar", ["-xOf", await source(name), ...wildcards]);
  };
  const [curl, openssl, ...rust] = await all([
    member("curl.tar.xz", "*/COPYING"),
    member("openssl.tar.gz", "*/LICENSE.txt"),
    member("rust-std.tar.xz", "*/COPYRIGHT"),
    member("rust-std.tar.xz", "*/LICENSE-APACHE"),
    member("rust-std.tar.xz", "*/LICENSE-MIT"),
  ]);
  const gcc = ["COPYING.RUNTIME", "COPYING3", "NOTICES"].map((name) => [
    `gcc-${name}.txt`,
    fs.readFileSync(path.join(checkout, "packages/mara-npm/licenses/gcc", name), "utf8"),
  ]);
  const same = {
    "curl.txt": curl,
    ...Object.fromEntries(gcc),
    "openssl.txt": openssl,
    "rust-COPYRIGHT.txt": rust[0],
    "rust-LICENSE-APACHE.txt": rust[1],
    "rust-LICENSE-MIT.txt": rust[2],
  };
  row(
    `licenses/${target}/files`,
    [
      ...Object.keys(same),
      "crates.txt",
      "glibc.txt",
      "rust-library-more.txt",
      "rust-library.html",
    ].sort(),
    fs.readdirSync(folder).sort(),
  );
  const different = Object.keys(same).filter((name) => !same[name] || read(name) !== same[name]);
  row(`licenses/${target}/as-in-the-sources`, [], different);
  row(`licenses/${target}/glibc`, true, read("glibc.txt").includes("GNU C Library"));

  // Every crate in the standard library that is not Rust's own is in one of these two files.
  const listing = await must("tar", ["-tJf", await source("rust-std.tar.xz")]);
  const libraries = new Set(
    [...listing.matchAll(/\/lib(\w+)-[0-9a-f]+\.rlib$/gm)].map(([, crate]) => crate),
  );
  const heading = /(?:<h3>\S+ |^==== )([\w-]+?)-\d+\.\d+/gm;
  const own = read("rust-library.html") + read("rust-library-more.txt");
  const named = new Set([...own.matchAll(heading)].map(([, name]) => name.replaceAll("-", "_")));
  row(
    `licenses/${target}/standard-library`,
    RUST_OWN,
    [...libraries].filter((crate) => !named.has(crate)).sort(),
  );
}

/** All that scripts/native/build.sh reads in the repository. */
const BUILD_INPUTS = [
  "scripts/native",
  "Cargo.lock",
  "rust-toolchain.toml",
  "packages/mara-npm/licenses",
  "packages/mara-npm/scripts/third-party-licenses.mjs",
];

/** Copies BUILD_INPUTS below `root`, and returns the function that gives a path there. */
function copyBuild(root) {
  const file = (name) => path.join(root, name);
  for (const input of BUILD_INPUTS)
    fs.cpSync(path.join(checkout, input), file(input), { recursive: true });
  return file;
}

/** copyBuild with a copy of the finished build for x64, times and permissions included. */
async function copyBuilt(root) {
  const file = copyBuild(root);
  fs.mkdirSync(file("target/native"), { recursive: true });
  await must("cp", ["-a", "--reflink=auto", native("x64"), file("target/native")]);
  return file;
}

/**
 * The files and links below the `folders` of a build, each with its permissions and checksum or with its
 * target. It reads one file after another, so that the servers of this process can answer in between.
 */
async function contents(root, folders) {
  const found = new Map();
  for (const folder of folders) {
    const base = path.join(root, folder);
    if (!fs.existsSync(base)) continue;
    for (const entry of fs.readdirSync(base, { recursive: true, withFileTypes: true })) {
      const file = path.join(entry.parentPath, entry.name);
      const name = path.relative(root, file);
      if (entry.isSymbolicLink()) found.set(name, `link to ${fs.readlinkSync(file)}`);
      else if (entry.isFile()) {
        const bytes = await fs.promises.readFile(file);
        found.set(name, `${fs.statSync(file).mode} ${sha256(bytes)}`);
      }
    }
  }
  return found;
}

/** What a build for x64 below `root` has otherwise than the finished one, or does not have. */
async function differences(root) {
  const folders = ["bin", "lib", "include", "licenses", "sysroot"];
  finished ??= contents(native("x64"), folders);
  const a = await finished;
  const b = await contents(path.join(root, "target/native/x64"), folders);
  const names = [...new Set([...a.keys(), ...b.keys()])].sort();
  return names.filter((name) => a.get(name) !== b.get(name));
}
/** The contents of the finished build, which stay the same during the checks. */
let finished;

/** Runs the build for x64 below `root` again. It must build only the parts `built`, and lack nothing. */
async function checkRepair(id, root, built, env = process.env) {
  const { status, stderr } = await command(path.join(root, "scripts/native/build.sh"), ["x64"], {
    env,
  });
  if (status !== 0) console.error(stderr);
  row(
    id,
    { status: 0, built, different: [] },
    {
      status,
      built: [...stderr.matchAll(/built (\w+) for x64/g)].map(([, name]) => name),
      different: await differences(root),
    },
  );
}

/**
 * A whole build for x64 in another directory, outside any repository, and among settings of the
 * user, each of which would change its code. It must give the files of the build without them. Then it
 * moves, and must go on without the directory that it was built in.
 */
async function checkSettings(scratch, jobs) {
  const file = copyBuild(path.join(scratch, "settings"));
  const newer = "-march=x86-64-v3";
  const env = { ...process.env, JOBS: jobs, CARGO_HOME: file("cargo-home") };
  for (const name of ["CFLAGS", "CPPFLAGS", "CXXFLAGS", "CFLAGS_x86_64_unknown_linux_gnu"])
    env[name] = newer;
  env.CCC_OVERRIDE_OPTIONS = `+${newer}`;
  env.RUSTFLAGS = env.CARGO_ENCODED_RUSTFLAGS = "-Ctarget-cpu=x86-64-v3";
  env.CARGO_PROFILE_RELEASE_OPT_LEVEL = "1";
  // Cargo reads both files: in its home, and in a directory above the crate.
  for (const name of ["cargo-home/config.toml", ".cargo/config.toml"]) {
    fs.mkdirSync(path.dirname(file(name)));
    fs.writeFileSync(
      file(name),
      `[env]\nCFLAGS_x86_64-unknown-linux-gnu = { value = "${newer}", force = true }\n` +
        "[profile.release]\npanic = 'abort'\n",
    );
  }
  const build = file("scripts/native/build.sh");
  const { status, stderr } = await command(build, ["x64"], { env, timeout: 1_800_000 });
  if (status !== 0) console.error(stderr);
  const different = await differences(file("."));
  row("controls/settings-of-the-user", { status: 0, different: [] }, { status, different });

  const moved = path.join(scratch, "moved");
  fs.renameSync(path.join(scratch, "settings"), moved);
  fs.rmSync(path.join(moved, "target/native/x64/licenses/crates.txt"), { force: true });
  await checkRepair("controls/moved-build", moved, ["notices"], env);
}

/** A start that fails because podman may not pull the images. It must end and leave nothing. */
async function checkStartup(scratch) {
  const folder = path.join(scratch, "startup");
  fs.mkdirSync(folder);
  const registries = path.join(scratch, "registries.conf");
  fs.writeFileSync(registries, '[[registry]]\nlocation = "docker.io"\nblocked = true\n');
  const env = { ...process.env, TMPDIR: folder, CONTAINERS_REGISTRIES_CONF: registries };
  const args = [path.join(checkout, "reference/native.mjs"), "startup"];
  const ended = command(process.execPath, args, { env, timeout: 60_000 });
  const { status, stderr } = await ended.catch((error) => {
    if (!error.killed) throw error;
    return { status: "still running after a minute", stderr: "" };
  });
  row(
    "controls/failed-start",
    { status: 2, says: true, left: [] },
    { status, says: stderr.includes("blocked"), left: fs.readdirSync(folder) },
  );
}

/** What is lost after a finished build comes back, and nothing else is built again. */
async function checkLosses(scratch) {
  const loss = async (id, built, damage) => {
    const file = await copyBuilt(path.join(scratch, id));
    damage((name) => file(`target/native/x64/${name}`));
    await checkRepair(`controls/${id}`, file("."), built);
  };
  await all([
    loss("lost-output", ["notices"], (file) => {
      fs.rmSync(file("licenses/crates.txt"));
      fs.appendFileSync(file("licenses/glibc.txt"), "changed");
      fs.chmodSync(file("licenses/gcc-NOTICES.txt"), 0o600);
      fs.rmSync(file("bin/clang"));
    }),
    // A link to a directory.
    loss("lost-link", ["sysroot"], (file) => fs.unlinkSync(file("sysroot/lib"))),
    // The record of what a part wrote ends early, and a file that it no longer names is gone.
    loss("lost-record", ["notices"], (file) => {
      for (const name of fs
        .readdirSync(file("work"))
        .filter((name) => name.startsWith("notices.s"))) {
        const [first] = fs.readFileSync(file(`work/${name}`), "utf8").split("\n");
        fs.writeFileSync(file(`work/${name}`), `${first}\n`);
      }
      fs.rmSync(file("licenses/glibc.txt"));
    }),
    loss("lost-permission", [], (file) => fs.chmodSync(file("bin/clang"), 0o644)),
    loss("lost-permission-of-a-part", ["sysroot"], (file) =>
      fs.chmodSync(file("build/clang"), 0o644),
    ),
  ]);

  // The finished build for x64 in the place of the one for arm64, which must start from its sources.
  const file = await copyBuilt(path.join(scratch, "other-target"));
  fs.renameSync(file("target/native/x64"), file("target/native/arm64"));
  const offline = { XDG_CACHE_HOME: file("cache"), https_proxy: "http://127.0.0.1:1" };
  const { status, stderr } = await command(file("scripts/native/build.sh"), ["arm64"], {
    env: { ...process.env, ...offline },
  });
  row(
    "controls/other-target",
    { refused: true, says: true, compiler: false },
    {
      refused: status !== 0,
      says: stderr.includes("cannot download"),
      compiler: fs.existsSync(file("target/native/arm64/bin/clang")),
    },
  );

  const downloads = path.join(scratch, "downloads");
  fs.mkdirSync(downloads);
  const pins = fs.readFileSync(path.join(checkout, "scripts/native/sources.tsv"), "utf8");
  const [, sum, url] = pins.match(/^any\t(\w+)\tcurl\.tar\.xz\t(\S+)$/m);
  await archive(sum, url, downloads);
  const other = "0".repeat(64);
  const refused = await archive(other, url, downloads).catch(({ message }) => message);
  row(
    "controls/lost-download",
    { kept: [sum], refused: `checksum mismatch for ${url}` },
    { kept: fs.readdirSync(downloads), refused },
  );
}

/** scripts/native/build.sh with changed sources, in copies that hold its finished build. */
async function checkSources(scratch) {
  const refusal = async (id, says, change) => {
    const file = await copyBuilt(path.join(scratch, `sources-${id}`));
    // The compiler of the finished build, which must not outlive a failed one.
    const compiler = file("target/native/x64/bin/clang");
    const libraries = file("target/native/x64/lib");
    // A library that is written again has another time, even with the same bytes.
    const times = () =>
      fs
        .readdirSync(libraries)
        .map((name) => `${name} ${fs.statSync(path.join(libraries, name)).mtimeMs}`);
    const before = times();
    const env = { ...process.env, XDG_CACHE_HOME: file("cache") };
    const downloads = file("cache/mara-build/native");
    fs.mkdirSync(downloads, { recursive: true });
    change({ file, downloads, env });
    const { status, stderr } = await command(file("scripts/native/build.sh"), ["x64"], { env });
    row(
      `sources/${id}`,
      { refused: true, says: true, libraries: [], compiler: false },
      {
        refused: status !== 0,
        says: stderr.includes(says),
        libraries: times().filter((library) => !before.includes(library)),
        compiler: fs.existsSync(compiler),
      },
    );
    return fs.readdirSync(downloads);
  };
  const pins = fs.readFileSync(path.join(checkout, "scripts/native/sources.tsv"), "utf8");
  const sum = pins.match(/^x64\t(\w+)\tlibc6\.deb\t/m)[1];
  const lock = fs.readFileSync(path.join(checkout, "Cargo.lock"), "utf8");
  const [, version, crate] = lock.match(
    /name = "tree-sitter"\nversion = "(.*)"\n.*\nchecksum = "(\w+)"/,
  );
  await archive(crate, crateUrl("tree-sitter", version));
  const unbuilt = ({ file }) => fs.rmSync(file("target/native/x64/work/sysroot.stamp"));

  await all([
    refusal("damaged-download", "checksum mismatch for", (copy) => {
      unbuilt(copy);
      fs.writeFileSync(path.join(copy.downloads, sum), "damaged");
    }),
    // The real download has another checksum than this one. Nothing of it stays.
    refusal("other-checksum", "checksum mismatch for https://", (copy) => {
      unbuilt(copy);
      edit(copy.file("scripts/native/sources.tsv"), sum, "0".repeat(64));
    }).then((kept) => row("sources/other-checksum-keeps-nothing", [], kept)),
    refusal("other-compiler", "but rust-toolchain.toml has 1.0.0", (copy) => {
      copy.env.XDG_CACHE_HOME = path.join(DOWNLOADS, "../..");
      edit(copy.file("rust-toolchain.toml"), 'channel = "', 'channel = "1.0.0" # "');
    }),
    refusal("other-crate", "checksum mismatch for https://static.crates.io/", (copy) => {
      copy.env.XDG_CACHE_HOME = path.join(DOWNLOADS, "../..");
      edit(copy.file("Cargo.lock"), crate, "0".repeat(64));
    }),
    // The same files in other bytes, among good archives.
    refusal("recompressed-crate", `/${crate}: delete it`, ({ file, downloads }) => {
      for (const name of ["grammars.stamp", "crates"])
        fs.rmSync(file(`target/native/x64/work/${name}`), { recursive: true });
      for (const name of fs.readdirSync(DOWNLOADS).filter((name) => name !== crate))
        fs.symlinkSync(path.join(DOWNLOADS, name), path.join(downloads, name));
      const bytes = gunzipSync(fs.readFileSync(path.join(DOWNLOADS, crate)));
      fs.writeFileSync(path.join(downloads, crate), gzipSync(bytes, { level: 1 }));
    }).then(() => {
      const work = path.join(scratch, "sources-recompressed-crate/target/native/x64/work");
      const unpacked = ["crates", "rust", "rust.new", "cargo"];
      row(
        "sources/recompressed-crate-unpacks-nothing",
        [],
        unpacked.filter((name) => fs.existsSync(path.join(work, name))),
      );
    }),
  ]);
}

async function main() {
  let temporary = process.env.TMPDIR;
  if (!temporary) {
    temporary = path.join(os.homedir(), ".tmp");
    fs.mkdirSync(temporary, { recursive: true, mode: 0o700 });
  }
  const targets = Object.keys(TARGETS);
  const build = path.join(checkout, "scripts/native/build.sh");
  const env = { ...process.env, JOBS: String(Math.ceil(os.availableParallelism() / 2)) };
  await all(
    targets.map(async (target) => {
      // Longer than a check may take, when nothing is built yet.
      const { status, stderr } = await command(build, [target], { env, timeout: 1_800_000 });
      if (status !== 0) throw new Error(stderr);
    }),
  );

  const scratch = fs.realpathSync(fs.mkdtempSync(path.join(temporary, "mara-native-")));
  const containers = new Containers(scratch);
  const servers = new Servers();
  try {
    const folder = path.join(scratch, "inputs");
    fs.mkdirSync(folder);
    await all([servers.start(folder), containers.pull()]);
    if (process.argv[2] === "startup") return;
    const args = requests(folder, servers.ports);
    const [x64, arm64] = await all([
      ...targets.map((target) => checkTarget(scratch, target, containers, args, folder)),
      checkControls(scratch, containers, folder),
      checkSources(scratch),
      checkSettings(scratch, env.JOBS),
      checkStartup(scratch),
      checkLosses(scratch),
      ...targets.map(checkLicenses),
    ]);
    row("arm64/same-trees-as-x64", x64.parsed, arm64.parsed);
    // Each check of the format refuses the program of the other target.
    const { refused } = await elf("arm64", x64.probe);
    const other = [
      "machine Advanced Micro Devices X86-64",
      "interpreter /lib64/ld-linux-x86-64.so.2",
    ];
    row(
      "controls/elf-other-target",
      other,
      other.filter((text) => refused.includes(text)),
    );
  } finally {
    servers.close();
    await containers.remove();
    fs.rmSync(scratch, { recursive: true, force: true });
  }

  rows.sort((a, b) => (a.id < b.id ? -1 : 1));
  const text = `[\n${rows.map((entry) => JSON.stringify(entry)).join(",\n")}\n]`;
  fs.mkdirSync(path.dirname(ROWS), { recursive: true });
  fs.writeFileSync(ROWS, `${text}\n`);
  console.log(text);
  const failed = rows.filter(
    ({ expected, actual }) => JSON.stringify(expected) !== JSON.stringify(actual),
  ).length;
  console.error(`${rows.length - failed} of ${rows.length} checks pass; rows in ${ROWS}`);
  if (failed) process.exitCode = 1;
}

main().catch((error) => {
  console.error(`native: ${error.message}`);
  process.exitCode = 2;
});
