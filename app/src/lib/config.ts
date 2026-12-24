import deployment from "../../../deployments/testnet.json";

export const NETWORK_PASSPHRASE = "Test SDF Network ; September 2015";
export const RPC_URL = import.meta.env.VITE_RPC_URL || "https://soroban-testnet.stellar.org";
export const MARKET_ID = deployment.market;
export const USDC_ID = deployment.mockUsdc;
export const XLM_ID = deployment.xlm;
export const REFLECTOR_ID = deployment.reflector;
export const FRIENDBOT_URL = "https://friendbot.stellar.org";
export const SOURCE_URL = "https://github.com/caxtonacollins/writ";

export const transactionUrl = (hash: string) =>
  `https://stellar.expert/explorer/testnet/tx/${hash}`;
export const contractUrl = (id: string) => `https://stellar.expert/explorer/testnet/contract/${id}`;
