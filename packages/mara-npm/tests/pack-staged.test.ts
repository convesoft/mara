// The registry that the install verification stages for npx, on packed tarballs. Each test packs them
// in a workspace of its own.

import assert from "node:assert/strict";
import fs from "node:fs";
import { test } from "vitest";
import { hostPlatform } from "../scripts/packages.mjs";
import { startStagedRegistry } from "../scripts/staged-registry.mjs";
import { nativeTarball, pack, verify, version, workspace } from "./pack-support.ts";
import { startRegistry } from "./support.ts";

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
