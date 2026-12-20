import {
  Account,
  Address,
  BASE_FEE,
  Contract,
  nativeToScVal,
  scValToNative,
  StrKey,
  TransactionBuilder,
  xdr,
} from "@stellar/stellar-sdk";
import { Api, Server } from "@stellar/stellar-sdk/rpc";
import { NETWORK_PASSPHRASE, REFLECTOR_ID, RPC_URL } from "./config";

const REFLECTOR_DECIMALS = 14;
const server = new Server(RPC_URL);
const readOnlyAccount = StrKey.encodeEd25519PublicKey(new Uint8Array(32));

async function read(contractId: string, method: string, ...args: xdr.ScVal[]): Promise<unknown> {
  const transaction = new TransactionBuilder(new Account(readOnlyAccount, "0"), {
    fee: BASE_FEE,
    networkPassphrase: NETWORK_PASSPHRASE,
  })
    .addOperation(new Contract(contractId).call(method, ...args))
    .setTimeout(30)
    .build();
  const simulation = await server.simulateTransaction(transaction);
  if (!Api.isSimulationSuccess(simulation) || !simulation.result) {
    throw new Error(`Could not read ${method} from ${contractId}`);
  }
  return scValToNative(simulation.result.retval);
}

export async function fetchBalance(token: string, owner: string): Promise<bigint> {
  return (await read(token, "balance", new Address(owner).toScVal())) as bigint;
}

export async function fetchSpot(): Promise<number> {
  const asset = nativeToScVal(["Other", "XLM"], { type: ["symbol", "symbol"] });
  const data = (await read(REFLECTOR_ID, "lastprice", asset)) as { price: bigint } | null;
  if (!data) {
    throw new Error("Reflector has no XLM price right now");
  }
  return Number(data.price) / 10 ** REFLECTOR_DECIMALS;
}
