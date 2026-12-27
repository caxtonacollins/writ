import { useState } from "react";
import type { RunAction } from "../hooks/useWrit";
import { collateralFor, formatExpiry, formatUnits, parseUnits } from "../lib/format";
import { actions, type MarketData } from "../lib/market";

interface WriteProps {
  market: MarketData;
  now: number;
  address: string | null;
  busy: boolean;
  run: RunAction;
}

export function Write({ market, now, address, busy, run }: WriteProps) {
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const [amountText, setAmountText] = useState("10");
  const [listForSale, setListForSale] = useState(true);
  const [priceText, setPriceText] = useState("");
  const open = market.series.filter((series) => Number(series.expiry) > now);
  const series = open.find((item) => item.id === selectedId) ?? open[0];

  if (!series) {
    return <p className="empty">No open series to write right now. Open one below.</p>;
  }

  const amount = parseUnits(amountText);
  const price = parseUnits(priceText);
  const isCall = series.kind.tag === "Call";
  const ready = amount !== null && (!listForSale || price !== null);

  const submit = async () => {
    if (!address || !amount) {
      return;
    }
    const written = await run(`Write ${formatUnits(amount)} options`, () =>
      actions.write(address, series.id, amount),
    );
    if (written && listForSale && price) {
      await run(`Post ask for ${formatUnits(amount)} options`, () =>
        actions.postAsk(address, series.id, amount, price),
      );
    }
  };

  return (
    <form
      className="panel"
      onSubmit={(event) => {
        event.preventDefault();
        void submit();
      }}
    >
      <h2>Write options</h2>
      <p>
        Lock collateral in the contract and receive option tokens. A call locks 1 XLM per option; a
        put locks its strike in mUSDC.
      </p>
      <label>
        Series
        <select value={series.id} onChange={(event) => setSelectedId(Number(event.target.value))}>
          {open.map((item) => (
            <option key={item.id} value={item.id}>
              {item.kind.tag} {formatUnits(item.strike)}, expires {formatExpiry(item.expiry)}
            </option>
          ))}
        </select>
      </label>
      <label>
        Options to write
        <input
          inputMode="decimal"
          value={amountText}
          onChange={(event) => setAmountText(event.target.value)}
        />
      </label>
      <label className="checkbox">
        <input
          type="checkbox"
          checked={listForSale}
          onChange={(event) => setListForSale(event.target.checked)}
        />
        Post them for sale right away (a second signature)
      </label>
      {listForSale && (
        <label>
          Price per option (mUSDC)
          <input
            inputMode="decimal"
            placeholder="0.005"
            value={priceText}
            onChange={(event) => setPriceText(event.target.value)}
          />
        </label>
      )}
      <p aria-live="polite">
        {amount
          ? `You lock ${formatUnits(collateralFor(series.kind.tag, series.strike, amount))} ${
              isCall ? "XLM" : "mUSDC"
            } until the series settles or you close the position.`
          : "Enter a positive amount with up to 7 decimals."}
      </p>
      <button className="primary" disabled={!address || !ready || busy}>
        {!address ? "Connect a wallet to write" : listForSale ? "Write and post ask" : "Write"}
      </button>
    </form>
  );
}
