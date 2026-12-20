import { describe, expect, it } from "vitest";
import { seriesToSettle } from "./selector";

const NOW = 1_800_000_000;
const series = (id: number, expiry: number, settled = false) => ({
  id,
  expiry: BigInt(expiry),
  settled,
});

describe("seriesToSettle", () => {
  it("selects series from the moment they expire", () => {
    const list = [series(1, NOW - 1), series(2, NOW), series(3, NOW + 1)];
    expect(seriesToSettle(list, NOW + 0.9).map((item) => item.id)).toEqual([1, 2]);
  });

  it("skips settled series", () => {
    expect(seriesToSettle([series(1, NOW - 100, true)], NOW)).toEqual([]);
  });

  it("handles an empty market", () => {
    expect(seriesToSettle([], NOW)).toEqual([]);
  });
});
