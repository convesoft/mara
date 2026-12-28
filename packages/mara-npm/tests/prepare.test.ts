// .github/scripts/release-prepare.sh in a workspace of its own, with a temporary bare Git remote
// as `origin`.

import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { type TestContext, test } from "vitest";
import { releasePackages, root } from "../scripts/packages.mjs";
import { type Environment, environment, git, outputs, run, temporaryDirectory } from "./support.ts";

// A Cargo workspace whose package `mara` has the version, committed and pushed to `origin`.
function workspace(directory: string, env: Environment, version: string) {
  const origin = path.join(directory, "origin.git");
  const checkout = path.join(directory, "checkout");
  git(directory, env, "init", "-q", "--bare", origin);
  fs.mkdirSync(path.join(checkout, "src"), { recursive: true });
  fs.writeFileSync(path.join(checkout, "src", "lib.rs"), "");
  fs.writeFileSync(
    path.join(checkout, "Cargo.toml"),
    `[package]\nname = "mara"\nversion = "${version}"\nedition = "2021"\n`,
  );
  fs.writeFileSync(
    path.join(checkout, "Cargo.lock"),
    `version = 4\n\n[[package]]\nname = "mara"\nversion = "${version}"\n`,
  );
  fs.copyFileSync(
    path.join(root, "rust-toolchain.toml"),
    path.join(checkout, "rust-toolchain.toml"),
  );
  git(checkout, env, "init", "-q", "-b", "main");
  git(checkout, env, "add", ".");
  git(checkout, env, "commit", "-q", "-m", "version");
  git(checkout, env, "remote", "add", "origin", origin);
  git(checkout, env, "push", "-q", "origin", "main");
  return checkout;
}

interface Dispatch {
  version?: string;
  dryRun?: "true" | "false";
  ref?: string;
  setUp?: (fixture: { checkout: string; env: Environment }) => void;
}

async function prepare(
  t: TestContext,
  {
    version = "0.4.0-rc.2",
    dryRun = "true",
    ref = "refs/heads/main",
    setUp = () => {},
  }: Dispatch = {},
) {
  const directory = temporaryDirectory(t);
  const env = environment(directory, {
    DRY_RUN: dryRun,
    REF: ref,
  });
  const checkout = workspace(directory, env, version);
  setUp({ checkout, env });
  const result = await run("release-prepare.sh", [], { cwd: checkout, env });
  return { result, outputs: outputs(env), checkout, env };
}

test("a dispatch records the commit, the version and the packages", async (t) => {
  const { result, outputs: recorded, checkout, env } = await prepare(t, { dryRun: "false" });
  assert.equal(result.status, 0, result.output);
  assert.deepEqual(recorded, {
    sha: git(checkout, env, "rev-parse", "HEAD"),
    version: "0.4.0-rc.2",
    packages: JSON.stringify(releasePackages("0.4.0-rc.2")),
  });
  const packages: ReturnType<typeof releasePackages> = JSON.parse(recorded.packages);
  // Written out, because the script takes its list from `releasePackages`.
  assert.deepEqual(
    packages.toSorted((a, b) => (a.name < b.name ? -1 : 1)),
    [
      { name: "@convesoft/mara", native: false, tarball: "convesoft-mara-0.4.0-rc.2.tgz" },
      {
        name: "@convesoft/mara-linux-arm64-gnu",
        native: true,
        tarball: "convesoft-mara-linux-arm64-gnu-0.4.0-rc.2.tgz",
      },
      {
        name: "@convesoft/mara-linux-x64-gnu",
        native: true,
        tarball: "convesoft-mara-linux-x64-gnu-0.4.0-rc.2.tgz",
      },
    ],
  );
  // Native packages first, the dispatcher last.
  assert.deepEqual(
    packages.map((entry) => entry.native),
    packages.map((entry) => entry.native).toSorted((a, b) => Number(b) - Number(a)),
  );
  assert.equal(packages.at(-1)?.name, "@convesoft/mara");
});

test("a version without a prerelease part is allowed", async (t) => {
  const { result, outputs: recorded } = await prepare(t, { version: "0.4.0" });
  assert.equal(result.status, 0, result.output);
  assert.equal(recorded.version, "0.4.0");
});

for (const [label, options, message] of [
  [
    "a version with build metadata",
    { version: "0.4.0+build.1" },
    /::error::the version "0\.4\.0\+build\.1" is not SemVer/,
  ],
  [
    "a publication from another ref",
    { dryRun: "false", ref: "refs/heads/work" },
    /::error::a publication runs only from refs\/heads\/main, not refs\/heads\/work/,
  ],
] as const) {
  test(`Prepare refuses ${label}`, async (t) => {
    const { result, outputs: recorded } = await prepare(t, options);
    assert.equal(result.status, 1, result.output);
    assert.match(result.stdout, message);
    assert.deepEqual(recorded, {});
  });
}

test("a dry run from another ref is allowed", async (t) => {
  const { result } = await prepare(t, { ref: "refs/heads/work" });
  assert.equal(result.status, 0, result.output);
});

test("Prepare succeeds when origin already has the version's tag", async (t) => {
  const {
    result,
    outputs: recorded,
    checkout,
    env,
  } = await prepare(t, {
    dryRun: "false",
    setUp: ({ checkout, env }) => {
      git(checkout, env, "tag", "v0.4.0-rc.2");
      git(checkout, env, "push", "-q", "origin", "v0.4.0-rc.2");
      git(checkout, env, "tag", "-d", "v0.4.0-rc.2");
    },
  });
  assert.equal(result.status, 0, result.output);
  assert.deepEqual(recorded, {
    sha: git(checkout, env, "rev-parse", "HEAD"),
    version: "0.4.0-rc.2",
    packages: JSON.stringify(releasePackages("0.4.0-rc.2")),
  });
});
