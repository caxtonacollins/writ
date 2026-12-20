import { expect, it } from "vitest";
import { contractErrorName } from "./errors";

it("names market errors", () => {
  expect(contractErrorName("HostError: Error(Contract, #15)\nEvent log")).toBe(
    "OraclePriceBeforeExpiry",
  );
});

it("returns null for anything else", () => {
  expect(contractErrorName("HostError: Error(Contract, #999)")).toBeNull();
  expect(contractErrorName("timeout")).toBeNull();
});
