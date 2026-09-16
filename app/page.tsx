"use client";

import { useCallback, useEffect, useRef, useState } from "react";
import ConnectForm, { type ConnectValues } from "../components/ConnectForm";
import MetricsPanel from "../components/MetricsPanel";
import DockerPanel from "../components/DockerPanel";
import TerminalWorkspace from "../components/TerminalWorkspace";
import DockerTab from "../components/DockerTab";
import { SshSocket, newShellId } from "../lib/ssh-socket";
import {
  formatUptime,
  type ConnectionInfo,
  type ContainerInfo,
  type DockerResult,
  type HostMetrics,
  type ShellTab,
  type WorkspaceView,
} from "../lib/types";

type Phase = "disconnected" | "connecting" | "connected";

export default function Home() {
  const [phase, setPhase] = useState<Phase>("disconnected");
  const [error, setError] = useState<string | null>(null);
  const [socket, setSocket] = useState<SshSocket | null>(null);
  const [connInfo, setConnInfo] = useState<ConnectionInfo | null>(null);
  const [shells, setShells] = useState<ShellTab[]>([]);
  const [activeId, setActiveId] = useState<string | null>(null);
  const [currentView, setCurrentView] = useState<WorkspaceView>("terminals");
  const [showMetrics, setShowMetrics] = useState<boolean>(true);
  const terminalSeqRef = useRef<number>(1);

  // Status bar & panel telemetry states
  const [metrics, setMetrics] = useState<HostMetrics | null>(null);
  const [docker, setDocker] = useState<DockerResult | null>(null);
  const [localClock, setLocalClock] = useState<string>("");

  const socketRef = useRef<SshSocket | null>(null);
  const shellsRef = useRef<ShellTab[]>([]);
  useEffect(() => {
    shellsRef.current = shells;
  }, [shells]);

  useEffect(() => {
    return () => {
      socketRef.current?.disconnect();
    };
  }, []);

  // Clock ticks every second
  useEffect(() => {
    const tickClock = () => {
      const d = new Date();
      const h = String(d.getHours()).padStart(2, "0");
      const m = String(d.getMinutes()).padStart(2, "0");
      const s = String(d.getSeconds()).padStart(2, "0");
      setLocalClock(`${h}:${m}:${s}`);
    };
    tickClock();
    const t = setInterval(tickClock, 1000);
    return () => clearInterval(t);
  }, []);

  const pollMetrics = useCallback(async () => {
    const s = socketRef.current;
    if (!s) return;
    try {
      const m = await s.getMetrics();
      setMetrics(m);
    } catch {
      // ignore transient errors
    }
  }, []);

  const pollDocker = useCallback(async () => {
    const s = socketRef.current;
    if (!s) return;
    try {
      const d = await s.listDocker();
      setDocker(d);
    } catch {
      setDocker(null);
    }
  }, []);

  // Single-source background telemetry polling (metrics 3s, docker 5s)
  useEffect(() => {
    if (!socket || phase !== "connected") {
      setMetrics(null);
      setDocker(null);
      return;
    }

    pollMetrics();
    pollDocker();
    const mTimer = setInterval(pollMetrics, 3000);
    const dTimer = setInterval(pollDocker, 5000);

    return () => {
      clearInterval(mTimer);
      clearInterval(dTimer);
    };
  }, [socket, phase, pollMetrics, pollDocker]);

  const handleConnect = useCallback(async (v: ConnectValues) => {
    if (!v.host || !v.username) {
      setError("Host and username are required.");
      return;
    }
    setPhase("connecting");
    setError(null);
    const s = new SshSocket();
    try {
      await s.connect();
      await s.sshConnect({
        host: v.host,
        port: v.port,
        username: v.username,
        password: v.password || undefined,
        privateKey: v.privateKey || undefined,
        passphrase: v.passphrase || undefined,
      });
    } catch (e) {
      try {
        s.disconnect();
      } catch {
        // ignore
      }
      setPhase("disconnected");
      setError(e instanceof Error ? e.message : "Connection failed.");
      return;
    }
    socketRef.current = s;
    setSocket(s);
    setConnInfo({ host: v.host, port: v.port, username: v.username });
    const hostTab: ShellTab = { id: newShellId(), title: "terminal 1", kind: "host" };
    setShells([hostTab]);
    setActiveId(hostTab.id);
    terminalSeqRef.current = 1;
    setCurrentView("terminals");
    setPhase("connected");
  }, []);

  const handleDisconnect = useCallback(() => {
    socketRef.current?.disconnect();
    socketRef.current = null;
    setSocket(null);
    setConnInfo(null);
    setShells([]);
    setActiveId(null);
    setMetrics(null);
    setDocker(null);
    setPhase("disconnected");
    setError(null);
  }, []);

  const containerCount = docker?.available ? docker.containers.length : null;

  const handleNewTerminal = useCallback(() => {
    terminalSeqRef.current += 1;
    const tab: ShellTab = {
      id: newShellId(),
      title: `terminal ${terminalSeqRef.current}`,
      kind: "host",
    };
    setShells((prev) => [...prev, tab]);
    setActiveId(tab.id);
    setCurrentView("terminals");
  }, []);

  const handleRenameShell = useCallback((id: string, newTitle: string) => {
    setShells((prev) =>
      prev.map((s) => (s.id === id ? { ...s, title: newTitle } : s))
    );
  }, []);

  const handleExecContainer = useCallback((c: ContainerInfo) => {
    const prev = shellsRef.current;
    const existing = prev.find(
      (t) => t.kind === "docker" && t.container === c.id
    );
    if (existing) {
      setActiveId(existing.id);
      setCurrentView("terminals");
      return;
    }
    const tab: ShellTab = {
      id: newShellId(),
      title: c.name || c.shortId,
      kind: "docker",
      container: c.id,
    };
    setShells([...prev, tab]);
    setActiveId(tab.id);
    setCurrentView("terminals");
  }, []);

  const handleCloseTab = useCallback((id: string) => {
    const s = socketRef.current;
    if (s) s.closeShell(id);
    const prev = shellsRef.current;
    const next = prev.filter((t) => t.id !== id);
    setShells(next);
    setActiveId((cur) =>
      cur !== id ? cur : next.length ? next[next.length - 1].id : null
    );
  }, []);

  if (phase !== "connected" || !socket || !connInfo) {
    return (
      <div className="flex min-h-screen flex-col items-center justify-center p-3 sm:p-6 bg-zinc-100 dark:bg-[#0b0d10]">
        <main className="w-full max-w-md">
          {/* Terminal Window Chrome Frame */}
          <div className="overflow-hidden rounded-lg border border-zinc-200 dark:border-zinc-800/90 bg-white dark:bg-[#0b0d10]">
            {/* Header Row */}
            <div className="flex items-center justify-between border-b border-zinc-200 dark:border-zinc-800/80 bg-zinc-100 dark:bg-[#07090d] px-3.5 py-2 font-mono text-xs">
              <div className="flex items-center gap-2">
                <span className="flex gap-1.5" aria-hidden>
                  <span className="h-2 w-2 rounded-full bg-zinc-300 dark:bg-zinc-700" />
                  <span className="h-2 w-2 rounded-full bg-zinc-300 dark:bg-zinc-700" />
                  <span className="h-2 w-2 rounded-full bg-zinc-300 dark:bg-zinc-700" />
                </span>
                <span className="font-semibold text-zinc-700 dark:text-zinc-300">
                  console // ssh
                </span>
              </div>
              <span className="text-[11px] text-zinc-400 dark:text-zinc-500">
                new session
              </span>
            </div>

            {/* Form Body */}
            <div className="p-4 sm:p-5">
              <ConnectForm
                connecting={phase === "connecting"}
                error={error}
                onConnect={handleConnect}
              />
            </div>
          </div>
        </main>
      </div>
    );
  }

  return (
    <div className="flex h-screen flex-col overflow-hidden bg-zinc-100 dark:bg-[#0b0d10]">
      {/* Slim Top Bar */}
      <header className="flex h-10 shrink-0 items-center justify-between border-b border-zinc-200 dark:border-zinc-800/90 bg-white dark:bg-[#07090d] px-3 font-mono">
        {/* Left: Brand + Hero user@host */}
        <div className="flex min-w-0 items-center gap-2 sm:gap-3">
          <div className="flex items-center gap-1.5 font-bold text-xs text-zinc-900 dark:text-zinc-100">
            <span className="text-accent font-bold">❯_</span>
            <span className="hidden sm:inline">console</span>
          </div>

          <span className="text-zinc-300 dark:text-zinc-800" aria-hidden>│</span>

          {/* Hero element: user@host with live pulsating green dot */}
          <div className="flex min-w-0 items-center gap-1.5 text-xs">
            <span
              className="h-1.5 w-1.5 shrink-0 rounded-full bg-emerald-500 animate-pulse"
              title="SSH Active"
            />
            <span className="truncate font-semibold text-zinc-800 dark:text-zinc-200">
              {connInfo.username}@{connInfo.host}
              {connInfo.port !== 22 ? `:${connInfo.port}` : ""}
            </span>
          </div>
        </div>

        {/* Right: View Switcher and Disconnect Action */}
        <div className="flex items-center gap-2 sm:gap-3 text-xs">
          {/* View Switcher: Terminals vs Docker */}
          <div className="flex items-center rounded border border-zinc-200 dark:border-zinc-800/80 bg-zinc-100 dark:bg-[#0b0d10] p-0.5">
            <button
              onClick={() => setCurrentView("terminals")}
              className={`rounded px-2 py-0.5 font-mono text-[11px] transition-colors ${
                currentView === "terminals"
                  ? "bg-white dark:bg-zinc-800 text-zinc-900 dark:text-zinc-100 font-medium"
                  : "text-zinc-500 hover:text-zinc-800 dark:text-zinc-400 dark:hover:text-zinc-200"
              }`}
            >
              terminals [{shells.length}]
            </button>
            <button
              onClick={() => setCurrentView("docker")}
              className={`rounded px-2 py-0.5 font-mono text-[11px] transition-colors ${
                currentView === "docker"
                  ? "bg-white dark:bg-zinc-800 text-zinc-900 dark:text-zinc-100 font-medium"
                  : "text-zinc-500 hover:text-zinc-800 dark:text-zinc-400 dark:hover:text-zinc-200"
              }`}
            >
              docker [{containerCount !== null ? containerCount : "—"}]
            </button>
          </div>

          {/* Disconnect text action: hover = bg tint only */}
          <button
            onClick={handleDisconnect}
            className="rounded px-2 py-0.5 font-mono text-[11px] text-zinc-500 hover:text-zinc-900 dark:text-zinc-400 dark:hover:text-zinc-100 hover:bg-zinc-200/50 dark:hover:bg-zinc-800/60 transition-colors"
          >
            disconnect
          </button>
        </div>
      </header>

      {/* Main Content Area */}
      <div className="flex min-h-0 flex-1 overflow-hidden">
        {currentView === "terminals" ? (
          <div className="flex min-h-0 flex-1 flex-col gap-2 p-2 sm:gap-2.5 sm:p-2.5 lg:flex-row">
            {/* Terminal Workspace */}
            <TerminalWorkspace
              socket={socket}
              shells={shells}
              activeId={activeId}
              onSelectShell={(id) => setActiveId(id)}
              onNewShell={handleNewTerminal}
              onCloseShell={handleCloseTab}
              onRenameShell={handleRenameShell}
              showMetrics={showMetrics}
              onToggleMetrics={() => setShowMetrics((m) => !m)}
            />

            {/* Collapsible Sidebar for Metrics & Docker Rows */}
            {showMetrics && (
              <aside className="flex w-full shrink-0 flex-col gap-2 overflow-y-auto max-h-80 lg:max-h-none lg:w-80">
                <div className="rounded-lg border border-zinc-200 dark:border-zinc-800/90 bg-white dark:bg-[#0b0d10] p-2.5">
                  <MetricsPanel metrics={metrics} />
                </div>
                <div className="rounded-lg border border-zinc-200 dark:border-zinc-800/90 bg-white dark:bg-[#0b0d10] p-2.5">
                  <DockerPanel
                    socket={socket}
                    onExec={handleExecContainer}
                    result={docker}
                    onRefresh={pollDocker}
                  />
                </div>
              </aside>
            )}
          </div>
        ) : (
          /* Dedicated Docker Containers Tab with Detailed UI */
          <DockerTab
            socket={socket}
            onExec={handleExecContainer}
            result={docker}
            onRefresh={pollDocker}
          />
        )}
      </div>

      {/* tmux-style STATUS BAR pinned to the bottom */}
      <footer className="flex h-7 shrink-0 items-center justify-between border-t border-zinc-200 dark:border-zinc-800/90 bg-zinc-100 dark:bg-[#07090d] px-3 font-mono text-[11px] text-zinc-500 dark:text-zinc-400 select-none">
        {/* Left: Status Items */}
        <div className="flex items-center gap-2 sm:gap-3 truncate">
          <span className="flex items-center gap-1.5 text-zinc-800 dark:text-zinc-200 font-medium">
            <span className="h-1.5 w-1.5 shrink-0 rounded-full bg-emerald-500 animate-pulse" />
            <span className="truncate">{connInfo.username}@{connInfo.host}</span>
          </span>

          <span className="text-zinc-300 dark:text-zinc-800" aria-hidden>│</span>

          <span className="hidden sm:inline">
            up {metrics ? formatUptime(metrics.uptimeSec) : "—"}
          </span>

          <span className="hidden sm:inline text-zinc-300 dark:text-zinc-800" aria-hidden>│</span>

          <span>
            1m: {metrics?.load ? metrics.load[0].toFixed(2) : "—"}
          </span>

          <span className="text-zinc-300 dark:text-zinc-800" aria-hidden>│</span>

          <span>
            docker: {containerCount !== null ? `${containerCount} containers` : "—"}
          </span>
        </div>

        {/* Right: Phase badge and Local Clock (ticking every second) */}
        <div className="flex items-center gap-2.5 shrink-0">
          <span className="text-accent font-semibold">[ssh active]</span>
          <span className="text-zinc-800 dark:text-zinc-300 tabular-nums">
            {localClock}
          </span>
        </div>
      </footer>
    </div>
  );
}
