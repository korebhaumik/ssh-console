"use client";

import { useCallback, useEffect, useMemo, useState } from "react";
import type { SshSocket } from "../lib/ssh-socket";
import type { ContainerInfo, DockerResult } from "../lib/types";
import LogViewer from "./LogViewer";

interface MountInfo {
  Type?: string;
  Source?: string;
  Destination?: string;
  RW?: boolean;
}

interface NetworkInfo {
  IPAddress?: string;
  Gateway?: string;
  MacAddress?: string;
}

interface DockerInspectData {
  Id?: string;
  Created?: string;
  Image?: string;
  Config?: {
    Image?: string;
    Cmd?: string[] | string;
    Entrypoint?: string[] | string;
    Env?: string[];
  };
  Mounts?: MountInfo[];
  NetworkSettings?: {
    Networks?: Record<string, NetworkInfo>;
  };
}

interface DockerTabProps {
  socket: SshSocket;
  onExec: (c: ContainerInfo) => void;
  result: DockerResult | null;
  onRefresh?: () => void | Promise<void>;
}

function parseCpuPercent(cpuPctStr?: string): number {
  if (!cpuPctStr) return 0;
  const num = parseFloat(cpuPctStr.replace("%", ""));
  return isNaN(num) ? 0 : num;
}

function getCpuColor(cpuVal: number): { bg: string; text: string; bar: string } {
  if (cpuVal >= 80) {
    return {
      bg: "bg-rose-500/10 border-rose-500/20",
      text: "text-rose-600 dark:text-rose-400",
      bar: "bg-rose-500",
    };
  }
  if (cpuVal >= 50) {
    return {
      bg: "bg-amber-500/10 border-amber-500/20",
      text: "text-amber-600 dark:text-amber-400",
      bar: "bg-amber-500",
    };
  }
  return {
    bg: "bg-emerald-500/10 border-emerald-500/20",
    text: "text-emerald-600 dark:text-emerald-400",
    bar: "bg-emerald-500",
  };
}

function getImageCategory(imageName: string): { label: string; color: string; icon: string } {
  const img = (imageName || "").toLowerCase();
  if (
    img.includes("nginx") ||
    img.includes("caddy") ||
    img.includes("apache") ||
    img.includes("traefik") ||
    img.includes("envoy") ||
    img.includes("haproxy")
  ) {
    return {
      label: "Web / Proxy",
      color: "text-emerald-600 dark:text-emerald-400 bg-emerald-500/10 border-emerald-500/20",
      icon: "globe",
    };
  }
  if (
    img.includes("postgres") ||
    img.includes("psql") ||
    img.includes("mysql") ||
    img.includes("mariadb") ||
    img.includes("mongo") ||
    img.includes("redis") ||
    img.includes("cockroach") ||
    img.includes("cassandra") ||
    img.includes("clickhouse") ||
    img.includes("memcached")
  ) {
    return {
      label: "Database",
      color: "text-sky-600 dark:text-sky-400 bg-sky-500/10 border-sky-500/20",
      icon: "database",
    };
  }
  if (
    img.includes("node") ||
    img.includes("next") ||
    img.includes("react") ||
    img.includes("vue") ||
    img.includes("bun") ||
    img.includes("deno") ||
    img.includes("express")
  ) {
    return {
      label: "Node / Web",
      color: "text-amber-600 dark:text-amber-400 bg-amber-500/10 border-amber-500/20",
      icon: "code",
    };
  }
  if (img.includes("python") || img.includes("django") || img.includes("flask") || img.includes("fastapi")) {
    return {
      label: "Python",
      color: "text-blue-600 dark:text-blue-400 bg-blue-500/10 border-blue-500/20",
      icon: "code",
    };
  }
  if (img.includes("golang") || img.includes("go")) {
    return {
      label: "Go",
      color: "text-cyan-600 dark:text-cyan-400 bg-cyan-500/10 border-cyan-500/20",
      icon: "code",
    };
  }
  if (img.includes("rust")) {
    return {
      label: "Rust",
      color: "text-orange-600 dark:text-orange-400 bg-orange-500/10 border-orange-500/20",
      icon: "code",
    };
  }
  if (
    img.includes("alpine") ||
    img.includes("ubuntu") ||
    img.includes("debian") ||
    img.includes("centos") ||
    img.includes("arch")
  ) {
    return {
      label: "OS Base",
      color: "text-purple-600 dark:text-purple-400 bg-purple-500/10 border-purple-500/20",
      icon: "server",
    };
  }
  if (img.includes("rabbitmq") || img.includes("kafka") || img.includes("nats")) {
    return {
      label: "Message Queue",
      color: "text-rose-600 dark:text-rose-400 bg-rose-500/10 border-rose-500/20",
      icon: "zap",
    };
  }
  return {
    label: "Container",
    color: "text-zinc-600 dark:text-zinc-400 bg-zinc-100 dark:bg-zinc-500/10 border-zinc-200 dark:border-zinc-500/20",
    icon: "box",
  };
}

// Formats ports list into clean array of tokens
function parsePortTokens(portsStr?: string): string[] {
  if (!portsStr) return [];
  return portsStr
    .split(",")
    .map((p) => p.trim())
    .filter(Boolean)
    .map((p) => {
      // Clean up common 0.0.0.0:8080->80/tcp into 8080:80
      const match = p.match(/(?:0\.0\.0\.0|::|\[::\]):(\d+)->(\d+)/);
      if (match) {
        return `${match[1]}→${match[2]}`;
      }
      return p.replace(/\/tcp|\/udp/g, "");
    });
}

export default function DockerTab({
  socket,
  onExec,
  result,
  onRefresh,
}: DockerTabProps) {
  const [containers, setContainers] = useState<ContainerInfo[] | null>(null);
  const [unavailable, setUnavailable] = useState<string | null>(null);
  const [refreshing, setRefreshing] = useState(false);
  const [searchQuery, setSearchQuery] = useState("");
  const [statusFilter, setStatusFilter] = useState<"all" | "running" | "exited">("all");
  const [sortBy, setSortBy] = useState<"status" | "cpu" | "name" | "image">("status");
  const [viewMode, setViewMode] = useState<"grid" | "table">("grid");

  // Container quick actions state
  const [actionLoading, setActionLoading] = useState<Record<string, "restarting" | "stopping" | null>>({});
  const [actionNotice, setActionNotice] = useState<{ id: string; text: string; isError?: boolean } | null>(null);

  // Selected container for modal (Logs & Details)
  const [selectedContainer, setSelectedContainer] = useState<ContainerInfo | null>(null);
  const [modalTab, setModalTab] = useState<"logs" | "inspect">("logs");
  const [inspectLoading, setInspectLoading] = useState(false);
  const [inspectData, setInspectData] = useState<DockerInspectData | null>(null);
  const [inspectEnvFilter, setInspectEnvFilter] = useState("");
  const [copiedId, setCopiedId] = useState<string | null>(null);

  const handleRefresh = async () => {
    if (!onRefresh) return;
    setRefreshing(true);
    try {
      await onRefresh();
    } finally {
      setRefreshing(false);
    }
  };

  useEffect(() => {
    if (!result) {
      setContainers(null);
      setUnavailable(null);
      return;
    }
    if (result.available) {
      setContainers(result.containers);
      setSelectedContainer((prev) => {
        if (!prev) return null;
        const updated = result.containers.find(
          (c) => c.id === prev.id || c.shortId === prev.shortId
        );
        return updated || prev;
      });
      setUnavailable(null);
    } else {
      setContainers(null);
      setUnavailable(result.error);
    }
  }, [result]);

  const loadInspect = useCallback(
    async (containerId: string) => {
      setInspectLoading(true);
      try {
        const res = await socket.exec(`docker inspect ${containerId}`);
        if (res.exitCode === 0 && res.output.trim()) {
          try {
            const raw = JSON.parse(res.output.trim());
            const first = Array.isArray(raw) ? raw[0] : raw;
            setInspectData(first);
          } catch {
            setInspectData(null);
          }
        }
      } catch {
        setInspectData(null);
      } finally {
        setInspectLoading(false);
      }
    },
    [socket]
  );

  // Keyboard shortcut Esc to close modal
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape" && selectedContainer) {
        setSelectedContainer(null);
      }
    };
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [selectedContainer]);

  const handleContainerAction = async (
    c: ContainerInfo,
    action: "restart" | "stop",
    e: React.MouseEvent
  ) => {
    e.stopPropagation();
    setActionLoading((prev) => ({
      ...prev,
      [c.id]: action === "restart" ? "restarting" : "stopping",
    }));
    try {
      const res = await socket.exec(`docker ${action} ${c.id}`);
      if (res.exitCode === 0) {
        setActionNotice({
          id: c.id,
          text: `Container ${action === "restart" ? "restarted" : "stopped"} successfully.`,
        });
        await onRefresh?.();
      } else {
        setActionNotice({
          id: c.id,
          text: res.stderr || `Failed to ${action} container.`,
          isError: true,
        });
      }
    } catch (err) {
      setActionNotice({
        id: c.id,
        text: err instanceof Error ? err.message : `Failed to ${action}.`,
        isError: true,
      });
    } finally {
      setActionLoading((prev) => ({ ...prev, [c.id]: null }));
      setTimeout(() => setActionNotice(null), 3500);
    }
  };

  // Filtered & Sorted containers
  const filteredAndSorted = useMemo(() => {
    if (!containers) return [];
    let list = containers.filter((c) => {
      const isRunning =
        c.state === "running" || c.status.toLowerCase().startsWith("up");
      if (statusFilter === "running" && !isRunning) return false;
      if (statusFilter === "exited" && isRunning) return false;

      if (searchQuery.trim()) {
        const q = searchQuery.toLowerCase();
        const matchName = c.name.toLowerCase().includes(q);
        const matchId =
          c.id.toLowerCase().includes(q) || c.shortId.toLowerCase().includes(q);
        const matchImage = c.image.toLowerCase().includes(q);
        const matchPort = c.ports.toLowerCase().includes(q);
        if (!matchName && !matchId && !matchImage && !matchPort) return false;
      }
      return true;
    });

    return list.sort((a, b) => {
      if (sortBy === "cpu") {
        return parseCpuPercent(b.cpuPct) - parseCpuPercent(a.cpuPct);
      }
      if (sortBy === "name") {
        return (a.name || a.shortId).localeCompare(b.name || b.shortId);
      }
      if (sortBy === "image") {
        return a.image.localeCompare(b.image);
      }
      // default: status (running first)
      const aRunning =
        a.state === "running" || a.status.toLowerCase().startsWith("up");
      const bRunning =
        b.state === "running" || b.status.toLowerCase().startsWith("up");
      if (aRunning && !bRunning) return -1;
      if (!aRunning && bRunning) return 1;
      return (a.name || a.shortId).localeCompare(b.name || b.shortId);
    });
  }, [containers, statusFilter, searchQuery, sortBy]);

  // Aggregate stats
  const stats = useMemo(() => {
    if (!containers) {
      return {
        running: 0,
        exited: 0,
        total: 0,
        cpuTotal: 0,
        imagesCount: 0,
        portsCount: 0,
      };
    }
    const running = containers.filter(
      (c) => c.state === "running" || c.status.toLowerCase().startsWith("up")
    ).length;
    const exited = containers.length - running;
    let cpuTotal = 0;
    const uniqueImages = new Set<string>();
    let totalPorts = 0;

    for (const c of containers) {
      if (c.cpuPct) {
        const val = parseCpuPercent(c.cpuPct);
        cpuTotal += val;
      }
      if (c.image) uniqueImages.add(c.image);
      if (c.ports) {
        totalPorts += parsePortTokens(c.ports).length;
      }
    }

    return {
      running,
      exited,
      total: containers.length,
      cpuTotal: Math.round(cpuTotal * 10) / 10,
      imagesCount: uniqueImages.size,
      portsCount: totalPorts,
    };
  }, [containers]);

  const copyToClipboard = (text: string, id: string, e: React.MouseEvent) => {
    e.stopPropagation();
    navigator.clipboard.writeText(text);
    setCopiedId(id);
    setTimeout(() => setCopiedId(null), 1500);
  };

  return (
    <div className="flex h-full flex-1 flex-col overflow-hidden bg-zinc-50 dark:bg-[#090b10] text-zinc-900 dark:text-zinc-100">
      {/* Action Notification Toast */}
      {actionNotice && (
        <div className="fixed top-4 right-6 z-50 flex items-center gap-2 rounded-lg border border-zinc-200 dark:border-zinc-700 bg-white dark:bg-zinc-900 px-3.5 py-2 font-mono text-xs text-zinc-800 dark:text-zinc-200">
          <span
            className={`h-2 w-2 rounded-full ${
              actionNotice.isError ? "bg-rose-500" : "bg-emerald-400"
            }`}
          />
          <span>{actionNotice.text}</span>
          <button
            onClick={() => setActionNotice(null)}
            className="ml-2 rounded p-0.5 text-zinc-400 dark:text-zinc-500 hover:bg-zinc-100 dark:hover:bg-zinc-800"
          >
            ✕
          </button>
        </div>
      )}

      {/* Top Banner / Stats Header */}
      <div className="shrink-0 border-b border-zinc-200 dark:border-zinc-800 bg-white dark:bg-[#0b0d10] px-3 sm:px-6 py-3 sm:py-4">
        <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3 sm:gap-4">
          <div className="flex items-center gap-3">
            <span className="flex h-8 w-8 sm:h-9 sm:w-9 shrink-0 items-center justify-center rounded-lg bg-accent/15 border border-accent/30 text-accent">
              <svg
                width="18"
                height="18"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                strokeWidth="2"
                strokeLinecap="round"
                strokeLinejoin="round"
                aria-hidden
              >
                <path d="M21 8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16Z" />
                <path d="m3.3 7 8.7 5 8.7-5" />
                <path d="M12 22V12" />
              </svg>
            </span>
            <div>
              <div className="flex items-center gap-2">
                <h1 className="text-sm sm:text-base font-semibold tracking-tight text-zinc-900 dark:text-white">
                  Docker Containers
                </h1>
                {containers && (
                  <span className="rounded-full bg-zinc-100 dark:bg-zinc-800/80 px-2 py-0.5 font-mono text-[10px] text-zinc-600 dark:text-zinc-400 border border-zinc-200 dark:border-zinc-700/60">
                    {containers.length} active
                  </span>
                )}
              </div>
              <p className="text-[11px] sm:text-xs text-zinc-500 dark:text-zinc-400">
                Live container monitoring, resource telemetry & logs
              </p>
            </div>
          </div>

          {/* Aggregate Stat Cards */}
          <div className="flex flex-wrap items-center gap-2 sm:gap-2.5">
            {/* Running / Exited Card */}
            <div className="flex items-center gap-2.5 rounded-lg border border-zinc-200 dark:border-zinc-800 bg-zinc-50 dark:bg-zinc-900/60 px-3 py-1.5 sm:px-3.5 sm:py-2">
              <div className="flex flex-col">
                <span className="text-[9px] sm:text-[10px] font-semibold tracking-wider text-zinc-500 dark:text-zinc-400 uppercase">
                  Containers
                </span>
                <div className="flex items-center gap-1.5 font-mono">
                  <span className="text-xs sm:text-sm font-bold text-emerald-600 dark:text-emerald-400">
                    {stats.running}
                  </span>
                  <span className="text-xs text-zinc-500">running</span>
                  {stats.exited > 0 && (
                    <>
                      <span className="text-zinc-300 dark:text-zinc-600">·</span>
                      <span className="text-xs text-zinc-600 dark:text-zinc-400 font-semibold">
                        {stats.exited}
                      </span>
                      <span className="text-[11px] text-zinc-500">stopped</span>
                    </>
                  )}
                </div>
              </div>
            </div>

            {/* Total CPU Card */}
            <div className="flex items-center gap-3 rounded-lg border border-zinc-200 dark:border-zinc-800 bg-zinc-50 dark:bg-zinc-900/60 px-3.5 py-2">
              <div className="flex flex-col min-w-[90px]">
                <span className="text-[10px] font-semibold tracking-wider text-zinc-500 dark:text-zinc-400 uppercase">
                  Cluster CPU
                </span>
                <div className="flex items-center justify-between gap-2">
                  <span className="font-mono text-sm font-bold text-zinc-900 dark:text-zinc-100">
                    {stats.cpuTotal}%
                  </span>
                  <div className="h-1.5 w-12 overflow-hidden rounded-full bg-zinc-200 dark:bg-zinc-800">
                    <div
                      className={`h-full rounded-full transition-all duration-500 ${
                        stats.cpuTotal > 80
                          ? "bg-rose-500"
                          : stats.cpuTotal > 50
                          ? "bg-amber-500"
                          : "bg-accent"
                      }`}
                      style={{ width: `${Math.min(100, stats.cpuTotal)}%` }}
                    />
                  </div>
                </div>
              </div>
            </div>

            {/* Images & Ports Card */}
            <div className="hidden sm:flex items-center gap-3 rounded-lg border border-zinc-200 dark:border-zinc-800 bg-zinc-50 dark:bg-zinc-900/60 px-3.5 py-2">
              <div className="flex flex-col">
                <span className="text-[10px] font-semibold tracking-wider text-zinc-500 dark:text-zinc-400 uppercase">
                  Images & Ports
                </span>
                <div className="flex items-center gap-2 font-mono text-xs text-zinc-600 dark:text-zinc-300">
                  <span>{stats.imagesCount} images</span>
                  <span className="text-zinc-300 dark:text-zinc-600">·</span>
                  <span>{stats.portsCount} ports</span>
                </div>
              </div>
            </div>

            {/* Refresh Button */}
            <button
              onClick={handleRefresh}
              disabled={refreshing}
              className="flex items-center gap-1.5 rounded-xl border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-zinc-900/80 px-3 py-2 text-xs font-medium text-zinc-700 dark:text-zinc-300 transition-colors hover:bg-zinc-100 dark:hover:bg-zinc-800 disabled:opacity-50"
              title="Refresh container stats now"
            >
              <svg
                width="13"
                height="13"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                strokeWidth="2"
                strokeLinecap="round"
                strokeLinejoin="round"
                className={refreshing ? "animate-spin text-accent" : "text-zinc-400 dark:text-zinc-500"}
              >
                <path d="M21 12a9 9 0 0 0-9-9 9.75 9.75 0 0 0-6.74 2.74L3 8" />
                <path d="M3 3v5h5" />
                <path d="M3 12a9 9 0 0 0 9 9 9.75 9.75 0 0 0 6.74-2.74L21 16" />
                <path d="M16 16h5v5" />
              </svg>
              <span>Refresh</span>
            </button>
          </div>
        </div>

        {/* Toolbar: Search, Filters, Sort & View Mode */}
        <div className="mt-3 sm:mt-4 flex flex-col md:flex-row items-stretch md:items-center justify-between gap-2.5 sm:gap-3 pt-2.5 sm:pt-3 border-t border-zinc-200 dark:border-zinc-800/70">
          <div className="flex w-full md:w-auto flex-1 items-center gap-2 max-w-full md:max-w-md">
            <div className="relative flex-1">
              <svg
                width="14"
                height="14"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                strokeWidth="2"
                strokeLinecap="round"
                strokeLinejoin="round"
                className="absolute left-3 top-1/2 -translate-y-1/2 text-zinc-400 dark:text-zinc-500"
              >
                <circle cx="11" cy="11" r="8" />
                <path d="m21 21-4.3-4.3" />
              </svg>
              <input
                type="text"
                placeholder="Search containers, IDs, images, ports…"
                value={searchQuery}
                onChange={(e) => setSearchQuery(e.target.value)}
                className="w-full rounded-xl border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-zinc-950/80 py-1.5 pl-9 pr-8 text-xs text-zinc-900 dark:text-zinc-100 placeholder-zinc-400 dark:placeholder-zinc-500 outline-none transition-colors focus:border-accent"
              />
              {searchQuery && (
                <button
                  onClick={() => setSearchQuery("")}
                  className="absolute right-2.5 top-1/2 -translate-y-1/2 rounded p-0.5 text-xs text-zinc-400 dark:text-zinc-500 hover:bg-zinc-100 dark:hover:bg-zinc-800"
                >
                  ✕
                </button>
              )}
            </div>
          </div>

          <div className="flex flex-wrap items-center justify-between sm:justify-start gap-2 sm:gap-2.5">
            {/* Status Filter Pills */}
            <div className="flex items-center rounded-xl border border-zinc-200 dark:border-zinc-800 bg-zinc-100 dark:bg-zinc-950/60 p-0.5 text-xs">
              <button
                onClick={() => setStatusFilter("all")}
                className={`rounded-lg px-2.5 py-1 text-xs font-medium transition-colors ${
                  statusFilter === "all"
                    ? "bg-white dark:bg-zinc-800 text-zinc-900 dark:text-white font-semibold"
                    : "text-zinc-500 dark:text-zinc-400 hover:bg-zinc-200/60 dark:hover:bg-zinc-800/60"
                }`}
              >
                All ({containers?.length ?? 0})
              </button>
              <button
                onClick={() => setStatusFilter("running")}
                className={`flex items-center gap-1.5 rounded-lg px-2.5 py-1 text-xs font-medium transition-colors ${
                  statusFilter === "running"
                    ? "bg-white dark:bg-zinc-800 text-emerald-600 dark:text-emerald-400 font-semibold"
                    : "text-zinc-500 dark:text-zinc-400 hover:bg-zinc-200/60 dark:hover:bg-zinc-800/60"
                }`}
              >
                <span className="h-1.5 w-1.5 rounded-full bg-emerald-400 animate-pulse" />
                Running ({stats.running})
              </button>
              {stats.exited > 0 && (
                <button
                  onClick={() => setStatusFilter("exited")}
                  className={`rounded-lg px-2.5 py-1 text-xs font-medium transition-colors ${
                    statusFilter === "exited"
                      ? "bg-white dark:bg-zinc-800 text-zinc-900 dark:text-white font-semibold"
                      : "text-zinc-500 dark:text-zinc-400 hover:bg-zinc-200/60 dark:hover:bg-zinc-800/60"
                  }`}
                >
                  Exited ({stats.exited})
                </button>
              )}
            </div>

            {/* Sort Selector */}
            <div className="flex items-center gap-1.5 text-xs text-zinc-500 dark:text-zinc-400">
              <span className="hidden sm:inline text-[11px]">Sort:</span>
              <select
                value={sortBy}
                onChange={(e) => setSortBy(e.target.value as any)}
                className="rounded-xl border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-zinc-950/80 px-2 py-1 text-xs text-zinc-800 dark:text-zinc-200 outline-none focus:border-accent"
              >
                <option value="status">Status (Running First)</option>
                <option value="cpu">CPU Usage (Highest)</option>
                <option value="name">Name (A–Z)</option>
                <option value="image">Image Name</option>
              </select>
            </div>

            {/* View Mode Toggle */}
            <div className="flex items-center rounded-xl border border-zinc-200 dark:border-zinc-800 bg-zinc-100 dark:bg-zinc-950/60 p-0.5">
              <button
                onClick={() => setViewMode("grid")}
                className={`rounded-lg p-1.5 transition-colors ${
                  viewMode === "grid"
                    ? "bg-white dark:bg-zinc-800 text-zinc-900 dark:text-white"
                    : "text-zinc-400 dark:text-zinc-500 hover:bg-zinc-200/60 dark:hover:bg-zinc-800/60"
                }`}
                title="Grid Card View"
                aria-label="Grid Card View"
              >
                <svg
                  width="14"
                  height="14"
                  viewBox="0 0 24 24"
                  fill="none"
                  stroke="currentColor"
                  strokeWidth="2"
                  strokeLinecap="round"
                  strokeLinejoin="round"
                >
                  <rect width="7" height="7" x="3" y="3" rx="1" />
                  <rect width="7" height="7" x="14" y="3" rx="1" />
                  <rect width="7" height="7" x="14" y="14" rx="1" />
                  <rect width="7" height="7" x="3" y="14" rx="1" />
                </svg>
              </button>
              <button
                onClick={() => setViewMode("table")}
                className={`rounded-lg p-1.5 transition-colors ${
                  viewMode === "table"
                    ? "bg-white dark:bg-zinc-800 text-zinc-900 dark:text-white"
                    : "text-zinc-400 dark:text-zinc-500 hover:bg-zinc-200/60 dark:hover:bg-zinc-800/60"
                }`}
                title="Table View"
                aria-label="Table View"
              >
                <svg
                  width="14"
                  height="14"
                  viewBox="0 0 24 24"
                  fill="none"
                  stroke="currentColor"
                  strokeWidth="2"
                  strokeLinecap="round"
                  strokeLinejoin="round"
                >
                  <line x1="3" x2="21" y1="6" y2="6" />
                  <line x1="3" x2="21" y1="12" y2="12" />
                  <line x1="3" x2="21" y1="18" y2="18" />
                </svg>
              </button>
            </div>
          </div>
        </div>
      </div>

      {/* Main Containers Body */}
      <div className="flex-1 overflow-y-auto p-3 sm:p-6">
        {unavailable ? (
          <div className="flex flex-col items-center justify-center rounded-2xl border border-dashed border-zinc-300 dark:border-zinc-800 bg-white dark:bg-[#0d1017] p-12 text-center">
            <span className="flex h-14 w-14 items-center justify-center rounded-2xl bg-amber-500/10 border border-amber-500/20 text-amber-400">
              <svg
                width="28"
                height="28"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                strokeWidth="2"
                strokeLinecap="round"
                strokeLinejoin="round"
              >
                <circle cx="12" cy="12" r="10" />
                <line x1="12" y1="8" x2="12" y2="12" />
                <line x1="12" y1="16" x2="12.01" y2="16" />
              </svg>
            </span>
            <h3 className="mt-4 text-base font-semibold text-zinc-900 dark:text-zinc-100">
              Docker Engine Unavailable
            </h3>
            <p className="mt-1.5 max-w-md text-xs text-zinc-500 dark:text-zinc-400 leading-relaxed">
              {unavailable}
            </p>
            <button
              onClick={handleRefresh}
              className="mt-5 rounded-xl bg-accent px-4 py-2 text-xs font-semibold text-white transition-opacity hover:opacity-90"
            >
              Retry Connection
            </button>
          </div>
        ) : !containers ? (
          /* Skeleton Loader */
          <div className="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-3">
            {[0, 1, 2, 3, 4, 5].map((i) => (
              <div
                key={i}
                className="h-52 animate-pulse rounded-2xl border border-zinc-200 dark:border-zinc-800/80 bg-white dark:bg-[#0d1017] p-5"
              >
                <div className="flex items-center justify-between">
                  <div className="h-4 w-32 rounded bg-zinc-200 dark:bg-zinc-800" />
                  <div className="h-4 w-16 rounded-full bg-zinc-200 dark:bg-zinc-800" />
                </div>
                <div className="mt-3 h-3 w-48 rounded bg-zinc-100 dark:bg-zinc-800/60" />
                <div className="mt-5 grid grid-cols-2 gap-2 rounded-xl bg-zinc-50 dark:bg-zinc-900/60 p-3">
                  <div className="h-6 rounded bg-zinc-100 dark:bg-zinc-800/40" />
                  <div className="h-6 rounded bg-zinc-100 dark:bg-zinc-800/40" />
                </div>
                <div className="mt-5 flex items-center justify-between border-t border-zinc-100 dark:border-zinc-800/60 pt-3">
                  <div className="h-3 w-20 rounded bg-zinc-100 dark:bg-zinc-800/40" />
                  <div className="flex gap-2">
                    <div className="h-6 w-14 rounded-lg bg-zinc-200 dark:bg-zinc-800" />
                    <div className="h-6 w-14 rounded-lg bg-zinc-200 dark:bg-zinc-800" />
                  </div>
                </div>
              </div>
            ))}
          </div>
        ) : filteredAndSorted.length === 0 ? (
          /* Empty Filter State */
          <div className="flex flex-col items-center justify-center rounded-2xl border border-dashed border-zinc-300 dark:border-zinc-800 bg-white dark:bg-[#0d1017] p-12 text-center">
            <span className="flex h-12 w-12 items-center justify-center rounded-2xl bg-zinc-100 dark:bg-zinc-800/80 text-zinc-400 dark:text-zinc-500">
              <svg
                width="24"
                height="24"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                strokeWidth="2"
                strokeLinecap="round"
                strokeLinejoin="round"
              >
                <path d="M21 8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16Z" />
              </svg>
            </span>
            <h3 className="mt-4 text-sm font-semibold text-zinc-800 dark:text-zinc-200">
              No matching containers
            </h3>
            <p className="mt-1 text-xs text-zinc-500 dark:text-zinc-400">
              {searchQuery
                ? `No active containers match "${searchQuery}".`
                : "There are no containers currently matching this filter."}
            </p>
            {searchQuery && (
              <button
                onClick={() => setSearchQuery("")}
                className="mt-3 text-xs font-semibold text-accent hover:underline"
              >
                Clear search filter
              </button>
            )}
          </div>
        ) : viewMode === "grid" ? (
          /* Modern Card Grid View */
          <div className="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-3">
            {filteredAndSorted.map((c) => {
              const isRunning =
                c.state === "running" || c.status.toLowerCase().startsWith("up");
              const category = getImageCategory(c.image);
              const portTokens = parsePortTokens(c.ports);
              const cpuVal = parseCpuPercent(c.cpuPct);
              const cpuStyle = getCpuColor(cpuVal);
              const isActionLoading = actionLoading[c.id];

              return (
                <div
                  key={c.id}
                  onClick={() => {
                    setSelectedContainer(c);
                    setModalTab("logs");
                  }}
                  className="group relative flex cursor-pointer flex-col justify-between rounded-lg border border-zinc-200 dark:border-zinc-800/90 bg-white dark:bg-[#0b0d10] p-4 transition-colors hover:bg-zinc-50 dark:hover:bg-[#12151c]"
                >
                  <div>
                    {/* Header: Name, Status & Category Badge */}
                    <div className="flex items-start justify-between gap-2.5">
                      <div className="min-w-0 flex-1">
                        <div className="flex items-center gap-2">
                          <span
                            className={`h-2 w-2 shrink-0 rounded-full ${
                              isRunning
                                ? "bg-emerald-400 animate-pulse"
                                : "bg-zinc-400 dark:bg-zinc-600"
                            }`}
                          />
                          <h3 className="truncate font-mono text-sm font-bold text-zinc-900 dark:text-zinc-100 transition-colors">
                            {c.name || c.shortId}
                          </h3>
                        </div>

                        {/* Sub-header: Short ID and Image Tag */}
                        <div className="mt-1.5 flex flex-wrap items-center gap-1.5">
                          <span
                            onClick={(e) => copyToClipboard(c.id, c.id, e)}
                            className="inline-flex cursor-pointer items-center gap-1 rounded-md bg-zinc-100 dark:bg-zinc-800/80 px-1.5 py-0.5 font-mono text-[10px] text-zinc-600 dark:text-zinc-400 transition-colors hover:bg-zinc-200 dark:hover:bg-zinc-700 border border-zinc-200 dark:border-zinc-700/60"
                            title="Click to copy full container ID"
                          >
                            {c.shortId}
                            {copiedId === c.id ? (
                              <span className="text-[9px] text-emerald-600 dark:text-emerald-400 font-semibold">
                                copied
                              </span>
                            ) : (
                              <svg
                                width="9"
                                height="9"
                                viewBox="0 0 24 24"
                                fill="none"
                                stroke="currentColor"
                                strokeWidth="2"
                                strokeLinecap="round"
                                strokeLinejoin="round"
                              >
                                <rect width="14" height="14" x="8" y="8" rx="2" ry="2" />
                                <path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2" />
                              </svg>
                            )}
                          </span>

                          <span
                            className={`inline-flex items-center rounded-md px-1.5 py-0.5 font-mono text-[9px] font-semibold uppercase tracking-wider border ${category.color}`}
                          >
                            {category.label}
                          </span>
                        </div>
                      </div>

                      {/* Status Pill */}
                      <span
                        className={`inline-flex shrink-0 items-center rounded-full px-2.5 py-0.5 text-[10px] font-semibold ${
                          isRunning
                            ? "bg-emerald-500/10 text-emerald-600 dark:text-emerald-400 border border-emerald-500/30"
                            : "bg-zinc-100 dark:bg-zinc-800 text-zinc-600 dark:text-zinc-400 border border-zinc-200 dark:border-zinc-700/60"
                        }`}
                      >
                        {isRunning ? "Running" : "Exited"}
                      </span>
                    </div>

                    {/* Image Name */}
                    <div className="mt-2.5 flex items-center gap-1 font-mono text-[11px] text-zinc-500 dark:text-zinc-400">
                      <span className="text-zinc-400 dark:text-zinc-500">Image:</span>
                      <span
                        className="truncate text-zinc-700 dark:text-zinc-300 font-medium"
                        title={c.image}
                      >
                        {c.image}
                      </span>
                    </div>

                    {/* Telemetry Box (CPU Usage + Memory) */}
                    <div className="mt-3.5 grid grid-cols-2 gap-2.5 rounded-xl border border-zinc-200 dark:border-zinc-800/80 bg-zinc-50 dark:bg-zinc-950/60 p-2.5 font-mono text-[11px]">
                      {/* CPU Metric */}
                      <div>
                        <div className="flex items-center justify-between text-[10px] text-zinc-500 dark:text-zinc-400">
                          <span>CPU</span>
                          <span className={`font-semibold ${cpuStyle.text}`}>
                            {c.cpuPct || "0.0%"}
                          </span>
                        </div>
                        <div className="mt-1.5 h-1.5 w-full overflow-hidden rounded-full bg-zinc-200 dark:bg-zinc-800">
                          <div
                            className={`h-full rounded-full transition-all duration-300 ${cpuStyle.bar}`}
                            style={{ width: `${Math.min(100, cpuVal)}%` }}
                          />
                        </div>
                      </div>

                      {/* Memory Metric */}
                      <div>
                        <div className="flex items-center justify-between text-[10px] text-zinc-500 dark:text-zinc-400">
                          <span>MEM</span>
                          <span className="truncate font-semibold text-zinc-800 dark:text-zinc-200">
                            {c.memUsage ? c.memUsage.split("/")[0].trim() : "—"}
                          </span>
                        </div>
                        <p className="mt-1 truncate text-[10px] text-zinc-500">
                          {c.memUsage || "Usage not reported"}
                        </p>
                      </div>
                    </div>

                    {/* Ports & Uptime Details */}
                    <div className="mt-3 space-y-1.5">
                      <div className="flex items-center gap-1 text-[11px] text-zinc-500 dark:text-zinc-400">
                        <span className="text-zinc-400 dark:text-zinc-500">Status:</span>
                        <span className="truncate text-zinc-700 dark:text-zinc-300">{c.status}</span>
                      </div>

                      {/* Port Badges */}
                      {portTokens.length > 0 && (
                        <div className="flex flex-wrap items-center gap-1 pt-0.5">
                          {portTokens.map((p, pIdx) => (
                            <span
                              key={pIdx}
                              onClick={(e) => copyToClipboard(p, `p-${c.id}-${pIdx}`, e)}
                              className="inline-flex cursor-pointer items-center gap-1 rounded bg-sky-50 dark:bg-zinc-800/70 px-1.5 py-0.5 font-mono text-[10px] text-sky-600 dark:text-sky-400 border border-sky-200 dark:border-sky-500/20 hover:bg-sky-100 dark:hover:bg-sky-500/10 transition-colors"
                              title="Click to copy port"
                            >
                              <span>{p}</span>
                              {copiedId === `p-${c.id}-${pIdx}` && (
                                <span className="text-[9px] text-emerald-600 dark:text-emerald-400">✓</span>
                              )}
                            </span>
                          ))}
                        </div>
                      )}
                    </div>
                  </div>

                  {/* Action Bar Footer */}
                  <div className="mt-4 flex items-center justify-between border-t border-zinc-200 dark:border-zinc-800/80 pt-3">
                    <div className="flex items-center gap-1 text-xs font-medium text-accent hover:underline">
                      <svg
                        width="12"
                        height="12"
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                        strokeWidth="2"
                        strokeLinecap="round"
                        strokeLinejoin="round"
                      >
                        <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z" />
                        <polyline points="14 2 14 8 20 8" />
                        <line x1="16" y1="13" x2="8" y2="13" />
                        <line x1="16" y1="17" x2="8" y2="17" />
                      </svg>
                      <span>Logs</span>
                    </div>

                    <div className="flex items-center gap-1.5">
                      {/* Restart Action */}
                      <button
                        onClick={(e) => handleContainerAction(c, "restart", e)}
                        disabled={!!isActionLoading}
                        className="rounded-lg border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-zinc-900/80 p-1.5 text-zinc-500 dark:text-zinc-400 hover:bg-zinc-100 dark:hover:bg-zinc-800 transition-colors disabled:opacity-40"
                        title="Restart container"
                      >
                        <svg
                          width="12"
                          height="12"
                          viewBox="0 0 24 24"
                          fill="none"
                          stroke="currentColor"
                          strokeWidth="2"
                          strokeLinecap="round"
                          strokeLinejoin="round"
                          className={isActionLoading === "restarting" ? "animate-spin text-accent" : ""}
                        >
                          <path d="M21 12a9 9 0 0 0-9-9 9.75 9.75 0 0 0-6.74 2.74L3 8" />
                          <path d="M3 3v5h5" />
                          <path d="M3 12a9 9 0 0 0 9 9 9.75 9.75 0 0 0 6.74-2.74L21 16" />
                          <path d="M16 16h5v5" />
                        </svg>
                      </button>

                      {/* Inspect button */}
                      <button
                        onClick={(e) => {
                          e.stopPropagation();
                          setSelectedContainer(c);
                          setModalTab("inspect");
                          loadInspect(c.id);
                        }}
                        className="rounded-lg border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-zinc-900/80 px-2.5 py-1 text-xs font-medium text-zinc-700 dark:text-zinc-300 transition-colors hover:bg-zinc-100 dark:hover:bg-zinc-800"
                        title="Inspect container configuration"
                      >
                        Inspect
                      </button>

                      {/* Exec Shell button */}
                      <button
                        onClick={(e) => {
                          e.stopPropagation();
                          onExec(c);
                        }}
                        className="flex items-center gap-1 rounded-lg border border-accent/40 bg-accent/15 px-2.5 py-1 text-xs font-semibold text-accent transition-colors hover:bg-accent/25"
                        title="Open interactive terminal session in container"
                      >
                        <svg
                          width="11"
                          height="11"
                          viewBox="0 0 24 24"
                          fill="none"
                          stroke="currentColor"
                          strokeWidth="2"
                          strokeLinecap="round"
                          strokeLinejoin="round"
                        >
                          <polyline points="4 17 10 11 4 5" />
                          <line x1="12" y1="19" x2="20" y2="19" />
                        </svg>
                        <span>Exec</span>
                      </button>
                    </div>
                  </div>
                </div>
              );
            })}
          </div>
        ) : (
          /* Table View */
          <div className="overflow-hidden rounded-lg border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-[#0b0d10]">
            <div className="overflow-x-auto">
              <table className="w-full text-left text-xs">
                <thead>
                  <tr className="border-b border-zinc-200 dark:border-zinc-800 bg-zinc-50 dark:bg-zinc-950/80 font-mono text-[11px] text-zinc-500 dark:text-zinc-400 uppercase tracking-wider">
                    <th className="px-5 py-3.5">Container</th>
                    <th className="px-4 py-3.5">Image</th>
                    <th className="px-4 py-3.5">Status</th>
                    <th className="px-4 py-3.5">CPU Usage</th>
                    <th className="px-4 py-3.5">Memory</th>
                    <th className="px-4 py-3.5">Ports</th>
                    <th className="px-5 py-3.5 text-right">Actions</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-zinc-200 dark:divide-zinc-800/60 font-mono">
                  {filteredAndSorted.map((c) => {
                    const isRunning =
                      c.state === "running" || c.status.toLowerCase().startsWith("up");
                    const category = getImageCategory(c.image);
                    const portTokens = parsePortTokens(c.ports);
                    const cpuVal = parseCpuPercent(c.cpuPct);
                    const cpuStyle = getCpuColor(cpuVal);

                    return (
                      <tr
                        key={c.id}
                        onClick={() => {
                          setSelectedContainer(c);
                          setModalTab("logs");
                        }}
                        className="cursor-pointer transition-colors hover:bg-zinc-50 dark:hover:bg-zinc-900/60"
                      >
                        <td className="px-5 py-3.5">
                          <div className="flex items-center gap-2.5">
                            <span
                              className={`h-2 w-2 shrink-0 rounded-full ${
                                isRunning
                                  ? "bg-emerald-400 animate-pulse"
                                  : "bg-zinc-400 dark:bg-zinc-600"
                              }`}
                            />
                            <div>
                              <div className="font-bold text-zinc-900 dark:text-zinc-100">
                                {c.name || c.shortId}
                              </div>
                              <div className="text-[10px] text-zinc-400 dark:text-zinc-500 font-mono">
                                {c.shortId}
                              </div>
                            </div>
                          </div>
                        </td>
                        <td className="max-w-[220px] truncate px-4 py-3.5 text-zinc-700 dark:text-zinc-300">
                          <div className="flex items-center gap-1.5">
                            <span
                              className={`rounded px-1.5 py-0.2 text-[9px] font-semibold uppercase border ${category.color}`}
                            >
                              {category.label}
                            </span>
                            <span className="truncate" title={c.image}>
                              {c.image}
                            </span>
                          </div>
                        </td>
                        <td className="px-4 py-3.5">
                          <span
                            className={`inline-flex items-center rounded-full px-2 py-0.5 text-[10px] font-semibold ${
                              isRunning
                                ? "bg-emerald-500/10 text-emerald-600 dark:text-emerald-400 border border-emerald-500/20"
                                : "bg-zinc-100 dark:bg-zinc-800 text-zinc-600 dark:text-zinc-400 border border-zinc-200 dark:border-zinc-700/60"
                            }`}
                          >
                            {c.status}
                          </span>
                        </td>
                        <td className="px-4 py-3.5 min-w-[120px]">
                          <div className="flex items-center gap-2">
                            <span className={`font-semibold ${cpuStyle.text}`}>
                              {c.cpuPct || "0.0%"}
                            </span>
                            <div className="h-1.5 w-14 overflow-hidden rounded-full bg-zinc-200 dark:bg-zinc-800">
                              <div
                                className={`h-full rounded-full ${cpuStyle.bar}`}
                                style={{ width: `${Math.min(100, cpuVal)}%` }}
                              />
                            </div>
                          </div>
                        </td>
                        <td className="px-4 py-3.5 text-zinc-700 dark:text-zinc-300">
                          <span className="truncate">{c.memUsage || "—"}</span>
                        </td>
                        <td className="max-w-[180px] px-4 py-3.5">
                          <div className="flex flex-wrap gap-1">
                            {portTokens.length > 0 ? (
                              portTokens.map((p, pIdx) => (
                                <span
                                  key={pIdx}
                                  className="rounded bg-sky-50 dark:bg-zinc-800/80 px-1.5 py-0.5 text-[10px] text-sky-600 dark:text-sky-400 border border-sky-200 dark:border-sky-500/20"
                                >
                                  {p}
                                </span>
                              ))
                            ) : (
                              <span className="text-zinc-400 dark:text-zinc-600">—</span>
                            )}
                          </div>
                        </td>
                        <td className="px-5 py-3.5 text-right">
                          <div
                            className="flex items-center justify-end gap-1.5"
                            onClick={(e) => e.stopPropagation()}
                          >
                            <button
                              onClick={() => {
                                setSelectedContainer(c);
                                setModalTab("logs");
                              }}
                              className="rounded-lg border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-zinc-900/80 px-2 py-1 text-[11px] font-medium text-zinc-700 dark:text-zinc-300 hover:bg-zinc-100 dark:hover:bg-zinc-800 transition-colors"
                            >
                              Logs
                            </button>
                            <button
                              onClick={() => {
                                setSelectedContainer(c);
                                setModalTab("inspect");
                                loadInspect(c.id);
                              }}
                              className="rounded-lg border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-zinc-900/80 px-2 py-1 text-[11px] font-medium text-zinc-700 dark:text-zinc-300 hover:bg-zinc-100 dark:hover:bg-zinc-800 transition-colors"
                            >
                              Inspect
                            </button>
                            <button
                              onClick={() => onExec(c)}
                              className="flex items-center gap-1 rounded-lg border border-accent/40 bg-accent/15 px-2.5 py-1 text-[11px] font-semibold text-accent hover:bg-accent/25"
                            >
                              Exec
                            </button>
                          </div>
                        </td>
                      </tr>
                    );
                  })}
                </tbody>
              </table>
            </div>
          </div>
        )}
      </div>

      {/* Container Details & Logs Modal */}
      {selectedContainer && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/85 p-0 sm:p-4 animate-in fade-in duration-150">
          <div className="flex h-full sm:h-[90vh] w-full max-w-5xl flex-col overflow-hidden rounded-none sm:rounded-lg border-0 sm:border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-[#0b0d10]">
            {/* Modal Header Tabs */}
            <div className="flex shrink-0 items-center justify-between border-b border-zinc-200 dark:border-zinc-800 bg-zinc-50 dark:bg-zinc-950 px-3 sm:px-5 py-2.5 sm:py-3">
              <div className="flex items-center gap-2 font-mono text-xs">
                <button
                  onClick={() => setModalTab("logs")}
                  className={`flex items-center gap-1.5 rounded-lg px-3 py-1.5 font-medium transition-colors ${
                    modalTab === "logs"
                      ? "bg-white dark:bg-zinc-800 text-zinc-900 dark:text-white font-semibold"
                      : "text-zinc-500 dark:text-zinc-400 hover:bg-zinc-200/60 dark:hover:bg-zinc-800/60"
                  }`}
                >
                  <svg
                    width="13"
                    height="13"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="2"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                  >
                    <polyline points="4 17 10 11 4 5" />
                    <line x1="12" y1="19" x2="20" y2="19" />
                  </svg>
                  <span>Formatted Logs</span>
                </button>
                <button
                  onClick={() => {
                    setModalTab("inspect");
                    if (selectedContainer) loadInspect(selectedContainer.id);
                  }}
                  className={`flex items-center gap-1.5 rounded-lg px-3 py-1.5 font-medium transition-colors ${
                    modalTab === "inspect"
                      ? "bg-white dark:bg-zinc-800 text-zinc-900 dark:text-white font-semibold"
                      : "text-zinc-500 dark:text-zinc-400 hover:bg-zinc-200/60 dark:hover:bg-zinc-800/60"
                  }`}
                >
                  <svg
                    width="13"
                    height="13"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="2"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                  >
                    <circle cx="11" cy="11" r="8" />
                    <path d="m21 21-4.3-4.3" />
                  </svg>
                  <span>Inspect Config</span>
                </button>
              </div>

              <div className="flex items-center gap-2">
                <button
                  onClick={() => {
                    const c = selectedContainer;
                    setSelectedContainer(null);
                    onExec(c);
                  }}
                  className="flex items-center gap-1.5 rounded-lg border border-accent/40 bg-accent/15 px-3 py-1.5 text-xs font-semibold text-accent transition-colors hover:bg-accent/25"
                >
                  <svg
                    width="12"
                    height="12"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="2"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                  >
                    <polyline points="4 17 10 11 4 5" />
                    <line x1="12" y1="19" x2="20" y2="19" />
                  </svg>
                  <span>Exec Shell</span>
                </button>
                <button
                  onClick={() => setSelectedContainer(null)}
                  className="rounded-lg p-1.5 text-zinc-400 dark:text-zinc-500 transition-colors hover:bg-zinc-100 dark:hover:bg-zinc-800"
                  aria-label="Close modal"
                >
                  <svg
                    width="16"
                    height="16"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="2"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                  >
                    <path d="M18 6 6 18" />
                    <path d="m6 6 12 12" />
                  </svg>
                </button>
              </div>
            </div>

            {/* Modal Body: Logs Viewer or Inspect Breakdown */}
            <div className="flex-1 overflow-hidden">
              {modalTab === "logs" ? (
                <LogViewer
                  socket={socket}
                  container={selectedContainer}
                  onClose={() => setSelectedContainer(null)}
                  onExec={() => {
                    const c = selectedContainer;
                    setSelectedContainer(null);
                    onExec(c);
                  }}
                />
              ) : (
                /* Enhanced Inspect View */
                <div className="h-full overflow-auto bg-zinc-50 dark:bg-[#0a0c10] p-6 font-mono text-xs text-zinc-700 dark:text-zinc-300">
                  {inspectLoading ? (
                    <div className="flex h-full flex-col items-center justify-center gap-2 text-zinc-500">
                      <svg
                        width="24"
                        height="24"
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                        strokeWidth="2"
                        strokeLinecap="round"
                        strokeLinejoin="round"
                        className="animate-spin text-accent"
                      >
                        <path d="M21 12a9 9 0 0 0-9-9 9.75 9.75 0 0 0-6.74 2.74L3 8" />
                        <path d="M3 3v5h5" />
                        <path d="M3 12a9 9 0 0 0 9 9 9.75 9.75 0 0 0 6.74-2.74L21 16" />
                        <path d="M16 16h5v5" />
                      </svg>
                      <p>Fetching container inspect details…</p>
                    </div>
                  ) : !inspectData ? (
                    <div className="flex h-full items-center justify-center text-zinc-500">
                      No inspect details found for container.
                    </div>
                  ) : (
                    <div className="space-y-6 max-w-4xl">
                      {/* Overview */}
                      <div>
                        <h4 className="text-[11px] font-semibold tracking-wider text-zinc-500 dark:text-zinc-400 uppercase">
                          Overview
                        </h4>
                        <div className="mt-2 grid grid-cols-[140px_1fr] gap-2 rounded-xl border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-zinc-950/60 p-4">
                          <span className="text-zinc-400 dark:text-zinc-500">Full ID:</span>
                          <span className="break-all text-zinc-800 dark:text-zinc-200">
                            {inspectData.Id}
                          </span>
                          <span className="text-zinc-400 dark:text-zinc-500">Image:</span>
                          <span className="break-all text-zinc-800 dark:text-zinc-200">
                            {inspectData.Config?.Image || inspectData.Image}
                          </span>
                          <span className="text-zinc-400 dark:text-zinc-500">Created:</span>
                          <span className="text-zinc-800 dark:text-zinc-200">{inspectData.Created}</span>
                          <span className="text-zinc-400 dark:text-zinc-500">Command:</span>
                          <span className="break-all text-zinc-800 dark:text-zinc-200 font-mono">
                            {Array.isArray(inspectData.Config?.Cmd)
                              ? inspectData.Config.Cmd.join(" ")
                              : inspectData.Config?.Cmd || "—"}
                          </span>
                        </div>
                      </div>

                      {/* Mounts / Volumes */}
                      {Array.isArray(inspectData.Mounts) &&
                        inspectData.Mounts.length > 0 && (
                          <div>
                            <h4 className="text-[11px] font-semibold tracking-wider text-zinc-500 dark:text-zinc-400 uppercase">
                              Mounts & Volumes ({inspectData.Mounts.length})
                            </h4>
                            <div className="mt-2 space-y-2 rounded-xl border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-zinc-950/60 p-4">
                              {inspectData.Mounts.map(
                                (m: MountInfo, idx: number) => (
                                  <div
                                    key={idx}
                                    className="flex items-center gap-2 text-zinc-800 dark:text-zinc-200"
                                  >
                                    <span className="rounded bg-zinc-100 dark:bg-zinc-800/80 px-1.5 py-0.5 text-[10px] text-zinc-600 dark:text-zinc-400">
                                      {m.Type || "mount"}
                                    </span>
                                    <span>{m.Source}</span>
                                    <span className="text-zinc-400 dark:text-zinc-500">→</span>
                                    <span className="text-accent">{m.Destination}</span>
                                    {m.RW !== undefined && (
                                      <span className="text-[10px] text-zinc-400 dark:text-zinc-500">
                                        ({m.RW ? "rw" : "ro"})
                                      </span>
                                    )}
                                  </div>
                                )
                              )}
                            </div>
                          </div>
                        )}

                      {/* Environment Variables */}
                      {Array.isArray(inspectData.Config?.Env) &&
                        inspectData.Config.Env.length > 0 && (
                          <div>
                            <div className="flex items-center justify-between">
                              <h4 className="text-[11px] font-semibold tracking-wider text-zinc-500 dark:text-zinc-400 uppercase">
                                Environment Variables ({inspectData.Config.Env.length})
                              </h4>
                              <input
                                type="text"
                                placeholder="Filter env keys…"
                                value={inspectEnvFilter}
                                onChange={(e) => setInspectEnvFilter(e.target.value)}
                                className="rounded-lg border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-zinc-900 px-2 py-0.5 text-[11px] text-zinc-900 dark:text-zinc-200 placeholder-zinc-400 dark:placeholder-zinc-500 outline-none focus:border-accent"
                              />
                            </div>
                            <div className="mt-2 max-h-60 space-y-1 overflow-y-auto rounded-xl border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-zinc-950/60 p-4">
                              {inspectData.Config.Env.filter((env) =>
                                inspectEnvFilter
                                  ? env.toLowerCase().includes(inspectEnvFilter.toLowerCase())
                                  : true
                              ).map((env: string, idx: number) => {
                                const eqIdx = env.indexOf("=");
                                const k = eqIdx !== -1 ? env.slice(0, eqIdx) : env;
                                const v = eqIdx !== -1 ? env.slice(eqIdx + 1) : "";
                                return (
                                  <div key={idx} className="break-all font-mono">
                                    <span className="text-sky-600 dark:text-sky-400 font-medium">
                                      {k}=
                                    </span>
                                    <span className="text-emerald-600 dark:text-emerald-400">{v}</span>
                                  </div>
                                );
                              })}
                            </div>
                          </div>
                        )}

                      {/* Network Settings */}
                      {inspectData.NetworkSettings?.Networks && (
                        <div>
                          <h4 className="text-[11px] font-semibold tracking-wider text-zinc-500 dark:text-zinc-400 uppercase">
                            Networks
                          </h4>
                          <div className="mt-2 grid grid-cols-2 gap-3">
                            {Object.entries(
                              inspectData.NetworkSettings.Networks as Record<
                                string,
                                NetworkInfo
                              >
                            ).map(([netName, net]) => (
                              <div
                                key={netName}
                                className="rounded-xl border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-zinc-950/60 p-4"
                              >
                                <span className="font-semibold text-zinc-900 dark:text-zinc-100">
                                  {netName}
                                </span>
                                <div className="mt-2 space-y-1 text-zinc-500 dark:text-zinc-400 text-[11px]">
                                  <div>IP: {net.IPAddress || "—"}</div>
                                  <div>Gateway: {net.Gateway || "—"}</div>
                                  <div>Mac: {net.MacAddress || "—"}</div>
                                </div>
                              </div>
                            ))}
                          </div>
                        </div>
                      )}
                    </div>
                  )}
                </div>
              )}
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
