import { Errors } from "./contracts/market";

/** Returns the market error named in a failed simulation, or null when there is none. */
export function contractErrorName(error: string): string | null {
  const code = Number(/Error\(Contract, #(\d+)\)/.exec(error)?.[1]);
  return Errors[code as keyof typeof Errors]?.message ?? null;
}
