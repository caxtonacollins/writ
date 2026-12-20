import type { Series } from "./contracts/market";

export type SettlementState = Pick<Series, "id" | "expiry" | "settled">;

export function seriesToSettle<T extends SettlementState>(series: T[], nowSeconds: number): T[] {
  return series.filter((item) => !item.settled && item.expiry <= BigInt(Math.floor(nowSeconds)));
}
