import { useCallback, useEffect, useState } from "react";
import { fetchAccount, fetchMarket, type AccountData, type MarketData } from "../lib/market";
import { connectWallet, disconnectWallet } from "../lib/wallet";

const REFRESH_MILLISECONDS = 30_000;

export type Notice =
  | { kind: "pending"; label: string }
  | { kind: "success"; label: string; hash: string }
  | { kind: "error"; label: string; message: string };

export type RunAction = (label: string, action: () => Promise<string>) => Promise<boolean>;

function messageOf(error: unknown): string {
  if (error instanceof Error) {
    return error.message;
  }
  if (typeof error === "object" && error !== null && "message" in error) {
    return String(error.message);
  }
  return String(error);
}

export function useWrit() {
  const [market, setMarket] = useState<MarketData | null>(null);
  const [account, setAccount] = useState<AccountData | null>(null);
  const [address, setAddress] = useState<string | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [notice, setNotice] = useState<Notice | null>(null);

  const refresh = useCallback(async () => {
    try {
      const nextMarket = await fetchMarket();
      setMarket(nextMarket);
      setAccount(address ? await fetchAccount(address, nextMarket.series) : null);
      setLoadError(null);
    } catch (error) {
      setLoadError(messageOf(error));
    }
  }, [address]);

  useEffect(() => {
    const first = setTimeout(() => void refresh(), 0);
    const timer = setInterval(() => void refresh(), REFRESH_MILLISECONDS);
    return () => {
      clearTimeout(first);
      clearInterval(timer);
    };
  }, [refresh]);

  const connect = async () => {
    try {
      setAddress(await connectWallet());
    } catch (error) {
      setNotice({ kind: "error", label: "Connect wallet", message: messageOf(error) });
    }
  };

  const disconnect = async () => {
    await disconnectWallet();
    setAddress(null);
    setAccount(null);
  };

  const run: RunAction = async (label, action) => {
    setNotice({ kind: "pending", label });
    try {
      setNotice({ kind: "success", label, hash: await action() });
      await refresh();
      return true;
    } catch (error) {
      setNotice({ kind: "error", label, message: messageOf(error) });
      return false;
    }
  };

  return {
    market,
    account,
    address,
    loadError,
    notice,
    busy: notice?.kind === "pending",
    dismissNotice: () => setNotice(null),
    connect,
    disconnect,
    run,
  };
}
