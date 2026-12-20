import { describe, expect, it } from "vitest";
import { blackScholes, normalCdf } from "./pricing";

const YEAR = 365 * 86_400;
const base = { spot: 100, strike: 100, secondsToExpiry: YEAR, volatility: 0.2 };

describe("normalCdf", () => {
  it("matches published values", () => {
    expect(normalCdf(0)).toBeCloseTo(0.5, 6);
    expect(normalCdf(1.96)).toBeCloseTo(0.9750021, 6);
    expect(normalCdf(-1)).toBeCloseTo(0.1586553, 6);
  });
});

describe("blackScholes", () => {
  it("prices an at-the-money option", () => {
    expect(blackScholes({ ...base, kind: "Call" })).toBeCloseTo(7.9656, 3);
    expect(blackScholes({ ...base, kind: "Put" })).toBeCloseTo(7.9656, 3);
  });

  it("satisfies put-call parity", () => {
    const terms = { spot: 0.12, strike: 0.13, secondsToExpiry: 14 * 86_400, volatility: 0.6 };
    const call = blackScholes({ ...terms, kind: "Call" });
    const put = blackScholes({ ...terms, kind: "Put" });
    expect(call - put).toBeCloseTo(0.12 - 0.13, 8);
  });

  it("returns intrinsic value at expiry or without volatility", () => {
    const expired = { spot: 90, strike: 100, secondsToExpiry: 0, volatility: 0.6 };
    expect(blackScholes({ ...expired, kind: "Put" })).toBe(10);
    expect(blackScholes({ ...expired, kind: "Call" })).toBe(0);
    expect(blackScholes({ ...base, volatility: 0, spot: 110, kind: "Call" })).toBe(10);
  });
});
