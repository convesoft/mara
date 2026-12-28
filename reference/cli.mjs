// Compares a `mara` executable with the published release that REFERENCE pins, on the same
// disposable projects (docs/distribution.mara.md, Check a port).
//
//   dev verify cli [CANDIDATE] [-- [--only PREFIX]... [--whole]]
//
// Without a candidate it compares target/debug/mara. The candidate needs its Soufflé beside it, as
// a package has it. Every expected value comes from the release, never from the candidate.
// It prints one JSON array with a row {id, expected, actual} for each case, explains each mismatch
// on stderr, and exits with 0 only when every row matches, 1 on a mismatch and 2 on a broken setup.
//
// @mara verifies ADR-PORT-CHECKS

import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { parseArgs } from "node:util";
import { cases, SELF } from "./cases.mjs";
import {
  cacheGrammars,
  changes,
  checkout,
  command,
  git,
  normalize,
  snapshot,
  session,
  write,
} from "./support.mjs";

/** The oracle. Move it in a change of its own, with the reason for each row that it changes. */
const REFERENCE = {
  version: "0.4.1-rc.5",
  // The commit of the release, whose own files are the project of the `self` cases.
  commit: "488c3240daaf0b684260dee74f3613bbea11c201",
  integrity: {
    x64: "diw9wKxj8nz5uCxEYwTkEvWpWvfjgj0wmuL+UF55EMluDxyymY7j//GZ8BCqopAyBaGiaVpsYjF4zy9U9ukGhw==",
    arm64:
      "Ebi8wd8ZdZgRUbOKOZ++Vlo0A9zku+krMzVq+k6Y/xc7xPuwM/yqw4wSqY1cqc/4nwNP8Tw4H7j5is5JyIk/VQ==",
  },
};
/** Longer texts are compared whole, and printed as their hash without `--whole`. */
const PRINTED = 4096;

/** The release, from the per-user cache, or downloaded and checked once. */
async function reference() {
  const integrity = REFERENCE.integrity[process.arch];
  if (process.platform !== "linux" || !integrity)
    throw new Error(`no release for ${process.platform} ${process.arch}`);
  const cache = path.join(
    process.env.XDG_CACHE_HOME || path.join(os.homedir(), ".cache"),
    "mara-reference",
  );
  const name = `mara-linux-${process.arch}-gnu`;
  const directory = path.join(cache, `${REFERENCE.version}-${process.arch}`);
  const file = path.join(directory, "package/bin/mara");
  if (fs.existsSync(file)) return file;
  const url = `https://registry.npmjs.org/@convesoft/${name}/-/${name}-${REFERENCE.version}.tgz`;
  const response = await fetch(url);
  if (!response.ok) throw new Error(`${url}: ${response.status}`);
  const tarball = Buffer.from(await response.arrayBuffer());
  const found = createHash("sha512").update(tarball).digest("base64");
  if (found !== integrity) throw new Error(`${url} has the checksum ${found}, not ${integrity}`);
  fs.mkdirSync(cache, { recursive: true });
  const partial = fs.mkdtempSync(path.join(cache, "partial-"));
  try {
    execFileSync("tar", ["-xz", "-C", partial, "--no-same-owner"], { input: tarball });
    fs.renameSync(partial, directory);
  } catch (error) {
    fs.rmSync(partial, { recursive: true, force: true });
    // Another run can have put it there first.
    if (!fs.existsSync(file)) throw error;
  }
  return file;
}

/** The scan hash of a verification snapshot, which covers the version of Mara, and the hash of its
 * rows in the cursor. */
const SNAPSHOT_HASHES = /("snapshot",\s*"scan",\s*"|"next_cursor":\s*")[0-9a-f]{64}/g;

/** Replaces the version of the executable in the answers that depend on it, and nowhere else. */
function withoutVersion(step, answer, version) {
  if (step.args?.includes("--version"))
    return { ...answer, stdout: answer.stdout.replace(`mara ${version}\n`, "mara <version>\n") };
  if (step.args?.includes("verification-snapshot"))
    return { ...answer, stdout: answer.stdout.replace(SNAPSHOT_HASHES, "$1<hash>") };
  for (const { result } of answer.mcp ?? [])
    if (result?.serverInfo?.version === version) result.serverInfo.version = "<version>";
  return answer;
}

/** Runs the steps of `test` with one executable, in directories of its own. */
async function observe({ file, version, home }, scratch, test) {
  const base = fs.mkdtempSync(path.join(scratch, "case-"));
  const self = test.files === SELF;
  const root = path.join(base, "project");
  if (self) fs.cpSync(path.join(scratch, "self"), root, { recursive: true });
  else {
    fs.mkdirSync(root);
    write(root, test.files);
  }
  const before = self ? snapshot(root) : {};
  // No daemon: `mara` answers from the files in its own process.
  const env = { PATH: "/usr/bin:/bin", HOME: home, TMPDIR: base, MARA_NO_DAEMON: "1" };
  const steps = [];
  for (const step of test.steps) {
    const cwd = path.join(root, step.cwd ?? ".");
    const answer = step.mcp
      ? await session(file, cwd, step.mcp, env)
      : await command(file, cwd, step.args, env);
    // The `self` project is large, so only what a step changed in it is kept.
    steps.push(withoutVersion(step, answer, version), { files: changes(before, snapshot(root)) });
  }
  fs.rmSync(base, { recursive: true });
  const text = JSON.stringify(steps, null, 1);
  // Nothing of the `self` project is generated, so no MID in it is replaced.
  return self ? text.replaceAll(root, "<root>") : normalize(text, root, JSON.stringify(test.files));
}

/** The files of the release's commit in `scratch`, and the grammars that they pin in each home. */
function prepareSelf(scratch, homes) {
  const root = path.join(scratch, "self");
  fs.mkdirSync(root);
  const archive = git("archive", REFERENCE.commit, ".mara", "docs", "crates", "packages");
  execFileSync("tar", ["-x", "-C", root], { input: archive });
  const config = fs.readFileSync(path.join(root, ".mara/config.toml"), "utf8");
  const count = cacheGrammars(
    config,
    path.join(root, "crates/mara/tests/fixtures/grammars"),
    homes,
  );
  if (count !== 2) throw new Error(`found ${count} grammar pins in the release, not 2`);
}

function explain(id, expected, actual) {
  const a = expected.split("\n");
  const b = actual.split("\n");
  const at = a.findIndex((line, index) => line !== b[index]);
  const cut = (line = "<end>", other = "") => {
    // The part of a long line around its first difference.
    let from = 0;
    while (from < line.length && line[from] === other[from]) from += 1;
    return line.slice(Math.max(0, from - 100), from + 200).trim();
  };
  const [x, y] = at < 0 ? ["<end>", b[a.length]] : [a[at], b[at]];
  console.error(`${id}\n  expected: ${cut(x, y)}\n  actual:   ${cut(y, x)}`);
}

const printed = (text, whole) =>
  whole || text.length <= PRINTED
    ? text
    : `sha256:${createHash("sha256").update(text).digest("hex")} of ${text.length} characters`;

const ROWS = path.join(checkout, "target/verify/cli.json");

async function main() {
  process.umask(0o022);
  const { values, positionals } = parseArgs({
    allowPositionals: true,
    options: { only: { type: "string", multiple: true }, whole: { type: "boolean" } },
  });
  if (positionals.length > 1) throw new Error("name one candidate");
  const candidate = path.resolve(checkout, positionals[0] ?? "target/debug/mara");
  const ids = new Set(cases.map((test) => test.id));
  if (ids.size !== cases.length) throw new Error("two cases have one ID");
  const selected = cases.filter(
    (test) => !values.only || values.only.some((prefix) => test.id.startsWith(prefix)),
  );
  if (!selected.length) throw new Error("no case has that prefix");

  let temporary = process.env.TMPDIR;
  if (!temporary) {
    temporary = path.join(os.homedir(), ".tmp");
    fs.mkdirSync(temporary, { recursive: true, mode: 0o700 });
  }
  const scratch = fs.realpathSync(fs.mkdtempSync(path.join(temporary, "mara-reference-")));
  const rows = Array.from({ length: selected.length });
  let failed = 0;
  try {
    const executable = (file) => {
      fs.accessSync(file, fs.constants.X_OK);
      // In a directory of its own, so that no executable can write to the checkout.
      const cwd = fs.mkdtempSync(path.join(scratch, "version-"));
      const env = { PATH: "/usr/bin:/bin", HOME: cwd, TMPDIR: cwd };
      const answer = execFileSync(file, ["--version"], { cwd, env, encoding: "utf8" });
      const version = answer.match(/^mara (\S+)\n$/)?.[1];
      if (!version) throw new Error(`${file} --version printed ${JSON.stringify(answer)}`);
      return { file, version };
    };
    const pinned = executable(await reference());
    if (pinned.version !== REFERENCE.version)
      throw new Error(`the reference calls itself ${pinned.version}`);
    const tested = executable(candidate);
    // A home for each, so that neither executable reads what the other cached.
    pinned.home = path.join(scratch, "home-pinned");
    tested.home = path.join(scratch, "home-tested");
    prepareSelf(scratch, [pinned.home, tested.home]);
    let next = 0;
    const work = async () => {
      while (next < selected.length) {
        const index = next++;
        const test = selected[index];
        const expected = await observe(pinned, scratch, test);
        const actual = await observe(tested, scratch, test);
        if (expected !== actual) {
          failed += 1;
          explain(test.id, expected, actual);
        }
        rows[index] = {
          id: test.id,
          expected: printed(expected, values.whole),
          actual: printed(actual, values.whole),
        };
      }
    };
    // Two at a time, because an evaluation of rules can use several cores.
    await Promise.all([work(), work()]);
  } finally {
    fs.rmSync(scratch, { recursive: true, force: true });
  }
  const text = `[\n${rows.map((row) => JSON.stringify(row)).join(",\n")}\n]`;
  // `dev` cuts long output in the middle, so the rows are also in a file.
  fs.mkdirSync(path.dirname(ROWS), { recursive: true });
  fs.writeFileSync(ROWS, `${text}\n`);
  console.log(text);
  console.error(
    `${selected.length - failed} of ${selected.length} cases match ${REFERENCE.version}; rows in ${ROWS}`,
  );
  if (failed) process.exitCode = 1;
}

main().catch((error) => {
  console.error(`reference: ${error.message}`);
  process.exitCode = 2;
});
