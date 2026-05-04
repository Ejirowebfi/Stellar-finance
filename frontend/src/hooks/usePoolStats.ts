import { useEffect, useState } from "react";

interface PoolStats {
  exchangeRate: number; // stXLM per XLM
  tvlXlm: string;
  apy: string;
  loading: boolean;
}

/** Polls the pool contract for live stats. Replace RPC call with your Soroban client. */
export function usePoolStats(): PoolStats {
  const [stats, setStats] = useState<PoolStats>({
    exchangeRate: 1,
    tvlXlm: "0",
    apy: "0.00",
    loading: true,
  });

  useEffect(() => {
    let cancelled = false;

    async function fetchStats() {
      try {
        // TODO: replace with actual Soroban RPC calls
        // const rate = await poolContract.exchange_rate();
        // const tvl  = await poolContract.total_deposited();
        const mockRate = 1.0312;
        const mockTvl = "1_420_000";
        const mockApy = "4.87";

        if (!cancelled) {
          setStats({
            exchangeRate: mockRate,
            tvlXlm: mockTvl,
            apy: mockApy,
            loading: false,
          });
        }
      } catch {
        if (!cancelled) setStats((s) => ({ ...s, loading: false }));
      }
    }

    fetchStats();
    const id = setInterval(fetchStats, 15_000);
    return () => {
      cancelled = true;
      clearInterval(id);
    };
  }, []);

  return stats;
}
