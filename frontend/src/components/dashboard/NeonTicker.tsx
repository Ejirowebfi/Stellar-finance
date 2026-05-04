interface NeonTickerProps {
  label: string;
  value: string;
  unit?: string;
  color?: "cyan" | "violet" | "emerald";
}

const colorMap = {
  cyan: "text-cyan-400 shadow-cyan-500/50",
  violet: "text-violet-400 shadow-violet-500/50",
  emerald: "text-emerald-400 shadow-emerald-500/50",
};

export function NeonTicker({ label, value, unit, color = "cyan" }: NeonTickerProps) {
  return (
    <div className="flex flex-col gap-1 p-4 rounded-xl bg-white/5 border border-white/10 backdrop-blur-sm">
      <span className="text-xs font-medium uppercase tracking-widest text-white/40">
        {label}
      </span>
      <span
        className={`text-2xl font-bold tabular-nums drop-shadow-lg ${colorMap[color]}`}
        style={{ textShadow: "0 0 20px currentColor" }}
      >
        {value}
        {unit && <span className="text-sm ml-1 opacity-70">{unit}</span>}
      </span>
    </div>
  );
}
