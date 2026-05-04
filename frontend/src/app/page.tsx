import { DepositForm } from "@/components/deposit/DepositForm";

// Placeholder wallet address — replace with real Freighter/wallet adapter
const DEMO_WALLET = "GDEMO...STELLAR";

export default function Home() {
  return (
    <main>
      <DepositForm walletAddress={DEMO_WALLET} />
      {/* TxHistory added by Issue #1 contributor */}
    </main>
  );
}
