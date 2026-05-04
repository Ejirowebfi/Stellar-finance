---
name: "🎨 [Frontend] Build Glassmorphism Withdraw Component"
about: Good First Issue — Drips Wave
labels: ["good first issue", "drips-wave", "frontend", "ui", "tailwind"]
---

## Context

The deposit flow is complete in `frontend/src/components/deposit/DepositForm.tsx`. The **withdraw flow** is missing. It is the mirror image: the user inputs an amount of **stXLM** to burn and receives **XLM** back at the current exchange rate.

The design language is already established — glassmorphism cards, ghost-style inputs, neon violet accents, and `ring`/`shadow` Tailwind utilities. Your job is to replicate that pattern for the withdraw action.

## Task

Create `frontend/src/components/deposit/WithdrawForm.tsx`:

1. **Form**: React Hook Form + Zod. Schema validates that `sharesAmount` is a positive number and does not exceed the user's stXLM balance (passed as a prop `maxShares: string`).
2. **Estimated receive row**: shows `sharesAmount × exchangeRate` XLM, mirroring the deposit component's "You receive" row.
3. **Styling**: must match `DepositForm.tsx` exactly — same card classes, same ghost input border-bottom style, same button ring/shadow utilities. The submit button accent color should be `red-500` (withdraw) instead of `violet-600` (deposit).
4. **On submit**: call the injected `onWithdraw(sharesStoops: bigint) => Promise<string>` prop, record the tx via `recordTx({ type: "withdraw", ... })`, and show the success hash.

## Acceptance Criteria

- [ ] File exists at `frontend/src/components/deposit/WithdrawForm.tsx`.
- [ ] Zod schema rejects amounts > `maxShares` with message `"Insufficient stXLM balance"`.
- [ ] Estimated XLM output updates live as the user types.
- [ ] Submit button is disabled and shows "Confirming…" while `onWithdraw` is in-flight.
- [ ] Transaction is recorded to IndexedDB via `recordTx` on success.
- [ ] Visual design is consistent with `DepositForm.tsx` (reviewer will compare screenshots).
- [ ] `npm run build` passes with no TypeScript errors.

## Design Reference

See `DepositForm.tsx` for exact Tailwind class patterns. Key classes to reuse:

```
rounded-2xl border border-white/10 bg-white/5 backdrop-blur-xl
shadow-[0_0_60px_-15px_rgba(139,92,246,0.3)] ring-1 ring-white/10
border-b-2 border-white/20 hover:border-white/40 focus:border-red-500
bg-red-600 hover:bg-red-500 ring-2 ring-red-500/30 shadow-[0_0_30px_-5px_rgba(239,68,68,0.5)]
```

## Local Setup

```bash
git clone https://github.com/your-org/stellar-finance.git
cd stellar-finance/frontend
npm install
npm run dev
# Open http://localhost:3000
```

## Scope Note

This task is **frontend only**, one new file. No Rust/Soroban changes. The `onWithdraw` prop can be left as a no-op mock during development.
