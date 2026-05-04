# Stellar Liquid Yield Protocol

A production-grade, Lido-style liquid yield protocol built on the [Stellar](https://stellar.org) network using [Soroban](https://soroban.stellar.org) smart contracts and a Next.js frontend.

Users deposit native XLM into the protocol and receive `stXLM` — a liquid derivative token that automatically appreciates in value as the protocol earns yield from Soroban-native strategies (e.g. decentralized lending markets). At any time, users can burn their `stXLM` to redeem the original XLM plus accumulated yield.

This repository is structured as a flagship open-source project for the **Stellar Drips Wave** contributor program. Every module is scoped so that contributors can claim, build, and merge isolated tasks without conflicts.

---

## How It Works

### The Core Loop

```
User deposits XLM
       │
       ▼
  Pool Contract
  ├── checks protocol is not paused (via RBAC)
  ├── transfers XLM from user into pool
  ├── calculates stXLM shares at current exchange rate
  ├── mints stXLM to user (via stXLM contract)
  └── updates total_deposited

       │  (periodically)
       ▼
  Admin calls harvest()
  ├── Pool calls StrategyRouter.harvest()
  ├── Router calls each registered strategy's harvest()
  ├── Strategies return yield in stroops (XLM sub-units)
  └── Pool adds yield to total_deposited
      → exchange rate rises, all stXLM holders benefit

       │  (when user wants out)
       ▼
  User calls withdraw(shares)
  ├── Pool calculates XLM owed at current (higher) exchange rate
  ├── Burns stXLM from user
  └── Transfers XLM back to user (original + yield)
```

### Why stXLM Appreciates

The exchange rate is defined as:

```
exchange_rate = total_deposited / total_supply   (in 7-decimal fixed point)
```

When yield is harvested, `total_deposited` increases but no new `stXLM` is minted. So each existing `stXLM` token becomes redeemable for more XLM over time — exactly like Lido's `stETH` rebasing model, but implemented as a share-price model instead.

**Deposit formula** (shares minted):
```
shares = deposit_amount × total_supply / total_deposited
         (1:1 on the very first deposit when supply = 0)
```

**Withdrawal formula** (XLM returned):
```
xlm_returned = shares_burned × total_deposited / total_supply
```

**Example:**
1. Alice deposits 100 XLM. Supply = 0, so she gets 100 stXLM. Rate = 1.0.
2. Bob deposits 100 XLM. He gets 100 stXLM. Total deposited = 200, supply = 200. Rate = 1.0.
3. Harvest brings in 20 XLM yield. Total deposited = 220, supply still = 200. Rate = 1.1.
4. Alice withdraws her 100 stXLM → receives `100 × 220 / 200 = 110 XLM`. She earned 10 XLM.

---

## Architecture

```
stellar-finance/
│
├── Cargo.toml                          # Soroban workspace (4 crates)
│
├── contracts/
│   ├── rbac/                           # Role-Based Access Control
│   │   └── src/lib.rs
│   ├── pool/                           # Main Deposit Pool
│   │   └── src/lib.rs
│   ├── stxlm/                          # stXLM Liquid Derivative Token
│   │   └── src/lib.rs
│   ├── strategy-router/                # Yield Strategy Registry
│   │   └── src/lib.rs
│   └── tests/
│       └── integration_test.rs         # Cross-contract RBAC ↔ Pool tests
│
├── frontend/
│   └── src/
│       ├── app/
│       │   ├── layout.tsx              # Root layout, imports globals.css
│       │   ├── page.tsx                # Root page — composes DepositForm + TxHistory
│       │   └── globals.css             # Tailwind directives + glass-card / ghost-input tokens
│       ├── components/
│       │   ├── deposit/
│       │   │   ├── DepositForm.tsx     # RHF + Zod + glassmorphism deposit UI
│       │   │   └── WithdrawForm.tsx    # [Issue #3] Mirror of DepositForm for withdrawals
│       │   └── dashboard/
│       │       ├── NeonTicker.tsx      # APY / TVL / Rate live display widget
│       │       └── TxHistory.tsx       # [Issue #1] Dexie-backed transaction history panel
│       ├── hooks/
│       │   └── usePoolStats.ts         # Polls pool contract for exchange rate, TVL, APY
│       ├── lib/
│       │   └── db.ts                   # Dexie schema + recordTx() + getTxHistory()
│       └── types/
│           └── deposit.ts              # Zod schemas and inferred TypeScript types
│
└── .github/
    └── ISSUE_TEMPLATE/
        ├── drips-wave-01-dexie-tx-history.md
        ├── drips-wave-02-rbac-unit-tests.md
        └── drips-wave-03-withdraw-ui.md
```

---

## Smart Contracts

All contracts are written in Rust targeting the `wasm32-unknown-unknown` Soroban runtime. They share a single Cargo workspace and cross-call each other via generated client types.

### Contract Dependency Graph

```
         ┌─────────┐
         │  rbac   │  ← source of truth for all access control
         └────┬────┘
              │ queried by
    ┌─────────┼──────────┐
    ▼         ▼          ▼
 ┌──────┐ ┌───────┐ ┌─────────────────┐
 │ pool │ │ stxlm │ │ strategy-router │
 └──┬───┘ └───────┘ └─────────────────┘
    │ calls
    ▼
 strategy-router
    │ calls
    ▼
 [strategy contracts] (external, implement YieldStrategyTrait)
```

---

### `contracts/rbac` — Role-Based Access Control

The security foundation of the entire protocol. Every other contract cross-calls this one before executing privileged operations.

**Roles:**

| Role | Symbol | Who holds it | What it unlocks |
|---|---|---|---|
| `ADMIN` | `"ADMIN"` | Deployer / multisig | Grant/revoke roles, pause/unpause protocol |
| `OPERATOR` | `"OPERATOR"` | Protocol team | Add/remove yield strategies |
| `MINTER` | `"MINTER"` | Pool contract address | Mint and burn stXLM |

**Storage layout:**
- `Role(symbol, address) → bool` in **persistent** storage (survives ledger expiry)
- `Paused → bool` in **instance** storage (tied to contract lifetime)

**Key functions:**

```rust
initialize(admin: Address)                          // bootstrap — admin gets ADMIN role
grant_role(caller, role, account)                   // ADMIN only
revoke_role(caller, role, account)                  // ADMIN only
has_role(role, account) -> bool                     // public read
pause(caller) -> Result<(), RbacError>              // ADMIN only; errors if already paused
unpause(caller) -> Result<(), RbacError>            // ADMIN only; errors if not paused
is_paused() -> bool                                 // public read; checked by pool on every write
```

**Error types:** `Unauthorized(1)`, `AlreadyPaused(2)`, `NotPaused(3)`

---

### `contracts/stxlm` — Liquid Derivative Token

The `stXLM` token contract. Implements a minimal fungible token interface sufficient for the protocol. It does **not** implement the full SEP-41 token standard — that is a planned extension.

**Storage layout:**
- `Balance(address) → i128` in **persistent** storage
- `TotalSupply → i128`, `Name`, `Symbol`, `Decimals` in **instance** storage
- `RbacId → Address` — the RBAC contract to check MINTER role against

**Key functions:**

```rust
initialize(rbac_id: Address)
mint(caller, to, amount) -> Result<(), TokenError>   // MINTER role required
burn(caller, from, amount) -> Result<(), TokenError> // MINTER role required; checks balance
balance(account) -> i128
total_supply() -> i128
decimals() -> u32   // 7 (matches XLM's stroop precision)
name() -> String    // "Staked XLM"
symbol() -> String  // "stXLM"
```

**Security:** `mint` and `burn` both call `rbac.has_role(MINTER, caller)` at runtime. Only the Pool contract address — which is granted MINTER during deployment — can change token supply.

---

### `contracts/pool` — Main Deposit Pool

The central contract users interact with. Holds all deposited XLM, manages the share accounting, and orchestrates yield harvesting.

**Storage layout:**
- `RbacId`, `StxlmId`, `RouterId`, `XlmId` — contract addresses, set at init
- `TotalDeposited → i128` — total XLM under management (increases with yield)

**Key functions:**

```rust
initialize(rbac_id, stxlm_id, router_id, xlm_id)

// User-facing
deposit(depositor, amount) -> Result<i128, PoolError>   // returns shares minted
withdraw(user, shares) -> Result<i128, PoolError>        // returns XLM returned

// Admin-only
harvest(caller) -> Result<i128, PoolError>               // returns yield credited

// Views
total_deposited() -> i128
exchange_rate() -> i128   // scaled ×10^7; e.g. 10_312_000 = 1.0312 XLM per stXLM
```

**Deposit flow (step by step):**
1. `depositor.require_auth()` — Soroban enforces wallet signature
2. `rbac.is_paused()` — reverts with `PoolError::Paused` if true
3. `token::Client(xlm).transfer(depositor → pool, amount)` — pulls XLM
4. `shares = amount × total_supply / total_deposited` (or `amount` if first deposit)
5. `stxlm.mint(pool → depositor, shares)`
6. `total_deposited += amount`

**Withdrawal flow:**
1. Auth + pause check
2. `xlm_amount = shares × total_deposited / total_supply`
3. `stxlm.burn(pool, user, shares)`
4. `token::Client(xlm).transfer(pool → user, xlm_amount)`
5. `total_deposited -= xlm_amount`

**Harvest flow:**
1. ADMIN auth check
2. `router.harvest()` — iterates all registered strategies, collects yield
3. `total_deposited += yield_amount` — rate rises, no new shares minted

**Error types:** `Paused(1)`, `ZeroAmount(2)`, `Unauthorized(3)`, `InsufficientShares(4)`

---

### `contracts/strategy-router` — Yield Strategy Registry

A pluggable registry of yield-generating strategy contracts. The pool calls `harvest()` on the router; the router fans out to each registered strategy.

**Storage layout:**
- `RbacId`, `PoolId` — set at init
- `Strategies → Vec<Address>` — ordered list of active strategy contract addresses

**Key functions:**

```rust
initialize(rbac_id, pool_id)
add_strategy(caller, strategy) -> Result<(), RouterError>     // OPERATOR only
remove_strategy(caller, strategy) -> Result<(), RouterError>  // OPERATOR only; errors if not found
harvest() -> i128                                              // pool (MINTER role) only
strategies() -> Vec<Address>                                   // public read
```

**Strategy interface:** Any contract registered as a strategy must implement:

```rust
pub trait YieldStrategyTrait {
    fn harvest(env: Env) -> i128;  // returns yield in stroops, transfers XLM to pool
}
```

**Error types:** `Unauthorized(1)`, `StrategyNotFound(2)`

---

## Frontend

Built with **Next.js 14** (App Router), **TypeScript**, **Tailwind CSS**, **React Hook Form**, **Zod**, and **Dexie** (IndexedDB).

### Design System

The UI uses three reusable visual patterns:

- **Glass card** — `rounded-2xl bg-white/5 backdrop-blur-xl border border-white/10 ring-1 ring-white/10 shadow-[0_0_60px_-15px_rgba(139,92,246,0.3)]`
- **Ghost input** — borderless background, only a bottom border that glows on focus: `border-b-2 border-white/20 focus:border-violet-500`
- **Neon button** — `ring-2 ring-violet-500/30 shadow-[0_0_30px_-5px_rgba(139,92,246,0.5)]` with hover glow intensification

These are extracted as `@layer components` utilities in `globals.css` (`.glass-card`, `.ghost-input`, `.neon-btn`).

### Key Files

**`components/deposit/DepositForm.tsx`**
The main user-facing deposit interface. Uses `react-hook-form` with a `zodResolver` for validation (minimum 1 XLM). Shows a live "You receive" estimate that updates as the user types, calculated as `amount / exchangeRate`. On submit, calls the injected `onDeposit` prop (Soroban RPC client), then writes the transaction to IndexedDB via `recordTx()`.

**`components/dashboard/NeonTicker.tsx`**
A reusable stat display widget. Accepts `label`, `value`, `unit`, and `color` (`cyan | violet | emerald`). Applies a CSS `text-shadow` neon glow effect matching the color. Used in a 3-column bento grid to show APY, TVL, and exchange rate.

**`hooks/usePoolStats.ts`**
Polls the pool contract every 15 seconds for `exchange_rate()` and `total_deposited()`. Returns `{ apy, tvlXlm, exchangeRate, loading }`. The RPC call is currently stubbed with mock data — replace with a real `soroban-client` or `@stellar/stellar-sdk` call.

**`lib/db.ts`**
Dexie (IndexedDB) schema. Stores every deposit and withdrawal locally as a permanent audit trail. Schema:

```ts
interface TxRecord {
  id?: number;
  type: "deposit" | "withdraw";
  amountXlm: string;
  sharesStxlm: string;
  txHash: string;
  timestamp: number;
  walletAddress: string;
}
```

Exports `recordTx(tx)` and `getTxHistory(walletAddress)`.

**`types/deposit.ts`**
Zod schema for the deposit form. Validates that the amount is a positive number ≥ 1 XLM. Exports the inferred `DepositFormValues` TypeScript type.

---

## Deployment Order

Contracts must be deployed in this order because each depends on the address of the previous:

```
1. Deploy rbac          → get RBAC_ID
2. Deploy stxlm         → initialize(RBAC_ID)
3. Deploy pool          → initialize(RBAC_ID, STXLM_ID, ROUTER_ID, XLM_ID)
4. Deploy strategy-router → initialize(RBAC_ID, POOL_ID)
5. rbac.grant_role(admin, MINTER, POOL_ID)      ← pool can now mint stXLM
6. rbac.grant_role(admin, OPERATOR, ops_wallet) ← ops can manage strategies
```

---

## Contributor Setup (Ubuntu)

```bash
# 1. Rust + Soroban toolchain
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"
rustup target add wasm32-unknown-unknown
cargo install --locked soroban-cli@21.0.0

# 2. Clone
git clone https://github.com/your-org/stellar-finance.git
cd stellar-finance

# 3. Run all contract tests
cargo test --workspace

# 4. Run tests for a single contract
cargo test -p stellar-rbac

# 5. Frontend
cd frontend
npm install
npm run dev     # http://localhost:3000
npm run build   # type-check + production build
```

---

## Drips Wave Issues

Three atomic, conflict-free tasks ready for contributors to claim:

| # | Title | Skill | Scope |
|---|---|---|---|
| [#1](.github/ISSUE_TEMPLATE/drips-wave-01-dexie-tx-history.md) | Dexie Transaction History Panel | React, TypeScript | 1 new file |
| [#2](.github/ISSUE_TEMPLATE/drips-wave-02-rbac-unit-tests.md) | RBAC Unit Tests | Rust, Soroban | Tests only, 1 existing file |
| [#3](.github/ISSUE_TEMPLATE/drips-wave-03-withdraw-ui.md) | Glassmorphism Withdraw Component | React, Tailwind | 1 new file |

Each issue includes exact acceptance criteria, local setup commands, and a scope note. No two issues touch the same file.

---

## Tech Stack

| Layer | Technology |
|---|---|
| Smart contracts | Rust, Soroban SDK 21, `wasm32-unknown-unknown` |
| Contract testing | Soroban testutils (`mock_all_auths`, `register_contract`) |
| Frontend framework | Next.js 14 (App Router) |
| Language | TypeScript 5 (strict mode) |
| Styling | Tailwind CSS 3 |
| Forms & validation | React Hook Form 7 + Zod 3 |
| Local persistence | Dexie 3 (IndexedDB) |
| Build | `cargo build --target wasm32-unknown-unknown`, `next build` |

---

## License

MIT
