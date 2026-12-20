import type { Kind } from "./market";

const SECONDS_PER_YEAR = 365 * 86_400;

export interface PricingInput {
  kind: Kind;
  spot: number;
  strike: number;
  secondsToExpiry: number;
  volatility: number;
}

/** Abramowitz and Stegun 26.2.17, accurate to about 7.5e-8. */
export function normalCdf(x: number): number {
  if (x < 0) {
    return 1 - normalCdf(-x);
  }
  const t = 1 / (1 + 0.2316419 * x);
  const polynomial =
    t *
    (0.31938153 + t * (-0.356563782 + t * (1.781477937 + t * (-1.821255978 + t * 1.330274429))));
  return 1 - (Math.exp((-x * x) / 2) / Math.sqrt(2 * Math.PI)) * polynomial;
}

/** Black-Scholes value in USD of an option on one XLM, with a zero interest rate. */
export function blackScholes(input: PricingInput): number {
  const { kind, spot, strike, secondsToExpiry, volatility } = input;
  const deviation = volatility * Math.sqrt(Math.max(secondsToExpiry, 0) / SECONDS_PER_YEAR);
  if (deviation === 0) {
    return Math.max(kind === "Call" ? spot - strike : strike - spot, 0);
  }
  const d1 = Math.log(spot / strike) / deviation + deviation / 2;
  const d2 = d1 - deviation;
  return kind === "Call"
    ? spot * normalCdf(d1) - strike * normalCdf(d2)
    : strike * normalCdf(-d2) - spot * normalCdf(-d1);
}
