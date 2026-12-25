// The `tsc` case of Node tests: `tsc --strict --noEmit` of `types.ts`, a module of the test that
// imports the library by its name where the library is installed, exits with 0: the calls
// type-check, each line marked `@ts-expect-error` is an error, and no argument or result type
// holds `any` within the 24 levels that `types.ts` follows.

import { copyFileSync, mkdtempSync } from "node:fs";
import { join } from "node:path";
import { test } from "vitest";
import { fileURLToPath } from "node:url";

import { testDir } from "../support/hosts.ts";
import { install, typecheck } from "../support/library.ts";

test("the library's types check every operation and hold no any", () => {
  const dir = mkdtempSync(join(testDir, "types-"));
  install(dir, { binary: false });
  copyFileSync(fileURLToPath(new URL("./types.ts", import.meta.url)), join(dir, "types.ts"));
  typecheck(dir, "types.ts");
});
