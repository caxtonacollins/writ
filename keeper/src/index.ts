import { setTimeout as sleep } from "node:timers/promises";
import { loadConfig } from "./config";
import { createClient, describeError, settleExpired } from "./keeper";

function log(message: string): void {
  console.log(`${new Date().toISOString()} ${message}`);
}

const config = loadConfig();
const client = createClient(config);
log(`Keeper ${config.keypair.publicKey()} watching market ${config.marketId}`);

for (;;) {
  try {
    await settleExpired(client, log);
  } catch (error) {
    log(`Poll failed: ${describeError(error)}`);
  }
  await sleep(config.pollMilliseconds);
}
