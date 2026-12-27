const CHAIN_ROWS = 3;
const CHAIN_GROUPS = 2;
const POSITION_TABLES = ["Options you hold", "Options you wrote", "Your open asks"];
const POSITION_ROWS = 2;
const STAT_LABELS = ["XLM spot (Reflector)", "Open series", "Open asks"];

function Bar({ width, tall = false }: { width: string; tall?: boolean }) {
  return <span className={tall ? "skeleton tall" : "skeleton"} style={{ width }} />;
}

export function BalanceSkeleton() {
  return (
    <span className="balances" aria-hidden="true">
      <Bar width="9rem" />
    </span>
  );
}

export function MarketSkeleton() {
  return (
    <div role="status" aria-busy="true">
      <span className="visually-hidden">Loading the market from testnet…</span>
      <dl className="stats" aria-hidden="true">
        {STAT_LABELS.map((label) => (
          <div key={label}>
            <dt>{label}</dt>
            <dd>
              <Bar width="5.5rem" tall />
            </dd>
          </div>
        ))}
      </dl>
      {Array.from({ length: CHAIN_GROUPS }, (_, group) => (
        <div className="table-scroll" key={group} aria-hidden="true">
          <table className="chain">
            <caption>
              <Bar width="14rem" />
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
              {Array.from({ length: CHAIN_ROWS }, (_, row) => (
                <tr key={row}>
                  <td>
                    <Bar width="4rem" />
                  </td>
                  <td>
                    <Bar width="7rem" tall />
                  </td>
                  <th scope="row" className="strike">
                    <Bar width="3rem" />
                  </th>
                  <td>
                    <Bar width="7rem" tall />
                  </td>
                  <td>
                    <Bar width="4rem" />
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      ))}
    </div>
  );
}

export function PortfolioSkeleton() {
  return (
    <section className="portfolio" role="status" aria-busy="true">
      <span className="visually-hidden">Loading your positions…</span>
      {POSITION_TABLES.map((title) => (
        <div key={title} aria-hidden="true">
          <h2>{title}</h2>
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
                {Array.from({ length: POSITION_ROWS }, (_, row) => (
                  <tr key={row}>
                    <td>
                      <Bar width="14rem" />
                    </td>
                    <td>
                      <Bar width="4rem" />
                    </td>
                    <td>
                      <Bar width="8rem" />
                    </td>
                    <td>
                      <Bar width="6rem" tall />
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      ))}
    </section>
  );
}
