import type { AssembledTransaction } from "@stellar/stellar-sdk/contract";
import { Api } from "@stellar/stellar-sdk/rpc";
import { Client as MarketClient, type Ask, type Series } from "../contracts/market";
import { Client as UsdcClient } from "../contracts/mockUsdc";
import { MARKET_ID, NETWORK_PASSPHRASE, RPC_URL, USDC_ID, XLM_ID } from "./config";
import { explainSimulationError, isWalletRejection, type ErrorSource } from "./errors";
import { fetchBalance, fetchSpot, transactionSucceeded } from "./rpc";
import { signerFor } from "./wallet";

export type Kind = Series["kind"]["tag"];

export interface SeriesView extends Series {
  asks: Ask[];
}

export interface Holding {
  series: SeriesView;
  written: bigint;
  held: bigint;
}

export interface MarketData {
  spot: number;
  series: SeriesView[];
}

export interface AccountData {
  xlm: bigint;
  usdc: bigint;
  holdings: Holding[];
}

const PAGE_SIZE = 50;

function marketClient(address?: string): MarketClient {
  return new MarketClient({
    contractId: MARKET_ID,
    networkPassphrase: NETWORK_PASSPHRASE,
    rpcUrl: RPC_URL,
    ...(address ? signerFor(address) : {}),
  });
}

async function fetchPages<T>(load: (offset: number) => Promise<T[]>): Promise<T[]> {
  const all: T[] = [];
  for (;;) {
    const page = await load(all.length);
    all.push(...page);
    if (page.length < PAGE_SIZE) {
      return all;
    }
  }
}

export async function fetchMarket(): Promise<MarketData> {
  const client = marketClient();
  const [spot, series] = await Promise.all([
    fetchSpot(),
    fetchPages(async (offset) =>
      (await client.list_series({ offset, limit: PAGE_SIZE })).result.unwrap(),
    ),
  ]);
  const withAsks = await Promise.all(
    series.map(async (item) => {
      const asks = await fetchPages(async (offset) =>
        (await client.list_asks({ series_id: item.id, offset, limit: PAGE_SIZE })).result.unwrap(),
      );
      return { ...item, asks: asks.sort((a, b) => (a.price < b.price ? -1 : 1)) };
    }),
  );
  return { spot, series: withAsks };
}

export async function fetchAccount(address: string, series: SeriesView[]): Promise<AccountData> {
  const client = marketClient();
  const [xlm, usdc, holdings] = await Promise.all([
    fetchBalance(XLM_ID, address),
    fetchBalance(USDC_ID, address),
    Promise.all(
      series.map(async (item) => {
        const [position, held] = await Promise.all([
          client.position({ writer: address, series_id: item.id }),
          fetchBalance(item.token, address),
        ]);
        return { series: item, written: position.result, held };
      }),
    ),
  ]);
  return { xlm, usdc, holdings };
}

function toHex(bytes: Uint8Array): string {
  return Array.from(bytes, (byte) => byte.toString(16).padStart(2, "0")).join("");
}

async function hashIfLanded<T>(
  transaction: AssembledTransaction<T>,
  error: unknown,
): Promise<string | null> {
  if (!transaction.built || isWalletRejection(error)) {
    return null;
  }
  const hash = toHex(transaction.built.hash());
  try {
    return (await transactionSucceeded(hash)) ? hash : null;
  } catch {
    return null;
  }
}

async function send<T>(
  transaction: AssembledTransaction<T>,
  source: ErrorSource = "market",
): Promise<string> {
  const { simulation } = transaction;
  if (simulation && Api.isSimulationError(simulation)) {
    throw new Error(explainSimulationError(simulation.error, source));
  }
  let sent: Awaited<ReturnType<typeof transaction.signAndSend>>;
  try {
    sent = await transaction.signAndSend();
  } catch (error) {
    const landedHash = await hashIfLanded(transaction, error);
    if (landedHash) {
      return landedHash;
    }
    throw error;
  }
  const status = sent.getTransactionResponse?.status;
  const hash = sent.sendTransactionResponse?.hash;
  if (status !== "SUCCESS" || !hash) {
    throw new Error("The transaction did not succeed, so no tokens moved. Try again.");
  }
  return hash;
}

export const actions = {
  createSeries: async (address: string, kind: Kind, strike: bigint, expiry: bigint) =>
    send(
      await marketClient(address).create_series({
        kind: { tag: kind, values: undefined },
        strike,
        expiry,
      }),
    ),
  write: async (address: string, seriesId: number, amount: bigint) =>
    send(await marketClient(address).write({ writer: address, series_id: seriesId, amount })),
  close: async (address: string, seriesId: number, amount: bigint) =>
    send(
      await marketClient(address).close({ writer: address, series_id: seriesId, amount }),
      "close",
    ),
  postAsk: async (address: string, seriesId: number, amount: bigint, price: bigint) =>
    send(
      await marketClient(address).post_ask({ seller: address, series_id: seriesId, amount, price }),
    ),
  cancelAsk: async (address: string, askId: bigint) =>
    send(await marketClient(address).cancel_ask({ seller: address, ask_id: askId })),
  fill: async (address: string, askId: bigint, amount: bigint) =>
    send(await marketClient(address).fill({ buyer: address, ask_id: askId, amount })),
  settle: async (address: string, seriesId: number) =>
    send(await marketClient(address).settle({ series_id: seriesId })),
  exercise: async (address: string, seriesId: number, amount: bigint) =>
    send(await marketClient(address).exercise({ holder: address, series_id: seriesId, amount })),
  reclaim: async (address: string, seriesId: number) =>
    send(await marketClient(address).reclaim({ writer: address, series_id: seriesId })),
  faucet: async (address: string) => {
    const client = new UsdcClient({
      contractId: USDC_ID,
      networkPassphrase: NETWORK_PASSPHRASE,
      rpcUrl: RPC_URL,
      ...signerFor(address),
    });
    return send(await client.faucet({ to: address }), "faucet");
  },
};
