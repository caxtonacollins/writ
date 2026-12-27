import { describe, expect, it } from "vitest";
import { explainSimulationError } from "./errors";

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
