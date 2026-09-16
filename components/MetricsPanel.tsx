"use client";

import { useEffect, useState } from "react";
import { formatBytes, formatUptime, type HostMetrics } from "../lib/types";

const HISTORY_LEN = 40;

function Sparkline({ points, stroke }: { points: number[]; stroke: string }) {
  const w = 120;
  const h = 28;
  if (points.length < 2) {
    return <svg width="100%" height={h} viewBox={`0 0 ${w} ${h}`} className="opacity-20" />;
  }
  const max = Math.max(100, ...points);
  const step = w / (HISTORY_LEN - 1);
  const d = points
    .map((p, i) => `${i === 0 ? "M" : "L"}${(i * step).toFixed(1)},${(h - (p / max) * (h - 4) - 2).toFixed(1)}`)
    .join(" ");
  return (
    <svg width="100%" height={h} viewBox={`0 0 ${w} ${h}`} className="shrink-0">
      <path d={d} fill="none" stroke={stroke} strokeWidth="1.5" strokeLinejoin="round" />
    </svg>
  );
}

function Bar({ pct }: { pct: number }) {
  return (
    <div className="h-1 w-full overflow-hidden rounded-full bg-zinc-200 dark:bg-zinc-800">
      <div
        className="h-full rounded-full bg-accent transition-[width] duration-500"
        style={{ width: `${Math.min(100, Math.max(0, pct))}%` }}
      />
    </div>
  );
}

function MetricsSkeleton() {
  return (
    <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
      <div className="rounded-lg border border-zinc-200 dark:border-zinc-800/80 bg-white dark:bg-[#0b0d10] p-3">
        <div className="flex items-center justify-between">
          <div className="h-2.5 w-12 rounded bg-zinc-200 dark:bg-zinc-800" />
          <div className="h-4 w-12 rounded bg-zinc-200 dark:bg-zinc-800" />
        </div>
        <div className="mt-2 h-7 w-full rounded bg-zinc-100 dark:bg-zinc-900" />
      </div>
      <div className="rounded-lg border border-zinc-200 dark:border-zinc-800/80 bg-white dark:bg-[#0b0d10] p-3">
        <div className="flex items-center justify-between">
          <div className="h-2.5 w-12 rounded bg-zinc-200 dark:bg-zinc-800" />
          <div className="h-4 w-12 rounded bg-zinc-200 dark:bg-zinc-800" />
        </div>
        <div className="mt-2 h-7 w-full rounded bg-zinc-100 dark:bg-zinc-900" />
      </div>
      <div className="col-span-1 sm:col-span-2 rounded-lg border border-zinc-200 dark:border-zinc-800/80 bg-white dark:bg-[#0b0d10] p-3">
        <div className="flex items-center justify-between">
          <div className="h-2.5 w-12 rounded bg-zinc-200 dark:bg-zinc-800" />
          <div className="h-4 w-12 rounded bg-zinc-200 dark:bg-zinc-800" />
        </div>
        <div className="mt-2 h-1 w-full rounded bg-zinc-100 dark:bg-zinc-900" />
      </div>
    </div>
  );
}

export default function MetricsPanel({
  metrics,
}: {
  metrics: HostMetrics | null;
}) {
  const [cpuHist, setCpuHist] = useState<number[]>([]);
  const [memHist, setMemHist] = useState<number[]>([]);

  useEffect(() => {
    if (!metrics) return;
    setCpuHist((h) => [...h.slice(-HISTORY_LEN + 1), metrics.cpuPct]);
    if (metrics.mem) {
      setMemHist((h) => [...h.slice(-HISTORY_LEN + 1), metrics.mem!.pct]);
    }
  }, [metrics?.at]);

  return (
    <section aria-label="Host metrics" className="flex flex-col gap-2.5">
      <div className="flex items-baseline justify-between font-mono">
        <h2 className="text-[10px] font-semibold uppercase tracking-wider text-zinc-500">
          # host telemetry
        </h2>
        {metrics ? (
          <span className="text-[11px] text-zinc-500 dark:text-zinc-400">
            up {formatUptime(metrics.uptimeSec)}
            {metrics.hostname ? ` · ${metrics.hostname}` : ""}
          </span>
        ) : (
          <span className="text-[11px] text-zinc-500 animate-pulse">polling…</span>
        )}
      </div>

      {!metrics ? (
        <MetricsSkeleton />
      ) : (
        <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
          {/* CPU Readout */}
          <div className="animate-fade-up stagger-1 rounded-lg border border-zinc-200 dark:border-zinc-800/90 bg-white dark:bg-[#0b0d10] p-2.5">
            <div className="flex items-baseline justify-between">
              <span className="font-mono text-[10px] uppercase tracking-wider text-zinc-500">
                {metrics.cpus
                  ? `CPU · ${metrics.cpus} ${metrics.cpus === 1 ? "core" : "cores"}`
                  : "CPU"}
              </span>
              <span className="font-mono text-lg font-bold text-zinc-900 dark:text-zinc-100 tabular-nums">
                {metrics.cpuPct.toFixed(1)}%
              </span>
            </div>
            <div className="mt-1">
              <Sparkline points={cpuHist} stroke="#4C73EC" />
            </div>
            {/* Load average sub-grid: compact 1M/5M/15M micro-labels with tooltips, values beneath, never wrapping */}
            <div className="mt-2 grid grid-cols-3 gap-1 border-t border-zinc-100 dark:border-zinc-800/80 pt-1.5 font-mono">
              <div className="flex flex-col">
                <span
                  title="1 minute load average"
                  className="cursor-help text-[9px] uppercase tracking-wider text-zinc-400 dark:text-zinc-500"
                >
                  1M
                </span>
                <span className="text-[11px] font-semibold text-zinc-700 dark:text-zinc-300 tabular-nums">
                  {metrics.load[0].toFixed(2)}
                </span>
              </div>
              <div className="flex flex-col">
                <span
                  title="5 minute load average"
                  className="cursor-help text-[9px] uppercase tracking-wider text-zinc-400 dark:text-zinc-500"
                >
                  5M
                </span>
                <span className="text-[11px] font-semibold text-zinc-700 dark:text-zinc-300 tabular-nums">
                  {metrics.load[1].toFixed(2)}
                </span>
              </div>
              <div className="flex flex-col">
                <span
                  title="15 minute load average"
                  className="cursor-help text-[9px] uppercase tracking-wider text-zinc-400 dark:text-zinc-500"
                >
                  15M
                </span>
                <span className="text-[11px] font-semibold text-zinc-700 dark:text-zinc-300 tabular-nums">
                  {metrics.load[2].toFixed(2)}
                </span>
              </div>
            </div>
          </div>

          {/* Memory Readout */}
          <div className="animate-fade-up stagger-2 rounded-lg border border-zinc-200 dark:border-zinc-800/90 bg-white dark:bg-[#0b0d10] p-2.5">
            <div className="flex items-baseline justify-between">
              <span className="font-mono text-[10px] uppercase tracking-wider text-zinc-500">
                MEM
              </span>
              <span className="font-mono text-lg font-bold text-zinc-900 dark:text-zinc-100 tabular-nums">
                {metrics.mem ? `${metrics.mem.pct.toFixed(1)}%` : "—"}
              </span>
            </div>
            <div className="mt-1">
              <Sparkline points={memHist} stroke="#4C73EC" />
            </div>
            <div className="mt-2 border-t border-zinc-100 dark:border-zinc-800/80 pt-1.5">
              <p className="truncate font-mono text-[10px] text-zinc-500 dark:text-zinc-400">
                {metrics.mem
                  ? `${formatBytes(metrics.mem.used)} / ${formatBytes(metrics.mem.total)}`
                  : "waiting…"}
              </p>
            </div>
          </div>

          {/* Disk Readout */}
          <div className="animate-fade-up stagger-3 col-span-1 sm:col-span-2 rounded-lg border border-zinc-200 dark:border-zinc-800/90 bg-white dark:bg-[#0b0d10] p-2.5">
            <div className="flex items-baseline justify-between">
              <span className="font-mono text-[10px] uppercase tracking-wider text-zinc-500">
                DISK /
              </span>
              <span className="font-mono text-lg font-bold text-zinc-900 dark:text-zinc-100 tabular-nums">
                {metrics.disk ? `${metrics.disk.pct.toFixed(1)}%` : "—"}
              </span>
            </div>
            <div className="mt-1.5">
              <Bar pct={metrics.disk?.pct ?? 0} />
            </div>
            <p className="mt-1.5 truncate font-mono text-[10px] text-zinc-500 dark:text-zinc-400">
              {metrics.disk
                ? `${formatBytes(metrics.disk.used)} used · ${formatBytes(metrics.disk.available)} free of ${formatBytes(metrics.disk.total)}`
                : "—"}
            </p>
          </div>
        </div>
      )}
    </section>
  );
}
