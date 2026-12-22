import { afterAll, describe, expect, it, test } from "vitest";
import { shared } from "./shared";

// @mara verifies REQ-PLAIN
test("saves a note", () => {});

// @mara verifies REQ-TABLE
test.each([1, 2])(
  "adds %i",
  (n) => {
    expect(n).toBe(1);
  },
);

describe("search", () => {
  for (const kind of ["title", "body"]) {
    // @mara verifies REQ-LOOP
    it(`finds a ${kind}`, () => {});
  }
  // @mara verifies REQ-PLAIN
  it("saves a note", () => {});
});

let runs = 0;
// @mara verifies REQ-FLAKY
test("syncs", { retry: 1 }, () => {
  runs += 1;
  expect(runs).toBe(2);
});

// @mara verifies REQ-SKIPPED
test.skip("prints", () => {});

// @mara verifies REQ-OWN-FUNCTION
const signedIn = test.extend({ user: "me" });
// @mara verifies REQ-OWN-FUNCTION
signedIn("shares", ({ user }) => {
  expect(user).toBe("me");
});

shared();

describe("cleanup", () => {
  afterAll(() => {
    throw new Error("still open");
  });
  test("closes", () => {});
});
