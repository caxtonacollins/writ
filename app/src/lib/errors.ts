import { Errors } from "../contracts/market";

export type ErrorSource = "market" | "close" | "faucet";

const TOKEN_BALANCE_ERROR = 100;
const NATIVE_BALANCE_ERROR = 10;
const FAUCET_COOLDOWN_ERROR = 1;
const INSUFFICIENT_BALANCE = "Your wallet does not hold enough tokens for this.";

const MARKET_MESSAGES: Record<string, string> = {
  InvalidStrike: "The strike must be above zero.",
  InvalidExpiry: "The expiry must be at least five minutes from now.",
  SeriesExists: "A series with this type, strike and expiry already exists.",
  Expired: "This series has expired.",
  InsufficientPosition: "You have not written that many options in this series.",
  InvalidAmount: "That amount is not available.",
  AskNotFound: "This ask was already filled or cancelled.",
  NotExpired: "This series has not expired yet.",
  AlreadySettled: "This series is already settled.",
  OraclePriceBeforeExpiry:
    "The oracle has not published a price for the expiry yet. Try again in a few minutes.",
  OracleStale: "The oracle price is too old to settle with.",
  OracleDeviation: "Reflector and RedStone disagree too much to settle.",
  OracleUnavailable: "The oracle has no price right now.",
  NothingToReclaim: "You have no collateral left in this series.",
};

/**
 * Explains a failed simulation. Errors raised by a token keep their own code, so
 * code 10 means a missing position only when closing; elsewhere it comes from the
 * XLM contract and means an insufficient balance.
 */
export function explainSimulationError(error: string, source: ErrorSource): string {
  const match = /Error\(Contract, #(\d+)\)/.exec(error);
  if (!match) {
    return "The network could not simulate this transaction. Try again.";
  }
  const code = Number(match[1]);
  if (source === "faucet" && code === FAUCET_COOLDOWN_ERROR) {
    return "The faucet allows one claim per address every 24 hours.";
  }
  if (code === TOKEN_BALANCE_ERROR || (code === NATIVE_BALANCE_ERROR && source !== "close")) {
    return INSUFFICIENT_BALANCE;
  }
  const name = Errors[code as keyof typeof Errors]?.message;
  return (name && MARKET_MESSAGES[name]) ?? `The contract rejected this action (error ${code}).`;
}

const WALLET_REJECTED_CODE = -4;

export function isWalletRejection(error: unknown): boolean {
  return (
    typeof error === "object" &&
    error !== null &&
    "code" in error &&
    error.code === WALLET_REJECTED_CODE
  );
}
