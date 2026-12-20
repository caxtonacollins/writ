import { existsSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { Keypair, Networks } from "@stellar/stellar-sdk";

const ENV_FILE = fileURLToPath(new URL("../../.env", import.meta.url));
const DEPLOYMENT_FILE = new URL("../../deployments/testnet.json", import.meta.url);
const DEFAULT_POLL_SECONDS = 30;

export interface KeeperConfig {
  keypair: Keypair;
  marketId: string;
  networkPassphrase: string;
  pollMilliseconds: number;
  rpcUrl: string;
}

export function loadConfig(): KeeperConfig {
  if (existsSync(ENV_FILE)) {
    process.loadEnvFile(ENV_FILE);
  }
  const secret = process.env["KEEPER_SECRET"];
  if (!secret) {
    throw new Error("KEEPER_SECRET is missing. Set it in .env to a funded testnet secret key.");
  }
  const pollSeconds = Number(process.env["KEEPER_POLL_SECONDS"] || DEFAULT_POLL_SECONDS);
  if (!Number.isFinite(pollSeconds) || pollSeconds <= 0) {
    throw new Error("KEEPER_POLL_SECONDS must be a positive number.");
  }
  const deployment = JSON.parse(readFileSync(DEPLOYMENT_FILE, "utf8")) as { market: string };
  return {
    keypair: Keypair.fromSecret(secret),
    marketId: deployment.market,
    networkPassphrase: Networks.TESTNET,
    pollMilliseconds: pollSeconds * 1000,
    rpcUrl: process.env["RPC_URL"] || "https://soroban-testnet.stellar.org",
  };
}
