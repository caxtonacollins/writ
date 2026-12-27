import { describe, expect, it } from "vitest";
import {
  collateralFor,
  formatTimeLeft,
  formatUnits,
  parseUnits,
  parseUtcDateTime,
  premium,
  toUtcDateTime,
} from "./format";

describe("parseUnits", () => {
  it("parses decimals exactly", () => {
    expect(parseUnits("12.5")).toBe(125_000_000n);
    expect(parseUnits(".0000001")).toBe(1n);
    expect(parseUnits(" 3 ")).toBe(30_000_000n);
  });

  it("rejects anything that is not a positive decimal", () => {
    for (const text of ["", "0", "-1", "1e3", "1.12345678", "abc", "."]) {
      expect(parseUnits(text)).toBeNull();
    }
  });
});

describe("formatUnits", () => {
  it("keeps full precision without trailing zeros", () => {
    expect(formatUnits(125_000_000n)).toBe("12.5");
    expect(formatUnits(12_345_670_000_000n)).toBe("1,234,567");
    expect(formatUnits(-1n)).toBe("-0.0000001");
  });
});

describe("contract rounding", () => {
  it("rounds premiums and put collateral up", () => {
    expect(premium(1n, 200_000n)).toBe(1n);
    expect(premium(40_000_000n, 200_000n)).toBe(800_000n);
    expect(collateralFor("Put", 4_500_000n, 1n)).toBe(1n);
    expect(collateralFor("Call", 4_500_000n, 7n)).toBe(7n);
  });
});

describe("formatTimeLeft", () => {
  it("uses the two largest units", () => {
    expect(formatTimeLeft(13 * 86_400 + 5 * 3_600 + 59)).toBe("13 d 5 h left");
    expect(formatTimeLeft(2 * 3_600 + 30 * 60)).toBe("2 h 30 min left");
    expect(formatTimeLeft(150)).toBe("2 min left");
  });

  it("never shows zero minutes before expiry", () => {
    expect(formatTimeLeft(20)).toBe("1 min left");
    expect(formatTimeLeft(0)).toBe("expired");
  });
});

describe("UTC date-time inputs", () => {
  it("reads datetime-local values as UTC", () => {
    expect(parseUtcDateTime("2027-01-10T08:00")).toBe(1_799_568_000);
    expect(toUtcDateTime(1_799_568_000)).toBe("2027-01-10T08:00");
  });

  it("rejects malformed values", () => {
    expect(parseUtcDateTime("")).toBeNull();
    expect(parseUtcDateTime("2027-13-40T08:00")).toBeNull();
  });
});
