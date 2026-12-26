import { expect, test } from "vitest";
import type { Status } from "./api";
import { clock, follow, positionAt } from "./progress";

const status = (path: string | null, position_ms: number, paused = false) =>
  ({ path, position_ms, paused }) as Status;

test("the time goes on between two answers and ignores small differences", () => {
  const first = follow(null, status("a", 10_000), 0);
  expect(positionAt(first, 700)).toBe(10_700);
  const late = follow(first, status("a", 10_970), 1_000);
  expect(positionAt(late, 1_000)).toBe(11_000);
});

test("a jump, a pause and another song are followed at once", () => {
  const first = follow(null, status("a", 10_000), 0);
  expect(positionAt(follow(first, status("a", 60_000), 1_000), 1_500)).toBe(60_500);
  expect(positionAt(follow(first, status("a", 11_000, true), 1_000), 9_000)).toBe(11_000);
  expect(positionAt(follow(first, status("b", 10_900), 1_000), 1_000)).toBe(10_900);
  expect(positionAt(follow(first, status(null, 0), 1_000), 9_000)).toBe(0);
});

test("times are written like in a music player", () => {
  expect([0, 7_900, 187_000, 3_723_000].map(clock)).toEqual(["0:00", "0:07", "3:07", "1:02:03"]);
});
