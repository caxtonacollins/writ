import { useState } from "react";
import type { RunAction } from "../hooks/useWrit";
import { formatUnits, parseUnits, parseUtcDateTime, toUtcDateTime } from "../lib/format";
import { actions, type Kind } from "../lib/market";

const MIN_EXPIRY_DELAY = 300;
const DAY = 86_400;
const DEFAULT_EXPIRY_HOUR = 8 * 3_600;

interface CreateSeriesProps {
  spot: number;
  now: number;
  address: string | null;
  busy: boolean;
  run: RunAction;
}

function defaultExpiry(now: number): string {
  return toUtcDateTime(Math.floor(now / DAY) * DAY + DAY + DEFAULT_EXPIRY_HOUR);
}

export function CreateSeries({ spot, now, address, busy, run }: CreateSeriesProps) {
  const [kind, setKind] = useState<Kind>("Call");
  const [strikeText, setStrikeText] = useState(spot.toFixed(4));
  const [expiryText, setExpiryText] = useState(() => defaultExpiry(now));
  const strike = parseUnits(strikeText);
  const expiry = parseUtcDateTime(expiryText);
  const expiryValid = expiry !== null && expiry >= now + MIN_EXPIRY_DELAY;

  const submit = () => {
    if (!address || !strike || !expiryValid) {
      return;
    }
    void run(`Create ${kind} ${formatUnits(strike)} series`, () =>
      actions.createSeries(address, kind, strike, BigInt(expiry)),
    );
  };

  return (
    <form
      className="panel"
      onSubmit={(event) => {
        event.preventDefault();
        submit();
      }}
    >
      <h2>Open a new series</h2>
      <p>
        Pick any strike and expiry. Anyone can open a series; it then appears in the chain and in
        the series list above.
      </p>
      <label>
        Type
        <select value={kind} onChange={(event) => setKind(event.target.value as Kind)}>
          <option value="Call">Call</option>
          <option value="Put">Put</option>
        </select>
      </label>
      <label>
        Strike (USD per XLM)
        <input
          inputMode="decimal"
          value={strikeText}
          onChange={(event) => setStrikeText(event.target.value)}
        />
      </label>
      <label>
        Expiry (UTC)
        <input
          type="datetime-local"
          value={expiryText}
          onChange={(event) => setExpiryText(event.target.value)}
        />
      </label>
      <p aria-live="polite">
        {!strike
          ? "Enter a strike above zero with up to 7 decimals."
          : !expiryValid
            ? "The expiry must be at least five minutes from now."
            : "Settles against the first Reflector price at or after the expiry."}
      </p>
      <button className="primary" disabled={!address || !strike || !expiryValid || busy}>
        {address ? "Create series" : "Connect a wallet to create a series"}
      </button>
    </form>
  );
}
