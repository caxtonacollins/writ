# Writ

Fully on-chain options on Stellar. Write covered calls and cash-secured puts on XLM, trade them as tokens, and settle permissionlessly against Reflector and RedStone oracles. Built with Soroban.

Built for **Stellar Hacks: Full Orbit** (December 2026). Testnet only.

---

## Why Writ

Options let XLM holders earn yield by selling upside (covered calls) and let USDC holders earn yield by committing to buy lower (cash-secured puts). On Stellar today, option products either settle on a server or hold user collateral in an operator-controlled account. Users have to trust the operator to pay out correctly.

Writ removes the operator:

- **Contract-held collateral.** Every option is fully backed the moment it is written. No admin function can move user funds.
- **Permissionless settlement.** After expiry, anyone can call `settle`. The price comes from on-chain oracles, not a server.
- **Tradable options.** Each series has its own SEP-41 token. Holders can sell, transfer or exercise without asking anyone.
- **Dual-oracle check.** Reflector sets the settlement price; RedStone cross-checks it and blocks settlement if the two disagree beyond a set tolerance.
- **No liquidations.** Full collateralization means no margin calls, health factors or liquidation bots.

### Who it's for

| User | Action | Outcome |
|---|---|---|
| XLM holder | Writes a covered call, sells it | Earns USDC premium; gives up upside above the strike |
| USDC holder | Writes a cash-secured put, sells it | Earns USDC premium; may end up effectively buying XLM at the strike |
| Trader / hedger | Buys a call or put | Defined-risk exposure to XLM price moves |

### How Writ differs from existing Stellar options products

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
5. **Settle**: after expiry, anyone calls `settle`. The contract reads Reflector, requires the price timestamp to be at or after expiry, cross-checks RedStone, and records the settlement price.
6. **Exercise**: holders burn tokens and receive the payoff.
7. **Reclaim**: writers withdraw whatever collateral the payoff did not use.

### Payoff

| Type | Collateral per option | Payoff per option |
|---|---|---|
| Call | 1 XLM | `max(0, S − K) / S` XLM |
| Put | `K` USDC | `max(0, K − S)` USDC |

`S` is the settlement price and `K` the strike, both in USD per XLM. Holder payoffs round down; any dust stays with writers.

---

## Repository layout

```
contracts/
  options-market/   Soroban SDK 30, core market logic
  option-token/     Soroban SDK 28, OpenZeppelin fungible token per series
  mock-usdc/        Soroban SDK 28, testnet USDC with faucet
app/                React + TypeScript frontend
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
| Rust | stable, with `wasm32v1-none` target |
| Stellar CLI | 30.0.1 |
| Node.js | 22.12 or later |
| make | any |

```bash
rustup target add wasm32v1-none
cargo install --locked stellar-cli --version 30.0.1
```

### Build and test

```bash
git clone https://github.com/caxtonacollins/writ.git
cd writ
make build
make test
```

### Deploy to testnet

```bash
cp .env.example .env
stellar keys generate deployer --network testnet --fund
make deploy
make seed
```

`make deploy` writes contract IDs to `deployments/testnet.json`. To reproduce the proof table end to end:

```bash
make lifecycle
```

### Run the app

```bash
cd app
npm install
npm run dev
```

Open http://localhost:5173, connect a testnet wallet (Freighter/Varial, xBull or Albedo), fund it with Friendbot and the mUSDC faucet, then write or buy an option.

### Run the keeper

```bash
cd keeper
npm install
npm start
```

The keeper watches for expired series and settles them. Set `KEEPER_SECRET` in `.env`.

---

## Testing

```bash
make test
```

Covers:

- Every public function and every error path
- Full lifecycles for calls and puts, in and out of the money, and at the strike
- Oracle edge cases: stale primary, price before expiry, oracle disagreement, stale secondary, invalid price
- Order book partial fills and cancellations
- A property test that total payouts plus reclaims never exceed deposited collateral
- Authorization on every state-changing call

CI runs formatting, Clippy, contract tests and frontend/keeper builds on every push.

---

## Security and limitations

- **Unaudited. Testnet only.** Do not deploy to mainnet or use with real funds.
- **Latest-price oracle model.** The oracles expose only their latest price, so settlement uses the first valid price at or after expiry. Settlement should be called promptly; the bundled keeper does this.
- **Secondary oracle freshness.** RedStone on testnet can update as rarely as every 12–24 hours. When its price is older than the configured limit, settlement proceeds on Reflector alone and the `settled` event records that the cross-check was skipped.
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
