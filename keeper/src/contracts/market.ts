import { Buffer } from "buffer";
import { Address } from "@stellar/stellar-sdk";
import {
  AssembledTransaction,
  Client as ContractClient,
  ClientOptions as ContractClientOptions,
  MethodOptions,
  Result,
  Spec as ContractSpec,
} from "@stellar/stellar-sdk/contract";
import type {
  u32,
  i32,
  u64,
  i64,
  u128,
  i128,
  u256,
  i256,
  Option,
  Timepoint,
  Duration,
} from "@stellar/stellar-sdk/contract";
export * from "@stellar/stellar-sdk";
export * as contract from "@stellar/stellar-sdk/contract";
export * as rpc from "@stellar/stellar-sdk/rpc";

if (typeof window !== "undefined") {
  //@ts-ignore Buffer exists
  window.Buffer = window.Buffer || Buffer;
}





export interface Ask {
  amount: i128;
  id: u64;
  price: i128;
  seller: string;
  series_id: u32;
}


export interface Config {
  max_deviation_bps: u32;
  max_primary_age: u64;
  max_secondary_age: u64;
  min_expiry_delay: u64;
  option_token_wasm: Buffer;
  primary_asset: string;
  primary_oracle: string;
  secondary_decimals: u32;
  secondary_feed: string;
  secondary_oracle: string;
  usdc: string;
  xlm: string;
}


/**
 * One option contract: every token of a series shares kind, strike and expiry.
 */
export interface Series {
  collateral: string;
  expiry: u64;
  id: u32;
  kind: OptionKind;
  payoff_per_unit: i128;
  settled: boolean;
  settlement_price: i128;
  settlement_time: u64;
  strike: i128;
  token: string;
  total_written: i128;
}

export type OptionKind = {tag: "Call", values: void} | {tag: "Put", values: void};

export const Errors = {
  1: {message:"InvalidStrike"},
  2: {message:"InvalidExpiry"},
  3: {message:"SeriesExists"},
  4: {message:"SeriesNotFound"},
  5: {message:"Expired"},
  6: {message:"NotExpired"},
  7: {message:"AlreadySettled"},
  8: {message:"NotSettled"},
  9: {message:"InvalidAmount"},
  10: {message:"InsufficientPosition"},
  11: {message:"AskNotFound"},
  12: {message:"NotAskOwner"},
  13: {message:"OracleUnavailable"},
  14: {message:"OracleStale"},
  15: {message:"OraclePriceBeforeExpiry"},
  16: {message:"OracleDeviation"},
  17: {message:"MathOverflow"},
  18: {message:"NothingToReclaim"}
}










export interface Client {
  /**
   * Construct and simulate a fill transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Buys `amount` options from an ask, paying the seller directly in USDC.
   * The premium rounds up so that no fill is free.
   */
  fill: ({buyer, ask_id, amount}: {buyer: string, ask_id: u64, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a close transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Burns the writer's own option tokens before expiry and returns their collateral.
   */
  close: ({writer, series_id, amount}: {writer: string, series_id: u32, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a write transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Locks collateral and mints `amount` option tokens to the writer.
   */
  write: ({writer, series_id, amount}: {writer: string, series_id: u32, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a config transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  config: (options?: MethodOptions) => Promise<AssembledTransaction<Config>>

  /**
   * Construct and simulate a settle transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Fixes the settlement price of an expired series from the oracles. Anyone may call it.
   */
  settle: ({series_id}: {series_id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_ask transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  get_ask: ({ask_id}: {ask_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<Ask>>>

  /**
   * Construct and simulate a reclaim transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the collateral a settled series did not owe to holders.
   */
  reclaim: ({writer, series_id}: {writer: string, series_id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a exercise transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Burns option tokens of a settled series and pays their payoff.
   */
  exercise: ({holder, series_id, amount}: {holder: string, series_id: u32, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a position transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns how many options `writer` has written and not yet closed or reclaimed.
   */
  position: ({writer, series_id}: {writer: string, series_id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a post_ask transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Escrows option tokens for sale at `price` USDC per option.
   */
  post_ask: ({seller, series_id, amount, price}: {seller: string, series_id: u32, amount: i128, price: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<u64>>>

  /**
   * Construct and simulate a list_asks transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Lists up to 50 open asks of a series, skipping the first `offset`.
   */
  list_asks: ({series_id, offset, limit}: {series_id: u32, offset: u32, limit: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<Array<Ask>>>>

  /**
   * Construct and simulate a cancel_ask transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the unsold part of an ask to its seller, before or after expiry.
   */
  cancel_ask: ({seller, ask_id}: {seller: string, ask_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_series transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  get_series: ({series_id}: {series_id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<Series>>>

  /**
   * Construct and simulate a list_series transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Lists up to 50 series in creation order, skipping the first `offset`.
   */
  list_series: ({offset, limit}: {offset: u32, limit: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<Array<Series>>>>

  /**
   * Construct and simulate a series_count transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  series_count: (options?: MethodOptions) => Promise<AssembledTransaction<u32>>

  /**
   * Construct and simulate a create_series transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Opens a new option series and deploys its token. Anyone may call it.
   */
  create_series: ({kind, strike, expiry}: {kind: OptionKind, strike: i128, expiry: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<u32>>>

}
export class Client extends ContractClient {
  static async deploy<T = Client>(
        /** Constructor/Initialization Args for the contract's `__constructor` method */
        {config}: {config: Config},
    /** Options for initializing a Client as well as for calling a method, with extras specific to deploying. */
    options: MethodOptions &
      Omit<ContractClientOptions, "contractId"> & {
        /** The hash of the Wasm blob, which must already be installed on-chain. */
        wasmHash: Buffer | string;
        /** Salt used to generate the contract's ID. Passed through to {@link Operation.createCustomContract}. Default: random. */
        salt?: Buffer | Uint8Array;
        /** The format used to decode `wasmHash`, if it's provided as a string. */
        format?: "hex" | "base64";
      }
  ): Promise<AssembledTransaction<T>> {
    return ContractClient.deploy({config}, options)
  }
  constructor(public readonly options: ContractClientOptions) {
    super(
      new ContractSpec([ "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",
        "AAAAAAAAAEhSZXR1cm5zIHRoZSB1bnNvbGQgcGFydCBvZiBhbiBhc2sgdG8gaXRzIHNlbGxlciwgYmVmb3JlIG9yIGFmdGVyIGV4cGlyeS4AAAAKY2FuY2VsX2FzawAAAAAAAgAAAAAAAAAGc2VsbGVyAAAAAAATAAAAAAAAAAZhc2tfaWQAAAAAAAYAAAABAAAD6QAAAAIAAAfQAAAABUVycm9yAAAA",
        "AAAAAAAAAAAAAAAKZ2V0X3NlcmllcwAAAAAAAQAAAAAAAAAJc2VyaWVzX2lkAAAAAAAABAAAAAEAAAPpAAAH0AAAAAZTZXJpZXMAAAAAB9AAAAAFRXJyb3IAAAA=",
        "AAAAAAAAAEVMaXN0cyB1cCB0byA1MCBzZXJpZXMgaW4gY3JlYXRpb24gb3JkZXIsIHNraXBwaW5nIHRoZSBmaXJzdCBgb2Zmc2V0YC4AAAAAAAALbGlzdF9zZXJpZXMAAAAAAgAAAAAAAAAGb2Zmc2V0AAAAAAAEAAAAAAAAAAVsaW1pdAAAAAAAAAQAAAABAAAD6QAAA+oAAAfQAAAABlNlcmllcwAAAAAH0AAAAAVFcnJvcgAAAA==",
        "AAAAAAAAAAAAAAAMc2VyaWVzX2NvdW50AAAAAAAAAAEAAAAE",
        "AAAAAAAAAAAAAAANX19jb25zdHJ1Y3RvcgAAAAAAAAEAAAAAAAAABmNvbmZpZwAAAAAH0AAAAAZDb25maWcAAAAAAAA=",
        "AAAAAAAAAERPcGVucyBhIG5ldyBvcHRpb24gc2VyaWVzIGFuZCBkZXBsb3lzIGl0cyB0b2tlbi4gQW55b25lIG1heSBjYWxsIGl0LgAAAA1jcmVhdGVfc2VyaWVzAAAAAAAAAwAAAAAAAAAEa2luZAAAB9AAAAAKT3B0aW9uS2luZAAAAAAAAAAAAAZzdHJpa2UAAAAAAAsAAAAAAAAABmV4cGlyeQAAAAAABgAAAAEAAAPpAAAABAAAB9AAAAAFRXJyb3IAAAA=",
        "AAAAAQAAAAAAAAAAAAAAA0FzawAAAAAFAAAAAAAAAAZhbW91bnQAAAAAAAsAAAAAAAAAAmlkAAAAAAAGAAAAAAAAAAVwcmljZQAAAAAAAAsAAAAAAAAABnNlbGxlcgAAAAAAEwAAAAAAAAAJc2VyaWVzX2lkAAAAAAAABA==",
        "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" ]),
      options
    )
  }
  public readonly fromJSON = {
    fill: this.txFromJSON<Result<void>>,
        close: this.txFromJSON<Result<void>>,
        write: this.txFromJSON<Result<void>>,
        config: this.txFromJSON<Config>,
        settle: this.txFromJSON<Result<void>>,
        get_ask: this.txFromJSON<Result<Ask>>,
        reclaim: this.txFromJSON<Result<i128>>,
        exercise: this.txFromJSON<Result<i128>>,
        position: this.txFromJSON<i128>,
        post_ask: this.txFromJSON<Result<u64>>,
        list_asks: this.txFromJSON<Result<Array<Ask>>>,
        cancel_ask: this.txFromJSON<Result<void>>,
        get_series: this.txFromJSON<Result<Series>>,
        list_series: this.txFromJSON<Result<Array<Series>>>,
        series_count: this.txFromJSON<u32>,
        create_series: this.txFromJSON<Result<u32>>
  }
}