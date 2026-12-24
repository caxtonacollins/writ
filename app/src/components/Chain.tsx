import { useState } from "react";
import type { RunAction } from "../hooks/useWrit";
import {
  formatExpiry,
  formatTimeLeft,
  formatUnits,
  formatUsd,
  parseUnits,
  premium,
  toNumber,
} from "../lib/format";
import { actions, type Kind, type MarketData, type SeriesView } from "../lib/market";
import { blackScholes } from "../lib/pricing";

const DEFAULT_VOLATILITY_PERCENT = "60";
const DEFAULT_AMOUNT = 100_000_000n;

interface ChainProps {
  market: MarketData;
  now: number;
  address: string | null;
  busy: boolean;
  run: RunAction;
}

interface Row {
  strike: bigint;
  Call?: SeriesView;
  Put?: SeriesView;
}

function groupByExpiry(series: SeriesView[]): [bigint, Row[]][] {
  const expiries = new Map<bigint, Map<bigint, Row>>();
  for (const item of series) {
    const rows = expiries.get(item.expiry) ?? new Map<bigint, Row>();
    const row = rows.get(item.strike) ?? { strike: item.strike };
    row[item.kind.tag] = item;
    rows.set(item.strike, row);
    expiries.set(item.expiry, rows);
  }
  const ascending = (a: bigint, b: bigint) => (a < b ? -1 : 1);
  return [...expiries]
    .sort(([a], [b]) => ascending(a, b))
    .map(([expiry, rows]) => [
      expiry,
      [...rows.values()].sort((a, b) => ascending(a.strike, b.strike)),
    ]);
}

export function Chain({ market, now, address, busy, run }: ChainProps) {
  const [volatilityText, setVolatilityText] = useState(DEFAULT_VOLATILITY_PERCENT);
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const volatility = Math.max(Number(volatilityText) || 0, 0) / 100;
  const open = market.series.filter((series) => Number(series.expiry) > now);
  const selected = open.find((series) => series.id === selectedId);

  const reference = (kind: Kind, strike: bigint, expiry: bigint) =>
    formatUsd(
      blackScholes({
        kind,
        spot: market.spot,
        strike: toNumber(strike),
        secondsToExpiry: Number(expiry) - now,
        volatility,
      }),
    );

  const quote = (series: SeriesView | undefined) => {
    const best = series?.asks[0];
    if (!series) {
      return <span className="muted">Not listed</span>;
    }
    if (!best) {
      return <span className="muted">No asks</span>;
    }
    return (
      <button className="quote" onClick={() => setSelectedId(series.id)}>
        Buy at {formatUnits(best.price)}
      </button>
    );
  };

  return (
    <section>
      <div className="toolbar card">
        <label>
          Volatility for reference prices (%)
          <input
            inputMode="decimal"
            value={volatilityText}
            onChange={(event) => setVolatilityText(event.target.value)}
          />
        </label>
        <p className="muted">
          Reference prices are Black-Scholes estimates computed in your browser, not on-chain
          prices. All prices are in USD per option on 1 XLM.
        </p>
      </div>

      {selected && (
        <BuyForm
          key={selected.id}
          series={selected}
          address={address}
          busy={busy}
          run={run}
          onClose={() => setSelectedId(null)}
        />
      )}

      {open.length === 0 && <p className="empty">No open series right now.</p>}
      {groupByExpiry(open).map(([expiry, rows]) => (
        <div className="table-scroll" key={String(expiry)}>
          <table className="chain">
            <caption>
              Expires {formatExpiry(expiry)}
              <span className="countdown">{formatTimeLeft(Number(expiry) - now)}</span>
            </caption>
            <thead>
              <tr>
                <th>Call reference</th>
                <th>Call ask</th>
                <th className="strike">Strike</th>
                <th>Put ask</th>
                <th>Put reference</th>
              </tr>
            </thead>
            <tbody>
              {rows.map((row) => {
                const callInMoney = toNumber(row.strike) < market.spot;
                return (
                  <tr key={String(row.strike)}>
                    <td className={callInMoney ? "in-money" : ""}>
                      {reference("Call", row.strike, expiry)}
                    </td>
                    <td className={callInMoney ? "in-money" : ""}>{quote(row.Call)}</td>
                    <th scope="row" className="strike">
                      {formatUnits(row.strike)}
                    </th>
                    <td className={callInMoney ? "" : "in-money"}>{quote(row.Put)}</td>
                    <td className={callInMoney ? "" : "in-money"}>
                      {reference("Put", row.strike, expiry)}
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      ))}
      {open.length > 0 && <p className="muted">Shaded cells are in the money at the spot price.</p>}
    </section>
  );
}

interface BuyFormProps {
  series: SeriesView;
  address: string | null;
  busy: boolean;
  run: RunAction;
  onClose: () => void;
}

function BuyForm({ series, address, busy, run, onClose }: BuyFormProps) {
  const ask = series.asks[0];
  const [amountText, setAmountText] = useState(() =>
    formatUnits(ask && ask.amount < DEFAULT_AMOUNT ? ask.amount : DEFAULT_AMOUNT),
  );
  if (!ask) {
    return null;
  }
  const amount = parseUnits(amountText);
  const available = amount !== null && amount <= ask.amount;

  const buy = async () => {
    if (address && amount) {
      const label = `Buy ${formatUnits(amount)} ${series.kind.tag.toLowerCase()}s`;
      if (await run(label, () => actions.fill(address, ask.id, amount))) {
        onClose();
      }
    }
  };

  return (
    <form
      className="panel"
      onSubmit={(event) => {
        event.preventDefault();
        void buy();
      }}
    >
      <h2>
        Buy {series.kind.tag.toLowerCase()} at strike {formatUnits(series.strike)}
      </h2>
      <p>
        {formatUnits(ask.amount)} available at {formatUnits(ask.price)} mUSDC each. Expires{" "}
        {formatExpiry(series.expiry)}.
      </p>
      <label>
        Options to buy
        <input
          inputMode="decimal"
          value={amountText}
          onChange={(event) => setAmountText(event.target.value)}
        />
      </label>
      <p aria-live="polite">
        {available && amount
          ? `You pay ${formatUnits(premium(amount, ask.price))} mUSDC. That is the most you can lose.`
          : `Enter an amount up to ${formatUnits(ask.amount)}.`}
      </p>
      <div className="buttons">
        <button className="primary" disabled={!address || !available || busy}>
          {address ? "Buy" : "Connect a wallet to buy"}
        </button>
        <button type="button" onClick={onClose}>
          Cancel
        </button>
      </div>
    </form>
  );
}
