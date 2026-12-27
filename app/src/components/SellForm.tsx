import { useState } from "react";
import type { RunAction } from "../hooks/useWrit";
import { formatUnits, parseUnits } from "../lib/format";
import { actions, type SeriesView } from "../lib/market";

interface SellFormProps {
  series: SeriesView;
  held: bigint;
  address: string;
  busy: boolean;
  run: RunAction;
}

export function SellForm({ series, held, address, busy, run }: SellFormProps) {
  const [amountText, setAmountText] = useState(formatUnits(held).replace(/,/g, ""));
  const [priceText, setPriceText] = useState("");
  const amount = parseUnits(amountText);
  const price = parseUnits(priceText);
  const ready = amount !== null && amount <= held && price !== null;

  return (
    <form
      className="sell"
      onSubmit={(event) => {
        event.preventDefault();
        if (ready) {
          void run(`Post ask for ${formatUnits(amount)} options`, () =>
            actions.postAsk(address, series.id, amount, price),
          );
        }
      }}
    >
      <input
        aria-label="Options to sell"
        inputMode="decimal"
        size={7}
        value={amountText}
        onChange={(event) => setAmountText(event.target.value)}
      />
      <input
        aria-label="Price per option in mUSDC"
        inputMode="decimal"
        placeholder="mUSDC each"
        size={9}
        value={priceText}
        onChange={(event) => setPriceText(event.target.value)}
      />
      <button disabled={!ready || busy}>Sell</button>
    </form>
  );
}
