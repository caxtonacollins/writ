# Writ

Fully on-chain options on Stellar. Write covered calls and cash-secured puts on XLM, trade them as tokens, and settle permissionlessly against Reflector and RedStone oracles. Built with Soroban.

Built for **Stellar Hacks: Full Orbit** (December 2026). Testnet only.

---

## Why Writ

Options let XLM holders earn yield by selling upside (covered calls) and let USDC holders earn yield by committing to buy lower (cash-secured puts). On Stellar today, option products either settle on a server or hold user collateral in an operator-controlled account. Users have to trust the operator to pay out correctly.

Writ removes the operator:

- **Contract-held collateral.** Every option is fully backed the moment it is written. No admin function can move user funds.
- **Permissionless, deterministic settlement.** After expiry, anyone can call `settle`. The contract looks up Reflector's first price at or after expiry, so the result does not depend on who settles or when.
- **Tradable options.** Each series has its own SEP-41 token. Holders can sell, transfer or exercise without asking anyone.
- **Dual-oracle check.** Reflector sets the settlement price; RedStone cross-checks it and blocks settlement if the two disagree by more than 3%.
- **No liquidations.** Full collateralization means no margin calls, health factors or liquidation bots.

### Who it's for

| User | Action | Outcome |
|---|---|---|
| XLM holder | Writes a covered call, sells it | Earns USDC premium; gives up upside above the strike |
| USDC holder | Writes a cash-secured put, sells it | Earns USDC premium; may end up effectively buying XLM at the strike |
| Trader / hedger | Buys a call or put | Defined-risk exposure to XLM price moves |

### How Writ differs from existing Stellar options products

[Lusty](https://communityfund.stellar.org/submissions/rec3f7RaBpmtsN85N) already offers covered calls and cash-secured puts on XLM, priced with Reflector, so Writ is not the first options product on Stellar. The difference is who has to be trusted. As we understand its public submission, Lusty settles from a server and holds collateral in a distributor account. Writ does both in the contract.

| | Server-settled products | Writ |
|---|---|---|
| Collateral custody | Operator account | Smart contract |
| Settlement | Backend job | Permissionless `settle()` |
| Option ownership | Deposit receipt | Transferable SEP-41 token |
| Secondary market | No | On-chain order book |
| Oracle | Single feed | Reflector + RedStone cross-check |

---

## How it works

```mermaid
flowchart LR
    W[Writer] -- collateral --> M[Writ Market]
    M -- mints --> T[Series Option Token]
    T --> W
    W -- post ask --> M
    B[Buyer] -- USDC premium --> M
    M -- option tokens --> B
    K[Keeper / anyone] -- settle after expiry --> M
    R[Reflector] -- primary price --> M
    S[RedStone] -- cross-check --> M
    B -- exercise --> M
    M -- payoff --> B
    W -- reclaim --> M
    M -- remaining collateral --> W
```

### Lifecycle

1. **Create series**: anyone creates a call or put with a strike and expiry. The market deploys a dedicated option token for it.
2. **Write**: the writer deposits collateral (1 XLM per call, strike × 1 USDC per put) and receives option tokens.
3. **Trade**: the writer posts an ask on the on-chain order book; buyers fill it with USDC. Partial fills are supported.
4. **Close (optional)**: before expiry, a writer holding their own tokens can burn them and withdraw collateral.
5. **Settle**: after expiry, anyone calls `settle`. The contract reads Reflector, takes its first 5-minute price at or after expiry, cross-checks RedStone, and records the price and its timestamp.
6. **Exercise**: holders burn tokens and receive the payoff.
7. **Reclaim**: writers withdraw whatever collateral the payoff did not use.

### Payoff

| Type | Collateral per option | Payoff per option |
|---|---|---|
| Call | 1 XLM | `max(0, S − K) / S` XLM |
| Put | `K` USDC | `max(0, K − S)` USDC |

`S` is the settlement price and `K` the strike, both in USD per XLM. Payoffs and reclaims round down and deposits round up, so a series can never owe more than it holds.

---

## Repository layout

```
contracts/
  options-market/   Soroban SDK 30, core market logic
  option-token/     Soroban SDK 28, OpenZeppelin fungible token per series
  mock-usdc/        Soroban SDK 28, testnet USDC with faucet
app/                React + TypeScript frontend
docs/               Oracle research and lifecycle proof
keeper/             Settlement keeper (Node.js)
scripts/            Deploy, seed and lifecycle scripts
deployments/        Generated testnet contract IDs
```

The market and the token contracts use different Soroban SDK versions because OpenZeppelin `stellar-tokens` 0.8.0 targets SDK 28. They compile to separate Wasm binaries and communicate through the standard SEP-41 interface.

---

## Deployed contracts (testnet)

Populated by `scripts/deploy.sh` and mirrored in [`deployments/testnet.json`](deployments/testnet.json).

| Contract | ID |
|---|---|
| Writ Market | `pending deployment` |
| Option token Wasm hash | `pending deployment` |
| Mock USDC | `pending deployment` |
| Reflector oracle | `pending verification` |
| RedStone oracle | `pending verification` |

## On-chain proof

Every row below is a real testnet transaction produced by `scripts/lifecycle.sh`.

| Step | Series | Transaction |
|---|---|---|
| Create series | — | `pending` |
| Write | — | `pending` |
| Post ask | — | `pending` |
| Fill | — | `pending` |
| Settle (in the money) | — | `pending` |
| Exercise | — | `pending` |
| Reclaim | — | `pending` |
| Settle (out of the money) | — | `pending` |

---

## Quick start

### Prerequisites

| Tool | Version |
|---|---|
| Rust | installed through [rustup](https://rustup.rs); `rust-toolchain.toml` selects 1.100.1 and the Wasm target |
| Stellar CLI | 30.0.1 |
| Node.js | 22.12 or later |
| make, jq, curl | any |

```bash
cargo install --locked stellar-cli --version 30.0.1
```

Prebuilt CLI binaries are on the [release page](https://github.com/stellar/stellar-cli/releases/tag/v30.0.1).

### Build and test

```bash
git clone https://github.com/caxtonacollins/writ.git
cd writ
make build
make test
```

`make test` installs the app and keeper dependencies on its first run.

### Run the app

The repository already points at our testnet deployment, so you can skip deploying and go straight to the app:

```bash
cd app
npm install
npm run dev
```

Open http://localhost:5173, connect a testnet wallet (Freighter, Varial, xBull or Albedo), and open the Faucet tab for XLM and mUSDC. Then write or buy an option.

### Deploy your own copy

```bash
cp .env.example .env
stellar keys generate deployer --network testnet --fund
make deploy
make seed
```

`make deploy` writes contract IDs to `deployments/testnet.json` and skips anything already deployed from the same build. A market you deploy starts empty; `make seed` opens 12 series and posts asks on them. It takes a few minutes and can be run again to resume.

To reproduce the proof table end to end, which waits about 10 minutes for a real expiry:

```bash
make lifecycle
```

### Run the keeper

Create a funded account, put its secret key in `.env` as `KEEPER_SECRET`, and start the keeper:

```bash
stellar keys generate keeper --network testnet --fund
stellar keys secret keeper
cd keeper
npm install
npm start
```

The keeper checks for expired series every 30 seconds and settles them.

---

## Testing

```bash
make test
```

Covers:

- Every public function and every contract error
- Full lifecycles for calls and puts, in and out of the money, and at the strike
- Oracle edge cases: settling late, unaligned expiry, stale or invalid prices, oracle disagreement, stale or missing RedStone data
- Order book partial fills, resale and cancellation
- Property tests over random writers, strikes and prices: payouts plus reclaims never exceed the collateral
- Authorization on every call that acts for a user
- Black-Scholes pricing, amount parsing and the keeper's series selection

CI runs formatting, Clippy, contract tests, and the app and keeper builds on every push.

---

## Security and limitations

- **Unaudited. Testnet only.** Do not deploy to mainnet or use with real funds.
- **Oracle history is limited.** Reflector kept about 20 hours of prices when we measured it. A series settled later than that uses the latest price instead, if it is at most 15 minutes old. Settling promptly avoids this, and the keeper does so.
- **The cross-check can be skipped.** If RedStone has no valid price within 24 hours of the settlement price, settlement proceeds on Reflector alone and the `settled` event records `secondary_checked = false`.
- **Oracle disagreement delays settlement.** While the two oracles differ by more than 3%, a series cannot settle and its collateral stays locked.
- **Concurrent submissions can conflict.** Series and ask IDs are sequential. If two accounts create a series or post an ask in the same ledger, one transaction can fail without changing any balances and must be sent again.
- **Single underlying.** XLM/USD only.
- **European, cash-settled options only.** No early exercise.

---

## Built with

- [Soroban](https://developers.stellar.org/docs/build/smart-contracts) smart contracts
- [OpenZeppelin Contracts for Stellar](https://docs.openzeppelin.com/stellar-contracts)
- [Reflector](https://reflector.network) and [RedStone](https://www.redstone.finance) oracles
- [Scaffold Stellar](https://developers.stellar.org/docs/tools/scaffold-stellar)
- [Stellar Wallets Kit](https://stellarwalletskit.dev)

## License

MIT
