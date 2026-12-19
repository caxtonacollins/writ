# CLAUDE.md — Writ: Fully On-Chain Options on Stellar

Project name: **Writ**. Rename freely; update this file, the README and package names together.

This file is the single source of truth for building this project with Claude Code. Read it fully before writing code. When anything here conflicts with a direct instruction from Caxton in chat, the chat instruction wins.

---

## 1. Mission

Build a fully on-chain, fully collateralized, cash-settled European options venue on Stellar (Soroban) for the **Stellar Hacks: Full Orbit** hackathon on DoraHacks.

- Writers lock collateral and mint option tokens.
- Buyers purchase option tokens for a USDC premium through an on-chain order book.
- After expiry, anyone can settle a series against oracle prices; holders exercise for payoff, writers reclaim the remainder.
- No server custody, no admin settlement, no liquidations.

**Positioning (market fit):** The closest existing project, Lusty, offers covered calls and cash-secured puts on XLM but still settles server-side and holds collateral in a server distributor account. Writ's differentiators:

1. Collateral is held only by the contract.
2. `settle()` is permissionless and oracle-driven.
3. Options are transferable SEP-41 tokens, tradable on a secondary order book.
4. Dual-oracle settlement (Reflector primary, RedStone cross-check).

---

## 2. Hackathon rules that constrain the build

Source: Official Rules, last updated December 9, 2026.

### Deadline
- Submission period: **Dec 14 – Dec 29, 2026**. Deadline shown on DoraHacks (Dec 29, 21:00 UTC+1). The DoraHacks countdown is the official clock. Late submissions are not accepted.
- **Internal target: submit Dec 29 by 12:00 UTC+1.**

### Submission requirements (all mandatory)
1. Public source code repository.
2. Runs on Stellar **testnet** (mainnet not required; do not deploy to mainnet).
3. Contract IDs and/or transaction hashes in the README.
4. Clear run instructions or a live link.
5. Demo video is optional (planned anyway, ≤ 3 minutes).

### Scoring (out of 100)
| Criterion | Points | What it means for us |
|---|---|---|
| Working product | 30 | Judges clone, build and run it. A fresh clone must work with documented commands. |
| Innovation | 25 | On-chain settlement, tokenized options, dual oracle, keeper/agent. |
| Market fit | 25 | README section explaining users, problem, and why on-chain settlement matters. |
| Code quality | 20 | Tests, CI, clean structure, no dead code, no secrets. |

- **Claims the judges can't confirm count as not done.** Every feature claimed in the README must be backed by a contract ID or transaction hash on testnet.
- Ties go to the higher Working product score.

### Hard prohibitions
- **Only work done during the submission period is scored.** Write everything fresh in this repo. Do not copy code from Caxton's earlier projects (Arbitra, ChipsBetIt, Mezzo, etc.). Commit frequently so history shows the timeline.
- **No secrets or private keys in the repo.** Keys live in `.env` (gitignored). Commit `.env.example` only.
- **No hidden or misleading content** aimed at influencing evaluation (including text targeting AI reviewers). Disqualification.
- **No fake or borrowed on-chain evidence.** Every hash in the README must come from our own deployment.
- Original work or properly licensed third-party code only. Keep licenses of dependencies intact.
- No malware, nothing built to harm users.

### Eligibility and payout (Caxton's responsibility, not code)
- 18+, not in a sanctioned region, not on sanctions lists, not SDF/organizer staff.
- Winner payee must pass Didit identity verification (government photo ID, live selfie, screening), provide a Stellar address they control and tax forms (W-8BEN for non-US) within 14 days of notice.

---

## 3. Target versions

Mainnet and testnet both run **Protocol 30 "Bell"**.

| Tool | Version |
|---|---|
| Stellar CLI | 30.0.1 |
| soroban-sdk (options-market) | 30.0.0 |
| soroban-sdk (OpenZeppelin-based crates) | ^28 (required by stellar-tokens 0.8.0) |
| OpenZeppelin `stellar-tokens` | 0.8.0 |
| `@stellar/stellar-sdk` (JS) | 17.4.0 |
| Node.js | ≥ 22.12 |
| Rust target | `wasm32v1-none` |

Always build contracts with `stellar contract build`, never plain `cargo build`. Check current versions at https://developers.stellar.org/docs/networks/software-versions before pinning.

---

## 4. Known blockers and mitigations

Research done Dec 19, 2026. Treat every item marked **VERIFY** as unconfirmed until checked on testnet.

### B1. OpenZeppelin requires soroban-sdk 28, we want 30 — BLOCKER
`stellar-tokens` 0.8.0 depends on `soroban-sdk ^28.0.0`. Mixing it with SDK 30 in one crate fails to compile.

**Mitigation (chosen):** separate crates in one Cargo workspace.
- `contracts/option-token` and `contracts/mock-usdc`: soroban-sdk 28 + OpenZeppelin.
- `contracts/options-market`: soroban-sdk 30, no OpenZeppelin dependency. Talks to tokens through the SEP-41 `token::TokenClient` and a small `#[contractclient]` trait for `mint`/`burn`.
- Declare `soroban-sdk` per crate, not in `[workspace.dependencies]`.
- Market tests import the built token Wasm (`contractimport!`), so the Makefile builds tokens before running market tests.

**Fallback:** if cross-crate builds or tests misbehave, pin the whole workspace to soroban-sdk 28. Nothing in the design depends on Protocol 30-only features.

### B2. Oracles expose only the latest price — DESIGN CONSTRAINT
Neither Reflector nor RedStone documents a historical price-at-timestamp lookup. RedStone per-asset feeds expose only the latest value and timestamp.

**Mitigation:** settlement accepts the oracle's latest price only if its timestamp is `>= expiry`. A keeper calls `settle()` promptly after expiry. Settlement price and its timestamp are recorded on-chain and emitted in an event.

### B3. RedStone testnet updates are slow — DESIGN CONSTRAINT
RedStone pushes on deviation (0.01%–0.5%) or at least once per heartbeat (typically 12 or 24 hours). A strict freshness check will revert.

**Mitigation:** Reflector is primary and must be fresh (`max_primary_age`, default 900 s). RedStone is a cross-check: if its price is younger than `max_secondary_age` (default 86 400 s), the primary must be within `max_deviation_bps` (default 300) of it, or settlement reverts. If RedStone is staler than that, settlement proceeds on Reflector alone and the event records `secondary_checked = false`.

### B4. Reflector interface not fully confirmed — VERIFY DAY 1
Reflector docs require JavaScript and could not be read. Reflector is SEP-40 compatible. Expected interface:

```
lastprice(asset: Asset) -> Option<PriceData>
decimals() -> u32
resolution() -> u32
Asset = Stellar(Address) | Other(Symbol)
PriceData { price: i128, timestamp: u64 }
```

Confirm decimals, timestamp units (seconds expected), XLM asset key and update interval by invoking the testnet contract (see §11). Adjust the oracle client in `options-market/src/oracle.rs` to match reality.

### B5. Testnet addresses may be stale — VERIFY DAY 1
Addresses listed in docs (§9) were current at research time. Confirm each with an invoke before hardcoding. Never invent an address. Contract IDs go in `.env` / `deployments/testnet.json`, not in source.

### B6. Smart Account Kit / passkeys — DROPPED
Unaudited, depends on external verifier deployments, scores nothing directly. Out of scope unless everything else is done by Dec 27.

### B7. Testnet reset — CLEARED
Stellar docs state no more testnet resets are scheduled for 2026. Still keep `scripts/deploy.sh` fully idempotent so redeploying takes one command.

### B8. Competitor overlap — POSITIONING
Lusty (SCF #44 applicant, live on testnet) covers covered calls and cash-secured puts on XLM with Reflector. Never claim "first options protocol on Stellar." Claim "fully on-chain custody and permissionless settlement with tradable option tokens."

---

## 5. Scope

### In scope (MVP — must ship)
- European, cash-settled, fully collateralized **calls and puts** on **XLM/USD**.
- Calls collateralized in XLM (native SAC). Puts collateralized in mock USDC.
- One option token contract per series, deployed by the market.
- Write, close (pre-expiry unwind), post ask, fill, cancel ask, settle, exercise, reclaim.
- Mock USDC with a capped public faucet.
- Frontend: options chain, write, buy, portfolio (exercise / reclaim), Black-Scholes reference price.
- Keeper that settles expired series.
- Deploy + seed scripts, CI, README with lifecycle transaction table.

### Stretch (only after MVP is complete and verified on testnet)
1. Covered-call agent: each cycle creates a short-dated call series, writes from its XLM, posts asks at Black-Scholes price.
2. Stellar Registry publish under `unverified/writ-*`.
3. Demo video.

### Out of scope
American options, margin/undercollateralized writing, AMM pricing, mainnet, passkeys, multiple underlyings, governance, upgrades.

---

## 6. Repository layout

```
writ/
├── CLAUDE.md
├── README.md
├── LICENSE                      (MIT or Apache-2.0)
├── Makefile
├── .env.example
├── .gitignore
├── Cargo.toml                   (workspace, members = contracts/*)
├── contracts/
│   ├── options-market/          (soroban-sdk 30)
│   │   └── src/{lib.rs, types.rs, errors.rs, events.rs, storage.rs, oracle.rs, math.rs, test/}
│   ├── option-token/            (soroban-sdk 28 + stellar-tokens 0.8.0)
│   └── mock-usdc/               (soroban-sdk 28 + stellar-tokens 0.8.0)
├── app/                         (Vite + React + TypeScript, Scaffold Stellar typed clients)
├── keeper/                      (TypeScript, Node 22, @stellar/stellar-sdk 17.4.0)
├── scripts/
│   ├── deploy.sh
│   ├── seed.sh
│   └── lifecycle.sh             (runs write→buy→settle→exercise→reclaim, prints tx hashes)
├── deployments/
│   └── testnet.json             (generated contract IDs, committed)
└── .github/workflows/ci.yml
```

---

## 7. Contract specification

### 7.1 Fixed-point conventions
- All token amounts use the token's own decimals (7 for XLM SAC and mock USDC).
- Prices are normalized to `PRICE_SCALE = 10^7` regardless of oracle decimals.
- Option size: 1 option token unit (10^7 base units) = 1 XLM notional.
- All arithmetic uses `i128` with checked operations. Payoffs to holders round **down**; dust stays with writers.

### 7.2 Types

```rust
enum OptionKind { Call, Put }

struct Series {
    id: u32,
    kind: OptionKind,
    strike: i128,            // USD per XLM, PRICE_SCALE
    expiry: u64,             // unix seconds
    token: Address,          // option token contract
    collateral: Address,     // XLM SAC for calls, mock USDC for puts
    total_written: i128,
    settled: bool,
    settlement_price: i128,
    payoff_per_unit: i128,   // in collateral units per 10^7 option units
}

struct Ask { id: u64, seller: Address, series_id: u32, amount: i128, price: i128 }

struct Config {
    admin: Address,
    usdc: Address,
    xlm: Address,
    option_token_wasm: BytesN<32>,
    primary_oracle: Address,
    secondary_oracle: Address,
    oracle_asset: Symbol,           // VERIFY: likely "XLM"
    max_primary_age: u64,
    max_secondary_age: u64,
    max_deviation_bps: u32,
    min_expiry_delay: u64,          // 300 s on testnet so short demo series work
}
```

Code examples in this file may carry explanatory comments; production code must not (see §12).

### 7.3 Collateral and payoff
- **Call**, collateral per option unit = 1 XLM unit. Payoff in XLM per unit = `max(0, S − K) / S`.
- **Put**, collateral per option unit = `K` USDC. Payoff in USDC per unit = `max(0, K − S)`.
- Holder receives `amount × payoff_per_unit / 10^7`.
- Writer reclaims `written × (collateral_per_unit − payoff_per_unit) / 10^7`.
- Invariant: total holder payouts + total writer reclaims ≤ total collateral deposited for the series.

### 7.4 Public functions (options-market)

| Function | Auth | Rules |
|---|---|---|
| `__constructor(config)` | — | Stores config. |
| `create_series(kind, strike, expiry) -> u32` | none | `strike > 0`; `expiry >= now + min_expiry_delay`; rejects duplicates (same kind/strike/expiry). Deploys an option token via the deployer with the series id as salt. |
| `write(writer, series_id, amount)` | writer | Before expiry. Transfers collateral in, mints `amount` option tokens to writer, increments writer's position and `total_written`. |
| `close(writer, series_id, amount)` | writer | Before expiry. Burns `amount` tokens from writer, decrements position, returns full collateral. |
| `post_ask(seller, series_id, amount, price) -> u64` | seller | Before expiry. Escrows option tokens in the market. `price` is USDC per option unit. |
| `cancel_ask(seller, ask_id)` | seller | Returns escrowed tokens. Allowed any time. |
| `fill(buyer, ask_id, amount)` | buyer | Before expiry. Buyer pays `amount × price / 10^7` USDC to seller; receives tokens. Partial fills allowed. |
| `settle(series_id)` | none | `now >= expiry`, not settled. Reads oracles per §4 B2/B3. Stores price and payoff. |
| `exercise(holder, series_id, amount)` | holder | Settled. Burns tokens, pays payoff. Zero-payoff exercise is allowed and simply burns. |
| `reclaim(writer, series_id)` | writer | Settled. Pays remainder for writer's full position once; clears position. |
| `get_series`, `list_series`, `get_ask`, `list_asks(series_id)`, `position(writer, series_id)`, `config` | — | Read-only views. |

### 7.5 Errors (`#[contracterror]`)
`InvalidStrike, InvalidExpiry, SeriesExists, SeriesNotFound, Expired, NotExpired, AlreadySettled, NotSettled, InvalidAmount, InsufficientPosition, AskNotFound, NotAskOwner, OracleUnavailable, OracleStale, OraclePriceBeforeExpiry, OracleDeviation, MathOverflow, NothingToReclaim`.

### 7.6 Events
`series_created, written, closed, ask_posted, ask_cancelled, ask_filled, settled (price, timestamp, secondary_checked), exercised, reclaimed`. Use SDK 30 `#[contractevent]`.

### 7.7 Storage
- Instance: `Config`, counters.
- Persistent: `Series(id)`, `Ask(id)`, `Position(writer, series_id)`, `AsksBySeries(series_id)`.
- Extend TTL on every read/write of persistent entries.

### 7.8 option-token
OpenZeppelin fungible token (SDK 28) with constructor `(admin: Address, name, symbol, decimals = 7)`. Only `admin` (the market) may `mint` and `burn_from`/`burn`. Name format: `WRIT XLM C 0.45 20261227` / symbol `WC045`-style, truncated to OZ limits.

### 7.9 mock-usdc
OpenZeppelin fungible token, 7 decimals, symbol `mUSDC`. Public `faucet(to)` mints 10 000 mUSDC, limited to once per address per 24 h.

### 7.10 Security checklist (enforce in review)
- `require_auth()` on every state-changing actor.
- Checks–effects–interactions ordering; update storage before external token calls.
- No admin path to move user collateral.
- Reject non-positive amounts everywhere.
- Checked math; no `unwrap()` on arithmetic in production code.
- Oracle price must be `> 0`.

---

## 8. Off-chain components

### 8.1 Frontend (`app/`)
- Scaffold Stellar for typed contract clients; Stellar Wallets Kit for wallet connection (Varial/Freighter, xBull, Albedo).
- Screens:
  1. **Chain**: series grouped by expiry, calls left / puts right, best ask, Black-Scholes reference, spot from Reflector.
  2. **Write**: choose series, amount, optional "post ask at price" in one flow.
  3. **Portfolio**: written positions, held tokens, open asks, exercise/reclaim buttons after settlement.
  4. **Faucet**: mint mUSDC, link to Friendbot for XLM.
- Black-Scholes in `app/src/lib/pricing.ts` with a user-adjustable volatility input (default 60%). Label clearly as a reference, not an on-chain price.
- Show the transaction hash with a Stellar Lab / Stellar Expert link after every action.

### 8.2 Keeper (`keeper/`)
- Polls `list_series` every 30 s; calls `settle` for any expired, unsettled series.
- Retries on `OracleStale` / `OraclePriceBeforeExpiry` until success.
- Key from `KEEPER_SECRET` in `.env`. Logs every settlement tx hash.

### 8.3 Agent (stretch)
- Same package as keeper, separate entry point `agent.ts`.
- Each cycle: create a call series ~10% OTM with short expiry, `write` a fixed XLM amount, `post_ask` at Black-Scholes price.
- Key from `AGENT_SECRET`. Hard cap on XLM per cycle from env.

---

## 9. Resources

### Network and addresses (VERIFY before use)
- Reflector testnet (external CEX & DEX feed, expected to carry XLM): `CCYOZJCOPG34LLQQ7N24YXBM7LL62R7ONMZ3G6WZAAYPB5OYKOMJRN63`
- Reflector testnet (Stellar DEX feed): `CAVLP5DH2GJPZMVO7IJY4CVOD5MWEFTJFVPD2YY2FQXOQHRGHK4D6HLP`
- RedStone testnet multi-feed adapter (BTC, ETH, XLM, USDC…): `CBIHT4HVRIT5OMVLSXZ44J2ZAXYBDDGOSCN3LTN2DOC6SWHDS5IP6BK3`
- Native XLM SAC: `stellar contract id asset --asset native --network testnet`
- Oracle providers page: https://developers.stellar.org/docs/data/oracles/oracle-providers
- Live network limits: https://lab.stellar.org/network-limits

### Docs
- Stellar docs: https://developers.stellar.org/
- Software versions: https://developers.stellar.org/docs/networks/software-versions
- Stellar CLI: https://developers.stellar.org/docs/tools/cli
- Scaffold Stellar: https://developers.stellar.org/docs/tools/scaffold-stellar
- OpenZeppelin Contracts for Stellar: https://docs.openzeppelin.com/stellar-contracts
- SDKs: https://developers.stellar.org/docs/tools/sdks
- Fuzzing and property testing: https://developers.stellar.org/docs/build/guides/testing/fuzzing
- RPC providers: https://developers.stellar.org/docs/data/apis/rpc/providers
- Stellar Lab: https://lab.stellar.org
- Stellar Wallets Kit: https://stellarwalletskit.dev
- DeFi security standards: https://stellar.org/blog/ecosystem/stellar-defi-security-standards-and-best-practices
- Stellar Registry (stretch): https://developers.stellar.org/meetings/2026/11/12
- Stellar CLI for Agents (stretch): https://developers.stellar.org/docs/tools/cli/agent-cli
- llms.txt: https://developers.stellar.org/llms.txt

### AI tooling for Claude Code
- Stellar Raven MCP (docs + live ecosystem data): `claude mcp add --transport http raven https://raven.stellar.org/mcp`
- Stellar Skills: https://skills.stellar.org/ and https://github.com/stellar/stellar-dev-skill
- Building with AI guide: https://developers.stellar.org/docs/build/building-with-ai

Use Raven or the Stellar docs to confirm any API signature before writing code against it. Do not guess SDK function names.

### Reference implementations (study, do not copy)
- James Bachini, "Lessons From Building A Stellar Options Contract": https://jamesbachini.com/soroban-options/
- Lusty SCF submission (competitor): https://communityfund.stellar.org/submissions/rec3f7RaBpmtsN85N

### Community
- Stellar Hacks Telegram: https://t.me/+xbR70co9lYU1YmQx
- Stellar Dev Discord: https://discord.gg/stellardev

---

## 10. Testing

### Contracts (`cargo test`)
- Unit tests per function, including every error path.
- Full lifecycle tests for call ITM, call OTM, put ITM, put OTM, strike-equals-spot.
- Oracle tests with a mock SEP-40 contract: stale primary, price before expiry, deviation exceeded, secondary stale (passes with flag), zero/negative price.
- Order book: partial fills, cancel after partial fill, fill after expiry rejected.
- Invariant/property test: for random writers, amounts and settlement prices, `sum(payouts) + sum(reclaims) <= total collateral` and no account goes negative.
- Auth tests using `mock_auths` to confirm each actor requires auth.

### Off-chain
- `pricing.ts` unit tests against known Black-Scholes values.
- Keeper: test the "which series need settling" selector.

### CI (`.github/workflows/ci.yml`)
- Install Rust + `wasm32v1-none` target + Stellar CLI 30.0.1.
- `make build && make test`, `cargo fmt --check`, `cargo clippy -- -D warnings`.
- `npm ci && npm run build && npm test` for `app/` and `keeper/`.

---

## 11. Scripts and Makefile

### Day 1 verification commands
```bash
stellar keys generate deployer --network testnet --fund
stellar contract invoke --id CCYOZJCOPG34LLQQ7N24YXBM7LL62R7ONMZ3G6WZAAYPB5OYKOMJRN63 --network testnet --source deployer -- decimals
stellar contract invoke --id CCYOZJCOPG34LLQQ7N24YXBM7LL62R7ONMZ3G6WZAAYPB5OYKOMJRN63 --network testnet --source deployer -- resolution
stellar contract invoke --id CCYOZJCOPG34LLQQ7N24YXBM7LL62R7ONMZ3G6WZAAYPB5OYKOMJRN63 --network testnet --source deployer -- lastprice --asset '{"Other":"XLM"}'
stellar contract invoke --id CBIHT4HVRIT5OMVLSXZ44J2ZAXYBDDGOSCN3LTN2DOC6SWHDS5IP6BK3 --network testnet --source deployer -- lastprice --asset '{"Other":"XLM"}'
```
Record results (decimals, timestamp units, asset key format, observed update interval) in `docs/oracle-notes.md`.

### Makefile targets
`build` (tokens first, then market), `test`, `fmt`, `lint`, `deploy`, `seed`, `lifecycle`, `app`, `keeper`.

### `scripts/deploy.sh`
Idempotent. Builds, uploads option-token Wasm, deploys mock-usdc and options-market with config, writes `deployments/testnet.json`.

### `scripts/seed.sh`
Creates a set of series (calls and puts around spot, two expiries) and posts sample asks.

### `scripts/lifecycle.sh`
Creates a 10-minute series, writes, posts ask, fills from a second account, waits for expiry, settles, exercises, reclaims, and prints a Markdown table of all transaction hashes for the README.

---

## 12. Coding conventions

- **No inline comments in production code.** Use clear names and small functions. Doc comments on public contract functions are acceptable only where the generated contract spec benefits from them.
- Production-ready output: no TODOs, no commented-out code, no debug prints, no unused imports.
- Rust: `cargo fmt`, `clippy -D warnings`, modules split as in §6.
- TypeScript: strict mode, ESLint + Prettier, no `any`.
- Conventional commits (`feat:`, `fix:`, `test:`, `docs:`, `chore:`). Commit after each working step.
- Secrets only via `.env`. Never print secret keys. Never commit `.env`.
- Testnet only. Never pass `--network mainnet`.
- When unsure of an API, look it up (Raven MCP / docs.rs / Stellar docs). Do not invent addresses, function names or versions.
- Prefer the simplest design that satisfies §5. Do not add features outside scope without Caxton's go-ahead.

---

## 13. README requirements (judging-critical)

1. One-paragraph pitch.
2. **Market fit**: who uses it (XLM holders earning yield via covered calls, USDC holders via cash-secured puts, hedgers), the problem (custodial/server-settled options), why fully on-chain matters, comparison to Lusty stated fairly.
3. Architecture diagram (Mermaid) and contract summary.
4. **Deployed contracts table** (from `deployments/testnet.json`).
5. **Lifecycle proof table**: action → transaction hash → Stellar Expert link, generated by `scripts/lifecycle.sh`. Include at least one ITM and one OTM settlement.
6. Quick start from a fresh clone: prerequisites with versions, `make build test deploy seed`, `cd app && npm i && npm run dev`, keeper start.
7. Testing section with how to run tests and what they cover.
8. Security notes and known limitations (latest-price oracle model, unaudited, testnet only).
9. License.

Nothing in the README may claim a feature that isn't verifiable on testnet.

---

## 14. Schedule

| Date | Deliverable | Done when |
|---|---|---|
| Sat Dec 19 | This file, repo created | Repo public, CLAUDE.md committed |
| Sun Dec 20 | Day 1 verification, workspace builds, CI green | Oracle notes recorded; empty contracts build across SDK 28/30 |
| Mon Dec 21 | option-token, mock-usdc, market: types, create_series, write, close | Unit tests pass |
| Tue Dec 22 | Order book (post/fill/cancel), settle/exercise/reclaim with mock oracle | Lifecycle + invariant tests pass |
| Wed Dec 23 | Real oracle integration, deploy/seed/lifecycle scripts | First real settled series on testnet, hashes captured |
| Thu Dec 24 | Frontend: wallet, chain, write, buy | Can buy an option in the browser |
| Fri Dec 25 | Frontend: portfolio, exercise, reclaim, faucet, BS pricing | Full lifecycle in the browser |
| Sat Dec 26 | Keeper (+ agent if on track) | Keeper settles a series unattended |
| Sun Dec 27 | README, fresh-clone test, polish | A fresh clone works using only the README |
| Mon Dec 28 | Buffer, demo video, Registry publish if time | — |
| Tue Dec 29 | **Submit by 12:00 UTC+1** | BUIDL submitted on DoraHacks |

### Cut order if behind
1. Agent → 2. Registry → 3. Demo video → 4. Faucet screen (use CLI) → 5. Put options (ship calls only).
Never cut: on-chain settlement, tests, deploy scripts, README proof table.

---

## 15. Definition of done (submission checklist)

- [ ] Public repo, license present, history spans Dec 14–29 only.
- [ ] `make build test` passes on a fresh clone; CI green.
- [ ] Contracts deployed to testnet; IDs in README and `deployments/testnet.json`.
- [ ] Lifecycle proof table with real hashes (ITM and OTM).
- [ ] Frontend runs locally from README instructions (or hosted live link).
- [ ] Keeper runs and has settled at least one series on its own.
- [ ] Market fit section written.
- [ ] No secrets in repo (`git log -p | grep -i secret` clean; `.env` ignored).
- [ ] No claims without on-chain evidence.
- [ ] BUIDL submitted on DoraHacks before 12:00 UTC+1, Dec 29.
