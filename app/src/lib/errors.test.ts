import { describe, expect, it } from "vitest";
import { explainSimulationError, isWalletRejection } from "./errors";

const contractError = (code: number) => `HostError: Error(Contract, #${code})\nEvent log`;

describe("explainSimulationError", () => {
  it("explains market errors", () => {
    expect(explainSimulationError(contractError(7), "market")).toMatch(/already settled/);
    expect(explainSimulationError(contractError(15), "market")).toMatch(/few minutes/);
    expect(explainSimulationError(contractError(3), "market")).toMatch(/already exists/);
  });

  it("tells a missing position from a missing XLM balance", () => {
    expect(explainSimulationError(contractError(10), "close")).toMatch(/not written/);
    expect(explainSimulationError(contractError(10), "market")).toMatch(/not hold enough/);
    expect(explainSimulationError(contractError(100), "market")).toMatch(/not hold enough/);
  });

  it("explains the faucet cooldown", () => {
    expect(explainSimulationError(contractError(1), "faucet")).toMatch(/24 hours/);
  });

  it("falls back for unknown errors", () => {
    expect(explainSimulationError(contractError(999), "market")).toMatch(/error 999/);
    expect(explainSimulationError("timeout", "market")).toMatch(/Try again/);
  });
});

describe("isWalletRejection", () => {
  it("recognises the wallet's user-rejected code", () => {
    expect(isWalletRejection({ code: -4, message: "The user rejected this request." })).toBe(true);
  });

  it("ignores other errors", () => {
    expect(isWalletRejection({ code: -1, message: "Internal error" })).toBe(false);
    expect(isWalletRejection(new TypeError("Cannot convert undefined or null to object"))).toBe(
      false,
    );
    expect(isWalletRejection(null)).toBe(false);
  });
});
