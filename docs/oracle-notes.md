# Oracle notes

Observed on Stellar testnet (Protocol 30) on 2026-12-20 by simulating calls against the deployed contracts.

## Reflector (primary)

Contract `CCYOZJCOPG34LLQQ7N24YXBM7LL62R7ONMZ3G6WZAAYPB5OYKOMJRN63`, version 7.

| Property | Observed value |
|---|---|
| Asset key for XLM | `{"Other":"XLM"}` |
| Base asset | `{"Other":"USD"}` |
| `decimals()` | 14 |
| `resolution()` | 300 seconds |
| Timestamps | Unix seconds, aligned to the 300-second resolution |
| `price(asset, timestamp)` | Historical lookup; `timestamp` rounds down to its tick |
| Future timestamps | `null` |
| Usable history | 20 hours returned a price, 22 hours returned `null` |

`price` makes settlement deterministic. Writ reads the first tick at or after expiry, so the outcome does not depend on who calls `settle` or when. If that tick is no longer in the history, Writ uses `lastprice`, which must be dated at or after expiry and be no older than `max_primary_age`.

## RedStone (secondary)

Multi-feed adapter `CBIHT4HVRIT5OMVLSXZ44J2ZAXYBDDGOSCN3LTN2DOC6SWHDS5IP6BK3`. It is not SEP-40 compatible: there is no `lastprice` or `decimals`.

| Property | Observed value |
|---|---|
| Feed identifier | String `XLM` |
| Price type | `U256` with 8 decimals |
| Timestamps | Unix milliseconds (`package_timestamp`, `write_timestamp`) |
| `read_price_history(feed_id, limit)` | Up to 10 entries, oldest first |
| Update interval | Irregular; roughly 30 minutes to 4 hours between entries |

Writ compares the settlement price with the newest RedStone entry published at or before the Reflector tick. If every entry is later, it uses the oldest one. An entry further than `max_secondary_age` from the tick is ignored and the settlement event records `secondary_checked = false`.
