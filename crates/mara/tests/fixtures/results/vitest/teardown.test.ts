import { afterAll, describe, test } from "vitest";

describe("cleanup", () => {
  afterAll(() => {
    throw new Error("still open");
  });
  // @mara verifies REQ-TEARDOWN
  test("closes", () => {});
});
