import { test } from "vitest";

// @mara verifies REQ-CRASH
test("before the crash", () => {});
test("crashes", () => {
  process.kill(process.pid, "SIGKILL");
});
