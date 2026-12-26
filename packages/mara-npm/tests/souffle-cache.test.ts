// The per-user cache of scripts/cached-souffle.sh (ADR-SOUFFLE-USER-CACHE), with stand-ins for the
// two build scripts: each requires of a build what the real one does before it reuses it, stamps its
// output, writes text for Soufflé and fails without its toolchain.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { type TestContext, test } from "vitest";
import { type Result, environment, run, temporaryDirectory } from "./support.ts";

const SCRIPT = fileURLToPath(new URL("../../../scripts/cached-souffle.sh", import.meta.url));

const KINDS = {
  native: {
    script: "build-souffle.sh",
    out: "souffle-2.5",
    main: "souffle",
    reusable: "-x $out/souffle",
    finish: 'chmod +x "$out/souffle"',
  },
  wasm: {
    script: "build-souffle-wasm.sh",
    out: "souffle-2.5-wasm",
    main: "souffle.wasm",
    reusable:
      "-f $out/souffle.js && -f $out/souffle.wasm && -f $out/souffle-emscripten.patch.sha256 " +
      '&& $(<"$out/souffle-emscripten.patch.sha256") == "$patch"',
    finish: 'touch "$out/souffle.js"; echo "$patch" >"$out/souffle-emscripten.patch.sha256"',
  },
};

type Kind = keyof typeof KINDS;

const standIn = ({ out, main, reusable, finish }: (typeof KINDS)[Kind]) => `#!/usr/bin/env bash
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
out="$root/target/${out}"
build=$(cat "$0" "$root/scripts/souffle-records.patch" | sha256sum | cut -d ' ' -f 1)
patch=$(sha256sum <"$root/scripts/souffle-emscripten.patch" | cut -d ' ' -f 1)
if [[ ${reusable} && -f $out/build.sha256 && $(<"$out/build.sha256") == "$build" ]]; then
    grep -q works "$out/${main}" && echo reused && exit 0
    echo "smoke run failed" >&2
    exit 1
fi
[[ -n \${TOOLCHAIN:-} ]] || { echo "no toolchain" >&2; exit 1; }
mkdir -p "$out"
echo "works, built in $root" >"$out/${main}"
touch "$out/LICENSE"
${finish}
echo "$build" >"$out/build.sha256"
echo built
`;

function machine(t: TestContext) {
  const directory = temporaryDirectory(t);
  const cache = path.join(directory, "cache", "mara-build", "souffle");
  const env = { ...environment(directory), XDG_CACHE_HOME: path.join(directory, "cache") };
  const worktree = (name: string) => {
    const root = path.join(directory, name);
    fs.mkdirSync(path.join(root, "scripts"), { recursive: true });
    fs.copyFileSync(SCRIPT, path.join(root, "scripts", "cached-souffle.sh"));
    for (const kind of Object.values(KINDS)) {
      fs.writeFileSync(path.join(root, "scripts", kind.script), standIn(kind), { mode: 0o755 });
    }
    fs.writeFileSync(path.join(root, "scripts", "souffle-records.patch"), "records\n");
    fs.writeFileSync(path.join(root, "scripts", "souffle-emscripten.patch"), "emscripten\n");
    return {
      root,
      append: (file: string) => fs.appendFileSync(path.join(root, "scripts", file), "# changed\n"),
      output: (kind: Kind) => path.join(root, "target", KINDS[kind].out),
      main: (kind: Kind) =>
        fs.readFileSync(path.join(root, "target", KINDS[kind].out, KINDS[kind].main), "utf8"),
      start: (kind: Kind) =>
        run(path.join(root, "scripts", "cached-souffle.sh"), [kind], {
          cwd: directory,
          env: { ...env, TOOLCHAIN: "1" },
        }),
      run: (kind: Kind, toolchain: boolean) =>
        spawnSync(path.join(root, "scripts", "cached-souffle.sh"), [kind], {
          cwd: directory,
          env: { ...env, TOOLCHAIN: toolchain ? "1" : "" },
          encoding: "utf8",
        }),
    };
  };
  return { cache, worktree, entries: () => fs.readdirSync(cache).sort() };
}

const passes = (result: Pick<Result, "status" | "stdout" | "stderr">, word: string) => {
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, new RegExp(`^${word}$`, "m"));
};

for (const kind of ["native", "wasm"] as const) {
  // @mara verifies ADR-SOUFFLE-USER-CACHE
  test(`${kind}: a new worktree copies the build of another without a toolchain`, (t) => {
    const { worktree, entries } = machine(t);
    const first = worktree("first");
    passes(first.run(kind, true), "built");
    const second = worktree("second");
    passes(second.run(kind, false), "reused");
    assert.equal(second.main(kind), first.main(kind));
    assert.ok(fs.existsSync(path.join(second.output(kind), "LICENSE")));
    assert.ok(!fs.lstatSync(path.join(second.output(kind), KINDS[kind].main)).isSymbolicLink());
    assert.equal(entries().length, 1);
    assert.deepEqual(fs.readdirSync(path.join(second.root, "target")), [KINDS[kind].out]);
  });

  // @mara verifies ADR-SOUFFLE-USER-CACHE
  test(`${kind}: a valid build in target/ fills the cache`, (t) => {
    const { cache, worktree } = machine(t);
    const first = worktree("first");
    passes(first.run(kind, true), "built");
    fs.rmSync(cache, { recursive: true });
    passes(first.run(kind, false), "reused");
    passes(worktree("second").run(kind, false), "reused");
  });

  // @mara verifies ADR-SOUFFLE-USER-CACHE
  test(`${kind}: worktrees that build at once leave one whole entry`, async (t) => {
    const { worktree, entries } = machine(t);
    const names = ["first", "second", "third", "fourth"];
    const results = await Promise.all(names.map((name) => worktree(name).start(kind)));
    for (const result of results) assert.equal(result.status, 0, result.stderr);
    assert.equal(entries().length, 1);
    passes(worktree("fifth").run(kind, false), "reused");
  });

  const inputs = [KINDS[kind].script, "souffle-records.patch"];
  if (kind === "wasm") inputs.push("souffle-emscripten.patch");
  for (const input of inputs) {
    // @mara verifies ADR-SOUFFLE-USER-CACHE
    test(`${kind}: a changed ${input} misses the cache`, (t) => {
      const { worktree, entries } = machine(t);
      passes(worktree("first").run(kind, true), "built");
      const second = worktree("second");
      second.append(input);
      assert.equal(second.run(kind, false).status, 1);
      assert.ok(!fs.existsSync(path.join(second.output(kind), KINDS[kind].main)));
      passes(second.run(kind, true), "built");
      assert.equal(entries().length, 2);
    });
  }

  // @mara verifies ADR-SOUFFLE-USER-CACHE
  test(`${kind}: a damaged entry is refused, then replaced by the next build`, (t) => {
    const { cache, worktree, entries } = machine(t);
    passes(worktree("first").run(kind, true), "built");
    const file = path.join(cache, entries()[0], KINDS[kind].main);
    fs.writeFileSync(file, "works, but is not what was saved\n");
    const second = worktree("second");
    const refused = second.run(kind, false);
    assert.equal(refused.status, 1);
    assert.match(refused.stderr, /damaged cache entry/);
    assert.ok(!fs.existsSync(path.join(second.output(kind), KINDS[kind].main)));
    passes(second.run(kind, true), "built");
    passes(worktree("third").run(kind, false), "reused");
  });

  // @mara verifies ADR-SOUFFLE-USER-CACHE
  test(`${kind}: a copy that fails the smoke run is built again and replaced`, (t) => {
    const { cache, worktree, entries } = machine(t);
    const first = worktree("first");
    passes(first.run(kind, true), "built");
    // An entry whose checksums hold and whose Soufflé does not run on this machine.
    const entry = path.join(cache, entries()[0]);
    fs.writeFileSync(path.join(entry, KINDS[kind].main), "broken\n");
    const names = fs
      .readFileSync(path.join(entry, "SHA256SUMS"), "utf8")
      .trimEnd()
      .split("\n")
      .map((line) => line.slice(66));
    const sums = spawnSync("sha256sum", names, { cwd: entry, encoding: "utf8" });
    assert.equal(sums.status, 0, sums.stderr);
    fs.writeFileSync(path.join(entry, "SHA256SUMS"), sums.stdout);
    const second = worktree("second");
    const refused = second.run(kind, false);
    assert.equal(refused.status, 1);
    assert.match(refused.stderr, /smoke run failed/);
    assert.ok(!fs.existsSync(path.join(second.output(kind), KINDS[kind].main)));
    passes(second.run(kind, true), "built");
    passes(worktree("third").run(kind, false), "reused");
  });
}

// @mara verifies ADR-SOUFFLE-USER-CACHE
test("native: a build without its licence is used but not saved", (t) => {
  const { cache, worktree } = machine(t);
  const first = worktree("first");
  passes(first.run("native", true), "built");
  fs.rmSync(cache, { recursive: true });
  fs.rmSync(path.join(first.output("native"), "LICENSE"));
  const result = first.run("native", false);
  passes(result, "reused");
  assert.match(result.stderr, /not saved/);
  assert.ok(!fs.existsSync(cache));
});
