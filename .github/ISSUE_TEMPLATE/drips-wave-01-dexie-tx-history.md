---
name: "🗄️ [Frontend] Implement Transaction History Panel with Dexie (IndexedDB)"
about: Good First Issue — Drips Wave
labels: ["good first issue", "drips-wave", "frontend", "dexie"]
---

## Context

The protocol already records every deposit and withdrawal to IndexedDB via `frontend/src/lib/db.ts` (using [Dexie](https://dexie.org/)). What's missing is a UI panel that reads and displays this local audit trail to the user.

The `getTxHistory(walletAddress)` function is already implemented and returns `TxRecord[]`:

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

## Task

Create `frontend/src/components/dashboard/TxHistory.tsx` — a React component that:

1. Accepts `walletAddress: string` as a prop.
2. Calls `getTxHistory(walletAddress)` on mount (and re-fetches after each new deposit via a `refreshKey` prop or `useLiveQuery`).
3. Renders a scrollable list of transactions inside the existing glassmorphism card style (see `DepositForm.tsx` for reference classes).
4. Each row must show: type badge (`deposit` / `withdraw`), XLM amount, stXLM shares, truncated tx hash (first 8 + last 6 chars), and a human-readable relative timestamp (e.g. "2 min ago").

## Acceptance Criteria

- [ ] Component file exists at `frontend/src/components/dashboard/TxHistory.tsx`.
- [ ] Uses `useLiveQuery` from `dexie-react-hooks` so the list updates in real time without a page refresh.
- [ ] Empty state renders a ghost placeholder row with the text "No transactions yet."
- [ ] Deposit rows have a `text-emerald-400` badge; withdraw rows have `text-red-400`.
- [ ] Tx hash is truncated and links to `https://stellar.expert/explorer/testnet/tx/{txHash}`.
- [ ] No new dependencies beyond `dexie-react-hooks` (already in scope).
- [ ] Component is exported and imported in `frontend/src/app/page.tsx` below the `DepositForm`.

## Local Setup

```bash
# Clone and install
git clone https://github.com/your-org/stellar-finance.git
cd stellar-finance/frontend
npm install

# Run dev server
npm run dev
```

## Scope Note

This task is **frontend only** — no Rust/Soroban changes required. It touches exactly one new file and one import line.
