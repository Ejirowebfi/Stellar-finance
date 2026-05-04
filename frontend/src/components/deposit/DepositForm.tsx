"use client";

import { useState } from "react";
import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { depositSchema, type DepositFormValues } from "@/types/deposit";
import { recordTx } from "@/lib/db";
import { usePoolStats } from "@/hooks/usePoolStats";
import { NeonTicker } from "@/components/dashboard/NeonTicker";

interface DepositFormProps {
  walletAddress: string;
  /** Injected Soroban pool client — swap for real client in production */
  onDeposit?: (amountStroops: bigint) => Promise<string>;
}

export function DepositForm({ walletAddress, onDeposit }: DepositFormProps) {
  const { apy, tvlXlm, exchangeRate, loading } = usePoolStats();
  const [txHash, setTxHash] = useState<string | null>(null);
  const [submitting, setSubmitting] = useState(false);

  const {
    register,
    handleSubmit,
    watch,
    reset,
    formState: { errors },
  } = useForm<DepositFormValues>({
    resolver: zodResolver(depositSchema),
    defaultValues: { amount: "" },
  });

  const rawAmount = watch("amount");
  const estimatedStxlm =
    rawAmount && !isNaN(Number(rawAmount))
      ? (Number(rawAmount) / exchangeRate).toFixed(7)
      : "—";

  async function onSubmit({ amount }: DepositFormValues) {
    setSubmitting(true);
    try {
      const stroops = BigInt(Math.round(Number(amount) * 10_000_000));
      // Call real Soroban client or mock
      const hash = onDeposit
        ? await onDeposit(stroops)
        : `mock_tx_${Date.now()}`;

      await recordTx({
        type: "deposit",
        amountXlm: amount,
        sharesStxlm: estimatedStxlm,
        txHash: hash,
        timestamp: Date.now(),
        walletAddress,
      });

      setTxHash(hash);
      reset();
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <div className="min-h-screen bg-[#0a0a0f] flex items-center justify-center p-4">
      {/* Identity Bento grid */}
      <div className="w-full max-w-lg grid gap-3">

        {/* Ticker row */}
        <div className="grid grid-cols-3 gap-3">
          <NeonTicker label="APY" value={loading ? "…" : `${apy}%`} color="emerald" />
          <NeonTicker label="TVL" value={loading ? "…" : tvlXlm} unit="XLM" color="cyan" />
          <NeonTicker
            label="Rate"
            value={loading ? "…" : exchangeRate.toFixed(4)}
            unit="XLM/stXLM"
            color="violet"
          />
        </div>

        {/* Glassmorphism deposit card */}
        <div
          className={[
            "rounded-2xl border border-white/10 bg-white/5 backdrop-blur-xl",
            "shadow-[0_0_60px_-15px_rgba(139,92,246,0.3)]",
            "ring-1 ring-white/10 p-6",
          ].join(" ")}
        >
          <h2 className="text-lg font-semibold text-white mb-1">Deposit XLM</h2>
          <p className="text-xs text-white/40 mb-5">
            Receive liquid stXLM and earn yield automatically.
          </p>

          <form onSubmit={handleSubmit(onSubmit)} noValidate className="space-y-4">
            {/* Ghost-style input */}
            <div className="space-y-1">
              <label className="text-xs font-medium text-white/50 uppercase tracking-wider">
                Amount (XLM)
              </label>
              <div className="relative">
                <input
                  type="number"
                  step="any"
                  placeholder="0.00"
                  {...register("amount")}
                  className={[
                    "w-full bg-transparent border-b-2 py-2 pr-16 text-white text-xl",
                    "placeholder:text-white/20 outline-none transition-all duration-200",
                    "focus:border-violet-500",
                    errors.amount
                      ? "border-red-500"
                      : "border-white/20 hover:border-white/40",
                  ].join(" ")}
                />
                <span className="absolute right-0 top-2 text-white/40 text-sm font-medium">
                  XLM
                </span>
              </div>
              {errors.amount && (
                <p className="text-xs text-red-400 mt-1">{errors.amount.message}</p>
              )}
            </div>

            {/* Estimated receive */}
            <div className="flex justify-between items-center py-3 px-4 rounded-xl bg-white/5 border border-white/10">
              <span className="text-xs text-white/40">You receive</span>
              <span className="text-sm font-semibold text-violet-300 tabular-nums">
                {estimatedStxlm} stXLM
              </span>
            </div>

            {/* Submit */}
            <button
              type="submit"
              disabled={submitting}
              className={[
                "w-full py-3 rounded-xl font-semibold text-sm transition-all duration-200",
                "bg-violet-600 hover:bg-violet-500 text-white",
                "ring-2 ring-violet-500/30 hover:ring-violet-400/60",
                "shadow-[0_0_30px_-5px_rgba(139,92,246,0.5)] hover:shadow-[0_0_40px_-5px_rgba(139,92,246,0.8)]",
                "disabled:opacity-40 disabled:cursor-not-allowed",
              ].join(" ")}
            >
              {submitting ? "Confirming…" : "Deposit"}
            </button>
          </form>

          {/* Success toast */}
          {txHash && (
            <div className="mt-4 p-3 rounded-xl bg-emerald-500/10 border border-emerald-500/30 text-xs text-emerald-400 break-all">
              ✓ Deposited — tx: {txHash}
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
