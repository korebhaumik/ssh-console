"use client";

import { useEffect, useState } from "react";
import type { SshSocket } from "../lib/ssh-socket";
import { formatBytes, formatUptime, type HostMetrics } from "../lib/types";

const HISTORY_LEN = 40;
const POLL_MS = 3000;

function Sparkline({ points, stroke }: { points: number[]; stroke: string }) {
  const w = 120;
  const h = 32;
  if (points.length < 2) {
    return <svg width="100%" height={h} viewBox={`0 0 ${w} ${h}`} className="opacity-30" />;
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
    <div className="h-1.5 w-full overflow-hidden rounded-full bg-zinc-200 dark:bg-zinc-800">
      <div
        className="h-full rounded-full bg-accent transition-[width] duration-500"
        style={{ width: `${Math.min(100, Math.max(0, pct))}%` }}
      />
    </div>
  );
}

function MetricsSkeleton() {
  return (
    <div className="grid grid-cols-1 gap-2.5 sm:grid-cols-2 sm:gap-3">
      {/* CPU Skeleton */}
      <div className="animate-pulse rounded-lg border border-zinc-200 bg-white p-3 dark:border-zinc-800 dark:bg-zinc-900">
        <div className="flex items-center justify-between">
          <div className="h-3.5 w-16 rounded bg-zinc-200 dark:bg-zinc-800" />
          <div className="h-4 w-10 rounded bg-zinc-200 dark:bg-zinc-800" />
        </div>
        <div className="mt-2.5 h-8 w-full rounded bg-zinc-100 dark:bg-zinc-800/40" />
        <div className="mt-2.5 grid grid-cols-3 gap-1">
          <div className="h-6 rounded bg-zinc-100 dark:bg-zinc-800/60" />
          <div className="h-6 rounded bg-zinc-100 dark:bg-zinc-800/60" />
          <div className="h-6 rounded bg-zinc-100 dark:bg-zinc-800/60" />
        </div>
      </div>

      {/* Memory Skeleton */}
      <div className="animate-pulse rounded-lg border border-zinc-200 bg-white p-3 dark:border-zinc-800 dark:bg-zinc-900">
        <div className="flex items-center justify-between">
          <div className="h-3.5 w-14 rounded bg-zinc-200 dark:bg-zinc-800" />
          <div className="h-4 w-10 rounded bg-zinc-200 dark:bg-zinc-800" />
        </div>
        <div className="mt-2.5 h-8 w-full rounded bg-zinc-100 dark:bg-zinc-800/40" />
        <div className="mt-3.5 h-3.5 w-24 rounded bg-zinc-100 dark:bg-zinc-800/60" />
      </div>

      {/* Disk Skeleton */}
      <div className="col-span-1 animate-pulse rounded-lg border border-zinc-200 bg-white p-3 sm:col-span-2 dark:border-zinc-800 dark:bg-zinc-900">
        <div className="flex items-center justify-between">
          <div className="h-3.5 w-12 rounded bg-zinc-200 dark:bg-zinc-800" />
          <div className="h-4 w-10 rounded bg-zinc-200 dark:bg-zinc-800" />
        </div>
        <div className="mt-3 h-1.5 w-full rounded-full bg-zinc-200 dark:bg-zinc-800" />
        <div className="mt-2.5 h-3.5 w-44 rounded bg-zinc-100 dark:bg-zinc-800/60" />
      </div>
    </div>
  );
}

export default function MetricsPanel({ socket }: { socket: SshSocket }) {
  const [metrics, setMetrics] = useState<HostMetrics | null>(null);
  const [cpuHist, setCpuHist] = useState<number[]>([]);
  const [memHist, setMemHist] = useState<number[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [failCount, setFailCount] = useState<number>(0);

  useEffect(() => {
    let alive = true;
    const tick = async () => {
      try {
        const m = await socket.getMetrics();
        if (!alive) return;
        setMetrics(m);
        setError(null);
        setFailCount(0);
        setCpuHist((h) => [...h.slice(-HISTORY_LEN + 1), m.cpuPct]);
        if (m.mem) setMemHist((h) => [...h.slice(-HISTORY_LEN + 1), m.mem!.pct]);
      } catch (e) {
        if (!alive) return;
        setFailCount((c) => c + 1);
        setError(e instanceof Error ? e.message : "Metrics unavailable.");
      }
    };
    tick();
    const t = setInterval(tick, POLL_MS);
    return () => {
      alive = false;
      clearInterval(t);
    };
  }, [socket]);

  return (
    <section aria-label="Host metrics" className="flex flex-col gap-3">
      <div className="flex items-baseline justify-between">
        <h2 className="text-xs font-semibold tracking-wide text-zinc-500 uppercase dark:text-zinc-400">
          Host
        </h2>
        {metrics ? (
          <span className="font-mono text-xs text-zinc-500 dark:text-zinc-400">
            up {formatUptime(metrics.uptimeSec)}
            {metrics.hostname ? ` · ${metrics.hostname}` : ""}
          </span>
        ) : (
          <div className="h-3 w-16 animate-pulse rounded bg-zinc-200 dark:bg-zinc-800" />
        )}
      </div>

      {error && !metrics && failCount >= 3 ? (
        <div className="rounded-md border border-red-300 bg-red-50 p-3 text-xs text-red-700 dark:border-red-900 dark:bg-red-950/40 dark:text-red-300">
          <p>{error}</p>
        </div>
      ) : !metrics ? (
        <MetricsSkeleton />
      ) : (
        <div className="grid grid-cols-1 gap-2.5 sm:grid-cols-2 sm:gap-3">
          <div className="rounded-lg border border-zinc-200 bg-white p-3 dark:border-zinc-800 dark:bg-zinc-900">
            <div className="flex items-baseline justify-between">
              <span className="text-xs text-zinc-500 dark:text-zinc-400">
                {metrics.cpus ? `CPU · ${metrics.cpus} core${metrics.cpus === 1 ? "" : "s"}` : "CPU"}
              </span>
              <span className="font-mono text-sm font-semibold text-zinc-900 dark:text-zinc-100">
                {metrics.cpuPct.toFixed(1)}%
              </span>
            </div>
            <div className="mt-1">
              <Sparkline points={cpuHist} stroke="#4C73EC" />
            </div>
            <div className="mt-1 grid grid-cols-3 gap-1 font-mono">
              {[["1m", metrics.load[0]], ["5m", metrics.load[1]], ["15m", metrics.load[2]]].map(
                ([label, value]) => (
                  <div key={label as string} className="flex flex-col">
                    <span className="text-[10px] text-zinc-400 dark:text-zinc-500">{label} load</span>
                    <span className="text-[11px] text-zinc-600 dark:text-zinc-300">
                      {(value as number).toFixed(2)}
                    </span>
                  </div>
                )
              )}
            </div>
          </div>

          <div className="rounded-lg border border-zinc-200 bg-white p-3 dark:border-zinc-800 dark:bg-zinc-900">
            <div className="flex items-baseline justify-between">
              <span className="text-xs text-zinc-500 dark:text-zinc-400">Memory</span>
              <span className="font-mono text-sm font-semibold text-zinc-900 dark:text-zinc-100">
                {metrics.mem ? `${metrics.mem.pct.toFixed(1)}%` : "—"}
              </span>
            </div>
            <div className="mt-1">
              <Sparkline points={memHist} stroke="#4C73EC" />
            </div>
            <p className="mt-1 font-mono text-[11px] text-zinc-400 dark:text-zinc-500">
              {metrics.mem
                ? `${formatBytes(metrics.mem.used)} / ${formatBytes(metrics.mem.total)}`
                : "waiting…"}
            </p>
          </div>

          <div className="col-span-2 rounded-lg border border-zinc-200 bg-white p-3 dark:border-zinc-800 dark:bg-zinc-900">
            <div className="flex items-baseline justify-between">
              <span className="text-xs text-zinc-500 dark:text-zinc-400">Disk /</span>
              <span className="font-mono text-sm font-semibold text-zinc-900 dark:text-zinc-100">
                {metrics.disk ? `${metrics.disk.pct.toFixed(1)}%` : "—"}
              </span>
            </div>
            <div className="mt-2">
              <Bar pct={metrics.disk?.pct ?? 0} />
            </div>
            <p className="mt-1.5 font-mono text-[11px] text-zinc-400 dark:text-zinc-500">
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
