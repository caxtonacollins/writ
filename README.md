# <img src="app/public/logo.svg" alt="" width="40" height="40" align="top" /> Writ

Fully on-chain options on Stellar. Write covered calls and cash-secured puts on XLM, trade them as tokens, and settle permissionlessly against Reflector and RedStone oracles. Built with Soroban.

Built for **Stellar Hacks: Full Orbit** (December 2026). Testnet only.

**Live app: [writoption.vercel.app](https://writoption.vercel.app)**, connected to the testnet deployment below.

![Writ options chain: calls and puts on XLM by expiry and strike, with on-chain asks and Black-Scholes reference prices](docs/images/chain.png)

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

Deployed by `scripts/deploy.sh` and recorded in [`deployments/testnet.json`](deployments/testnet.json) with each contract's Wasm hash. With the pinned toolchain, `make build` from a fresh clone printed the same hashes, so you can check the deployment against the source.

| Contract | ID |
|---|---|
| Writ market | [`CDQZ32IFDW2TSUPWX3MNEYM7K74D7YE7UU2JJKSMEILWVCLSL2ZO5SJO`](https://stellar.expert/explorer/testnet/contract/CDQZ32IFDW2TSUPWX3MNEYM7K74D7YE7UU2JJKSMEILWVCLSL2ZO5SJO) |
| Option token Wasm hash | `88d46e838c545c043c29e71323557ff3d61e16bb42bef8c761a8034fa3d5c297` |
| Mock USDC | [`CDZ63KSRSWXCILRMC4QN2RF644XHINFMF2GREULIHSFWOWMJL4KU5FNL`](https://stellar.expert/explorer/testnet/contract/CDZ63KSRSWXCILRMC4QN2RF644XHINFMF2GREULIHSFWOWMJL4KU5FNL) |
| XLM (native asset contract) | [`CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC`](https://stellar.expert/explorer/testnet/contract/CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC) |
| Reflector oracle (third party) | [`CCYOZJCOPG34LLQQ7N24YXBM7LL62R7ONMZ3G6WZAAYPB5OYKOMJRN63`](https://stellar.expert/explorer/testnet/contract/CCYOZJCOPG34LLQQ7N24YXBM7LL62R7ONMZ3G6WZAAYPB5OYKOMJRN63) |
| RedStone oracle (third party) | [`CBIHT4HVRIT5OMVLSXZ44J2ZAXYBDDGOSCN3LTN2DOC6SWHDS5IP6BK3`](https://stellar.expert/explorer/testnet/contract/CBIHT4HVRIT5OMVLSXZ44J2ZAXYBDDGOSCN3LTN2DOC6SWHDS5IP6BK3) |

## On-chain proof

Every row is a real testnet transaction produced by `scripts/lifecycle.sh`. The same table is in [docs/lifecycle-proof.md](docs/lifecycle-proof.md).

- **Call, in the money** (series 7): strike 0.1082075 USD, settled at 0.1205672 USD with the oracle price of 2026-12-20T13:40:00Z, payoff 0.1025129 per option.
- **Put, out of the money** (series 11): strike 0.1082075 USD, settled at 0.1205672 USD with the oracle price of 2026-12-20T13:40:00Z, payoff 0 per option.

| Action | Series | Transaction |
|---|---|---|
| Create series | Call, in the money | [`b3c1fd3a8c0b…`](https://stellar.expert/explorer/testnet/tx/b3c1fd3a8c0b326cdecaa61fdff588688608de9a5eb9f43d577fa4ecf4e1e5eb) |
| Write | Call, in the money | [`c3f18465bff9…`](https://stellar.expert/explorer/testnet/tx/c3f18465bff979a9ed9fe560749e90843bd9f174afeb22ca0571caad1e1efca9) |
| Close part of the position | Call, in the money | [`2eaef2388e33…`](https://stellar.expert/explorer/testnet/tx/2eaef2388e33495df6554e12e01eda676917a4e6caa6459e8abb8a5c4ca1ba44) |
| Post ask | Call, in the money | [`252f967fc0e3…`](https://stellar.expert/explorer/testnet/tx/252f967fc0e36c12bd896f07e8661cbabe0ccd968e1270ae698444549d479c49) |
| Fill (partial) | Call, in the money | [`c50337f2c90d…`](https://stellar.expert/explorer/testnet/tx/c50337f2c90d6e8890451cf0db74b073cb004bfb34d977d341daa547266d1d3a) |
| Cancel the rest of the ask | Call, in the money | [`d5d9fa5036ee…`](https://stellar.expert/explorer/testnet/tx/d5d9fa5036ee439624ed127d79d7faf5f67759b4943da0fcd23f972373668b55) |
| Create series | Put, out of the money | [`7610aa2bf509…`](https://stellar.expert/explorer/testnet/tx/7610aa2bf5090423b4baeb68de4b1ae7661e47fc7c92af27fb6b99b1fcd8ed82) |
| Write | Put, out of the money | [`1201259ff070…`](https://stellar.expert/explorer/testnet/tx/1201259ff070acc7fcb0798e908a9c089523b3424df0973953aeb43b0caa1919) |
| Close part of the position | Put, out of the money | [`9235c395c1ae…`](https://stellar.expert/explorer/testnet/tx/9235c395c1aee639d0e0c6ec4efa31e2f19c634e69b3431a5861503e6c6567cd) |
| Post ask | Put, out of the money | [`f646aae42a2d…`](https://stellar.expert/explorer/testnet/tx/f646aae42a2d11386877e5f1b67febe474cf750777d4da4b200284a74a588ae7) |
| Fill (partial) | Put, out of the money | [`84ac91c3d930…`](https://stellar.expert/explorer/testnet/tx/84ac91c3d930d421cdc2665854b584251164000859978050b0e5642c5487562b) |
| Cancel the rest of the ask | Put, out of the money | [`d023991034e4…`](https://stellar.expert/explorer/testnet/tx/d023991034e41808e214d954c02b752a531ac62ab5cfab5fcc1549e298391c86) |
| Settle | Call, in the money | [`f5b74a7c12bf…`](https://stellar.expert/explorer/testnet/tx/f5b74a7c12bf601726a57adefe3299f66777149c6501493b8a0eae30d51e9ee3) |
| Settle | Put, out of the money | [`1ca27c96491c…`](https://stellar.expert/explorer/testnet/tx/1ca27c96491cb8d019784fd4d320a46183290ef22b567a718979624b14e61d09) |
| Exercise | Call, in the money | [`e29a68447bb0…`](https://stellar.expert/explorer/testnet/tx/e29a68447bb023601de80ba18b553e92dc1e2d6a63c13d4ce19b01b6988d078e) |
| Reclaim | Call, in the money | [`87d0a8694bd2…`](https://stellar.expert/explorer/testnet/tx/87d0a8694bd29f69f3f95ee6b55deea62f0b451f40a6e1dd682b24d39861e6ca) |
| Exercise | Put, out of the money | [`29a057a8d956…`](https://stellar.expert/explorer/testnet/tx/29a057a8d956716e9e030a7f644968137239897c0d38237224e6cdcc85499193) |
| Reclaim | Put, out of the money | [`863f59f5a4eb…`](https://stellar.expert/explorer/testnet/tx/863f59f5a4eb17c28165bebd514eae79a0c1b64b5e088f774021d134bb2b296e) |

### Keeper and app

The keeper settled series 8 on its own, 37 seconds after expiry. The position was then redeemed through the web app.

| Action | Transaction |
|---|---|
| Settle (keeper) | [`65306845cce8…`](https://stellar.expert/explorer/testnet/tx/65306845cce8517bea2f27e0568bcbc5cc3016dd9a7d3b38a9a097766b230431) |
| Exercise (app) | [`cb71afc5eb25…`](https://stellar.expert/explorer/testnet/tx/cb71afc5eb25c75961a9ce81245d542ad515f694dea8edf3849338bb37fcc2b7) |
| Reclaim (app) | [`301c387cdca2…`](https://stellar.expert/explorer/testnet/tx/301c387cdca244a490386b04e0309b6bb9d7b75237ff137e84a80ade97838d2a) |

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

The quickest way is the hosted copy at [writoption.vercel.app](https://writoption.vercel.app). To run it locally instead: the repository already points at our testnet deployment, so you can skip deploying and go straight to the app:

```bash
cd app
npm install
npm run dev
```

Open http://localhost:5173, connect a testnet wallet (Freighter, Varial, xBull or Albedo), and open the Faucet tab for XLM and mUSDC. Then write or buy an option.

Everything in the lifecycle is available in the app: open a new series and write it (Write), buy from the order book (Chain), and from Portfolio resell options you hold, close or cancel before expiry, then settle, exercise and reclaim after it.

### Deploy your own copy

```bash
cp .env.example .env
stellar keys generate deployer --network testnet --fund
rm deployments/testnet.json
make deploy
make seed
```

`make deploy` writes contract IDs to `deployments/testnet.json` and skips any contract that file already lists with the same Wasm hash, which is why you remove it first. A market you deploy starts empty; `make seed` opens 12 series and posts asks on them. It takes a few minutes and can be run again to resume.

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
- [Stellar CLI](https://developers.stellar.org/docs/tools/cli) TypeScript contract bindings
- [Stellar Wallets Kit](https://stellarwalletskit.dev)

## License

MIT
