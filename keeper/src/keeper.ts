import { basicNodeSigner } from "@stellar/stellar-sdk/contract";
import { Api } from "@stellar/stellar-sdk/rpc";
import type { KeeperConfig } from "./config";
import { Client, type Series } from "./contracts/market";
import { contractErrorName } from "./errors";
import { seriesToSettle } from "./selector";

const PAGE_SIZE = 50;
const RETRYABLE_ERRORS = new Set(["OracleStale", "OraclePriceBeforeExpiry"]);

export function createClient(config: KeeperConfig): Client {
  return new Client({
    contractId: config.marketId,
    networkPassphrase: config.networkPassphrase,
    rpcUrl: config.rpcUrl,
    publicKey: config.keypair.publicKey(),
    ...basicNodeSigner(config.keypair, config.networkPassphrase),
  });
}

export async function settleExpired(client: Client, log: (message: string) => void): Promise<void> {
  const expired = seriesToSettle(await fetchAllSeries(client), Date.now() / 1000);
  for (const series of expired) {
    try {
      log(await settle(client, series.id));
    } catch (error) {
      log(`Series ${series.id}: ${describeError(error)}`);
    }
  }
}

async function fetchAllSeries(client: Client): Promise<Series[]> {
  const all: Series[] = [];
  for (;;) {
    const page = (await client.list_series({ offset: all.length, limit: PAGE_SIZE })).result;
    const items = page.unwrap();
    all.push(...items);
    if (items.length < PAGE_SIZE) {
      return all;
    }
  }
}

async function settle(client: Client, seriesId: number): Promise<string> {
  const transaction = await client.settle({ series_id: seriesId });
  const { simulation } = transaction;
  if (simulation && Api.isSimulationError(simulation)) {
    const reason = contractErrorName(simulation.error) ?? simulation.error;
    return RETRYABLE_ERRORS.has(reason)
      ? `Series ${seriesId}: waiting for an oracle price (${reason})`
      : `Series ${seriesId}: cannot settle yet (${reason})`;
  }
  const sent = await transaction.signAndSend();
  sent.result.unwrap();
  return `Series ${seriesId}: settled in ${sent.sendTransactionResponse?.hash}`;
}

export function describeError(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}
