import type { RunAction } from "../hooks/useWrit";
import { FRIENDBOT_URL } from "../lib/config";
import { actions } from "../lib/market";

interface FaucetProps {
  address: string | null;
  busy: boolean;
  run: RunAction;
}

export function Faucet({ address, busy, run }: FaucetProps) {
  if (!address) {
    return <p className="empty">Connect a wallet to get test funds.</p>;
  }
  return (
    <section className="panel">
      <h2>Test funds</h2>
      <p>
        Start with XLM: it creates your testnet account and pays network fees. Friendbot funds each
        new address once.
      </p>
      <a
        className="button"
        href={`${FRIENDBOT_URL}/?addr=${address}`}
        target="_blank"
        rel="noreferrer"
      >
        Get XLM from Friendbot
      </a>
      <p>Then mint 10,000 mUSDC to buy options or write puts, once every 24 hours.</p>
      <button
        className="primary"
        disabled={busy}
        onClick={() => void run("Mint 10,000 mUSDC", () => actions.faucet(address))}
      >
        Mint 10,000 mUSDC
      </button>
    </section>
  );
}
