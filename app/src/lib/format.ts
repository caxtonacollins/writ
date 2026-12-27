const DECIMALS = 7;
const UNIT = 10n ** BigInt(DECIMALS);

export function toNumber(units: bigint): number {
  return Number(units) / Number(UNIT);
}

/** Parses a plain decimal such as "12.5" to base units, or returns null when it is not positive. */
export function parseUnits(text: string): bigint | null {
  const match = /^(\d*)(?:\.(\d{0,7}))?$/.exec(text.trim());
  if (!match) {
    return null;
  }
  const whole = BigInt(match[1] || "0");
  const fraction = BigInt((match[2] ?? "").padEnd(DECIMALS, "0"));
  const units = whole * UNIT + fraction;
  return units > 0n ? units : null;
}

/** Formats base units exactly, without trailing zeros. */
export function formatUnits(units: bigint): string {
  const sign = units < 0n ? "-" : "";
  const value = units < 0n ? -units : units;
  const fraction = (value % UNIT).toString().padStart(DECIMALS, "0").replace(/0+$/, "");
  const whole = (value / UNIT).toLocaleString("en-US");
  return `${sign}${whole}${fraction ? `.${fraction}` : ""}`;
}

export function formatUsd(value: number): string {
  return value.toFixed(5);
}

export function formatExpiry(seconds: bigint): string {
  return new Date(Number(seconds) * 1000).toLocaleString("en-GB", {
    day: "numeric",
    month: "short",
    year: "numeric",
    hour: "2-digit",
    minute: "2-digit",
    timeZone: "UTC",
    timeZoneName: "short",
  });
}

export function shortAddress(address: string): string {
  return `${address.slice(0, 4)}…${address.slice(-4)}`;
}

/** Cost of `amount` options at `price`, rounded up exactly as the contract does. */
export function premium(amount: bigint, price: bigint): bigint {
  return (amount * price + UNIT - 1n) / UNIT;
}

/** Collateral needed to write `amount` options, rounded up exactly as the contract does. */
export function collateralFor(kind: "Call" | "Put", strike: bigint, amount: bigint): bigint {
  return kind === "Call" ? amount : premium(amount, strike);
}

export function formatTimeLeft(seconds: number): string {
  if (seconds <= 0) {
    return "expired";
  }
  const days = Math.floor(seconds / 86_400);
  const hours = Math.floor((seconds % 86_400) / 3_600);
  const minutes = Math.floor((seconds % 3_600) / 60);
  if (days > 0) {
    return `${days} d ${hours} h left`;
  }
  if (hours > 0) {
    return `${hours} h ${minutes} min left`;
  }
  return `${Math.max(minutes, 1)} min left`;
}

/** Reads a datetime-local value such as "2027-01-10T08:00" as UTC, in unix seconds. */
export function parseUtcDateTime(text: string): number | null {
  if (!/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}$/.test(text)) {
    return null;
  }
  const millis = Date.parse(`${text}:00Z`);
  return Number.isNaN(millis) ? null : millis / 1000;
}

export function toUtcDateTime(seconds: number): string {
  return new Date(seconds * 1000).toISOString().slice(0, 16);
}
