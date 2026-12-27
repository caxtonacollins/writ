import type { RunAction } from "../hooks/useWrit";
import { SellForm } from "./SellForm";
import { PortfolioSkeleton } from "./Skeleton";
import { formatExpiry, formatUnits } from "../lib/format";
import {
  actions,
  type AccountData,
  type Holding,
  type MarketData,
  type SeriesView,
} from "../lib/market";

interface PortfolioProps {
  market: MarketData;
  account: AccountData | null;
  now: number;
  address: string | null;
  busy: boolean;
  run: RunAction;
}

const describe = (series: SeriesView) =>
  `${series.kind.tag} ${formatUnits(series.strike)}, ${formatExpiry(series.expiry)}`;

const smaller = (a: bigint, b: bigint) => (a < b ? a : b);

export function Portfolio({ market, account, now, address, busy, run }: PortfolioProps) {
  if (!address) {
    return <p className="empty">Connect a wallet to see your positions.</p>;
  }
  if (!account) {
    return <PortfolioSkeleton />;
  }

  const held = account.holdings.filter((holding) => holding.held > 0n);
  const written = account.holdings.filter((holding) => holding.written > 0n);
  const asks = market.series.flatMap((series) =>
    series.asks.filter((ask) => ask.seller === address).map((ask) => ({ ask, series })),
  );

  const settleButton = (series: SeriesView) => (
    <button
      disabled={busy}
      onClick={() =>
        void run(`Settle ${describe(series)}`, () => actions.settle(address, series.id))
      }
    >
      Settle
    </button>
  );

  const heldAction = ({ series, held: amount }: Holding) => {
    if (series.settled) {
      return (
        <button
          className="primary"
          disabled={busy}
          onClick={() =>
            void run(`Exercise ${describe(series)}`, () =>
              actions.exercise(address, series.id, amount),
            )
          }
        >
          Exercise
        </button>
      );
    }
    if (Number(series.expiry) <= now) {
      return settleButton(series);
    }
    return (
      <SellForm
        key={`${series.id}-${amount}`}
        series={series}
        held={amount}
        address={address}
        busy={busy}
        run={run}
      />
    );
  };

  const writtenAction = ({ series, written: amount, held: tokens }: Holding) => {
    if (series.settled) {
      return (
        <button
          className="primary"
          disabled={busy}
          onClick={() =>
            void run(`Reclaim ${describe(series)}`, () => actions.reclaim(address, series.id))
          }
        >
          Reclaim
        </button>
      );
    }
    if (Number(series.expiry) <= now) {
      return settleButton(series);
    }
    const closable = smaller(amount, tokens);
    return closable > 0n ? (
      <button
        disabled={busy}
        onClick={() =>
          void run(`Close ${describe(series)}`, () => actions.close(address, series.id, closable))
        }
      >
        Close {formatUnits(closable)}
      </button>
    ) : null;
  };

  return (
    <section className="portfolio">
      <PositionTable
        title="Options you hold"
        empty="You hold no option tokens. Buy some from the chain or write them."
        rows={held.map((holding) => ({
          key: String(holding.series.id),
          series: holding.series,
          amount: holding.held,
          action: heldAction(holding),
        }))}
      />
      <PositionTable
        title="Options you wrote"
        empty="You have no written positions."
        rows={written.map((holding) => ({
          key: String(holding.series.id),
          series: holding.series,
          amount: holding.written,
          action: writtenAction(holding),
        }))}
      />
      <PositionTable
        title="Your open asks"
        empty="You have no open asks."
        rows={asks.map(({ ask, series }) => ({
          key: String(ask.id),
          series,
          amount: ask.amount,
          price: ask.price,
          action: (
            <button
              disabled={busy}
              onClick={() =>
                void run(`Cancel ask ${ask.id}`, () => actions.cancelAsk(address, ask.id))
              }
            >
              Cancel ask
            </button>
          ),
        }))}
      />
    </section>
  );
}

interface PositionRow {
  key: string;
  series: SeriesView;
  amount: bigint;
  price?: bigint;
  action: React.ReactNode;
}

function seriesStatus(series: SeriesView): string {
  if (!series.settled) {
    return "Not settled";
  }
  const asset = series.kind.tag === "Call" ? "XLM" : "mUSDC";
  return `Settled at ${formatUnits(series.settlement_price)}, pays ${formatUnits(series.payoff_per_unit)} ${asset} each`;
}

function PositionTable({
  title,
  empty,
  rows,
}: {
  title: string;
  empty: string;
  rows: PositionRow[];
}) {
  return (
    <div>
      <h2>{title}</h2>
      {rows.length === 0 ? (
        <p className="muted">{empty}</p>
      ) : (
        <div className="table-scroll">
          <table>
            <thead>
              <tr>
                <th>Series</th>
                <th>Amount</th>
                <th>Status</th>
                <th>Action</th>
              </tr>
            </thead>
            <tbody>
              {rows.map((row) => (
                <tr key={row.key}>
                  <td>{describe(row.series)}</td>
                  <td>
                    {formatUnits(row.amount)}
                    {row.price !== undefined && ` at ${formatUnits(row.price)} mUSDC`}
                  </td>
                  <td>{seriesStatus(row.series)}</td>
                  <td>{row.action}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
