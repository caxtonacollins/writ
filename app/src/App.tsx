import { useState } from "react";
import { Chain } from "./components/Chain";
import { Faucet } from "./components/Faucet";
import { LiveBackground } from "./components/LiveBackground";
import { NoticeBar } from "./components/NoticeBar";
import { Portfolio } from "./components/Portfolio";
import { Write } from "./components/Write";
import { useNow } from "./hooks/useNow";
import { useWrit } from "./hooks/useWrit";
import { contractUrl, MARKET_ID, SOURCE_URL } from "./lib/config";
import { formatUnits, formatUsd, shortAddress } from "./lib/format";

const TABS = ["Chain", "Write", "Portfolio", "Faucet"] as const;
type Tab = (typeof TABS)[number];

export function App() {
  const writ = useWrit();
  const now = useNow();
  const [tab, setTab] = useState<Tab>("Chain");
  const { market, account, address, busy, run } = writ;
  const openSeries = market?.series.filter((series) => Number(series.expiry) > now) ?? [];
  const openAsks = openSeries.reduce((count, series) => count + series.asks.length, 0);

  return (
    <div className="page">
      <LiveBackground />
      <header className="masthead">
        <h1 className="brand">
          <img src="/logo.svg" alt="" width="36" height="36" />
          Writ
        </h1>
        <nav aria-label="Screens">
          {TABS.map((name) => (
            <button
              key={name}
              className="tab"
              aria-current={tab === name ? "page" : undefined}
              onClick={() => setTab(name)}
            >
              {name}
            </button>
          ))}
        </nav>
        <div className="account">
          {account && (
            <span className="balances">
              {formatUnits(account.xlm)} XLM, {formatUnits(account.usdc)} mUSDC
            </span>
          )}
          {address ? (
            <button onClick={() => void writ.disconnect()}>
              Disconnect {shortAddress(address)}
            </button>
          ) : (
            <button className="primary" onClick={() => void writ.connect()}>
              Connect wallet
            </button>
          )}
        </div>
      </header>

      {writ.notice && <NoticeBar notice={writ.notice} onDismiss={writ.dismissNotice} />}
      {writ.loadError && (
        <p className="notice error" role="alert">
          Could not load the market: {writ.loadError}. Retrying every 30 seconds.
        </p>
      )}

      <main>
        {!market && !writ.loadError && <p className="empty">Loading the market from testnet…</p>}
        {market && (
          <>
            <section className="hero" aria-label="Market overview">
              {tab === "Chain" && (
                <div className="hero-copy">
                  <p className="eyebrow">
                    <span className="live-dot" aria-hidden="true" />
                    Live on Stellar testnet
                  </p>
                  <h2>Options with nobody in the middle.</h2>
                  <p className="muted">
                    Collateral stays in the contract. After expiry anyone can settle a series
                    against the Reflector oracle, and holders and writers redeem without asking
                    anyone.
                  </p>
                </div>
              )}
              <dl className="stats">
                <div>
                  <dt>XLM spot, Reflector</dt>
                  <dd>
                    {formatUsd(market.spot)} <small>USD</small>
                  </dd>
                </div>
                <div>
                  <dt>Open series</dt>
                  <dd>{openSeries.length}</dd>
                </div>
                <div>
                  <dt>Open asks</dt>
                  <dd>{openAsks}</dd>
                </div>
              </dl>
            </section>
            {tab === "Chain" && (
              <Chain market={market} now={now} address={address} busy={busy} run={run} />
            )}
            {tab === "Write" && (
              <Write market={market} now={now} address={address} busy={busy} run={run} />
            )}
            {tab === "Portfolio" && (
              <Portfolio
                market={market}
                account={account}
                now={now}
                address={address}
                busy={busy}
                run={run}
              />
            )}
            {tab === "Faucet" && <Faucet address={address} busy={busy} run={run} />}
          </>
        )}
      </main>

      <footer>
        Stellar testnet only. Unaudited.{" "}
        <a href={contractUrl(MARKET_ID)} target="_blank" rel="noreferrer">
          Market contract
        </a>{" "}
        ·{" "}
        <a href={SOURCE_URL} target="_blank" rel="noreferrer">
          Source code
        </a>
      </footer>
    </div>
  );
}
