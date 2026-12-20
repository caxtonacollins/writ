import { StellarWalletsKit } from "@creit.tech/stellar-wallets-kit/sdk";
import { AlbedoModule } from "@creit.tech/stellar-wallets-kit/modules/albedo";
import { FreighterModule } from "@creit.tech/stellar-wallets-kit/modules/freighter";
import { VarialModule } from "@creit.tech/stellar-wallets-kit/modules/varial";
import { xBullModule } from "@creit.tech/stellar-wallets-kit/modules/xbull";
import { Networks } from "@creit.tech/stellar-wallets-kit/types";
import { NETWORK_PASSPHRASE } from "./config";

StellarWalletsKit.init({
  network: Networks.TESTNET,
  modules: [new FreighterModule(), new VarialModule(), new xBullModule(), new AlbedoModule()],
});

export async function connectWallet(): Promise<string> {
  const { address } = await StellarWalletsKit.authModal();
  return address;
}

export async function disconnectWallet(): Promise<void> {
  await StellarWalletsKit.disconnect();
}

export function signerFor(address: string) {
  return {
    publicKey: address,
    signTransaction: (xdr: string) =>
      StellarWalletsKit.signTransaction(xdr, { address, networkPassphrase: NETWORK_PASSPHRASE }),
  };
}
