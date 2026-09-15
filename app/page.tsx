"use client";

import { useCallback, useEffect, useRef, useState } from "react";
import ConnectForm, { type ConnectValues } from "../components/ConnectForm";
import MetricsPanel from "../components/MetricsPanel";
import TerminalWorkspace from "../components/TerminalWorkspace";
import DockerTab from "../components/DockerTab";
import { SshSocket, newShellId } from "../lib/ssh-socket";
import type { ConnectionInfo, ContainerInfo, ShellTab, WorkspaceView } from "../lib/types";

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
  const [terminalSeq, setTerminalSeq] = useState<number>(1);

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
    const hostTab: ShellTab = { id: newShellId(), title: "Terminal 1", kind: "host" };
    setShells([hostTab]);
    setActiveId(hostTab.id);
    setTerminalSeq(1);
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
    setPhase("disconnected");
    setError(null);
  }, []);

  const handleNewTerminal = useCallback(() => {
    setTerminalSeq((seq) => {
      const nextSeq = seq + 1;
      const tab: ShellTab = {
        id: newShellId(),
        title: `Terminal ${nextSeq}`,
        kind: "host",
      };
      setShells((prev) => [...prev, tab]);
      setActiveId(tab.id);
      setCurrentView("terminals");
      return nextSeq;
    });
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
      <div className="flex min-h-screen flex-col bg-zinc-100 dark:bg-black">
        <main className="flex flex-1 items-center justify-center px-4 py-12">
          <div className="w-full max-w-md">
            <div className="mb-6 flex items-center gap-3">
              <span className="flex h-10 w-10 items-center justify-center rounded-lg bg-accent text-white">
                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden>
                  <polyline points="4 17 10 11 4 5" />
                  <line x1="12" y1="19" x2="20" y2="19" />
                </svg>
              </span>
              <div>
                <h1 className="text-lg font-semibold text-zinc-900 dark:text-zinc-50">
                  Console
                </h1>
                <p className="text-sm text-zinc-500 dark:text-zinc-400">
                  SSH client for your VMs
                </p>
              </div>
            </div>
            <div className="rounded-xl border border-zinc-200 bg-white p-6 dark:border-zinc-800 dark:bg-zinc-900">
              <ConnectForm
                connecting={phase === "connecting"}
                error={error}
                onConnect={handleConnect}
              />
            </div>
            <div className="mt-6 grid grid-cols-1 gap-2.5 text-center sm:grid-cols-3 sm:gap-3">
              {[
                ["Shells", "Multi-tab & split terminal windows"],
                ["Metrics", "CPU, memory, disk and uptime live"],
                ["Docker", "Dedicated tab with formatted logs & exec"],
              ].map(([t, d]) => (
                <div
                  key={t}
                  className="rounded-xl border border-zinc-200 bg-white px-3 py-3 shadow-xs dark:border-zinc-800 dark:bg-zinc-900"
                >
                  <p className="text-xs font-semibold text-zinc-900 dark:text-zinc-100">{t}</p>
                  <p className="mt-1 text-[11px] leading-snug text-zinc-500 dark:text-zinc-400">{d}</p>
                </div>
              ))}
            </div>
          </div>
        </main>
      </div>
    );
  }

  return (
    <div className="flex h-screen flex-col overflow-hidden bg-zinc-100 dark:bg-black">
      {/* Top Header */}
      <header className="flex min-h-14 shrink-0 flex-wrap items-center justify-between gap-2 border-b border-zinc-200 bg-white px-3 py-2 sm:px-4 sm:py-2.5 dark:border-zinc-800 dark:bg-zinc-900">
        <div className="flex min-w-0 items-center gap-2 sm:gap-3">
          <div className="flex items-center gap-2">
            <span className="flex h-7 w-7 shrink-0 items-center justify-center rounded-md bg-accent text-white">
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden>
                <polyline points="4 17 10 11 4 5" />
                <line x1="12" y1="19" x2="20" y2="19" />
              </svg>
            </span>
            <span className="hidden font-semibold text-sm text-zinc-900 sm:inline dark:text-zinc-100">
              Console
            </span>
          </div>

          <div className="hidden h-4 w-px bg-zinc-200 sm:block dark:bg-zinc-800" />

          {/* Connection badge */}
          <span className="flex min-w-0 max-w-[150px] items-center gap-1.5 sm:max-w-none sm:gap-2">
            <span className="h-1.5 w-1.5 shrink-0 rounded-full bg-emerald-500 animate-pulse" title="Connected" />
            <span className="truncate font-mono text-xs text-zinc-700 dark:text-zinc-300">
              {connInfo.username}@{connInfo.host}
              {connInfo.port !== 22 ? `:${connInfo.port}` : ""}
            </span>
          </span>
        </div>

        {/* Right-aligned View Switcher and Disconnect */}
        <div className="flex items-center gap-2 sm:gap-3">
          {/* Primary View Switcher: Terminals vs Docker */}
          <div className="flex items-center rounded-lg border border-zinc-200 bg-zinc-100/80 p-0.5 dark:border-zinc-800 dark:bg-zinc-950">
            <button
              onClick={() => setCurrentView("terminals")}
              className={`flex items-center gap-1 sm:gap-1.5 rounded-md px-2.5 py-1 sm:px-3 sm:py-1.5 text-xs font-medium transition-colors ${
                currentView === "terminals"
                  ? "bg-white text-zinc-900 shadow-xs dark:bg-zinc-800 dark:text-zinc-100"
                  : "text-zinc-500 hover:text-zinc-900 dark:text-zinc-400 dark:hover:text-zinc-200"
              }`}
            >
              <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
                <polyline points="4 17 10 11 4 5" />
                <line x1="12" y1="19" x2="20" y2="19" />
              </svg>
              <span>Terminals</span>
              <span className={`ml-0.5 rounded-full px-1.5 py-0.2 font-mono text-[10px] ${
                currentView === "terminals" ? "bg-accent/15 text-accent" : "bg-zinc-200 dark:bg-zinc-800 text-zinc-600 dark:text-zinc-400"
              }`}>
                {shells.length}
              </span>
            </button>

            <button
              onClick={() => setCurrentView("docker")}
              className={`flex items-center gap-1 sm:gap-1.5 rounded-md px-2.5 py-1 sm:px-3 sm:py-1.5 text-xs font-medium transition-colors ${
                currentView === "docker"
                  ? "bg-white text-zinc-900 shadow-xs dark:bg-zinc-800 dark:text-zinc-100"
                  : "text-zinc-500 hover:text-zinc-900 dark:text-zinc-400 dark:hover:text-zinc-200"
              }`}
            >
              <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
                <path d="M21 8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16Z" />
                <path d="m3.3 7 8.7 5 8.7-5" />
                <path d="M12 22V12" />
              </svg>
              <span>Docker</span>
            </button>
          </div>

          {/* Disconnect Button */}
          <button
            onClick={handleDisconnect}
            className="shrink-0 rounded-md border border-zinc-300 px-2.5 py-1 sm:px-3 sm:py-1.5 text-xs font-medium text-zinc-600 transition-colors hover:bg-zinc-100 dark:border-zinc-700 dark:text-zinc-300 dark:hover:bg-zinc-800"
          >
            Disconnect
          </button>
        </div>
      </header>

      {/* Main Content Area */}
      <div className="flex min-h-0 flex-1 overflow-hidden">
        {currentView === "terminals" ? (
          <div className="flex min-h-0 flex-1 flex-col gap-2 p-2 sm:gap-3 sm:p-3 lg:flex-row">
            {/* Terminal Workspace with Multi-Tab and Split Support */}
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

            {/* Collapsible Sidebar for Metrics */}
            {showMetrics && (
              <aside className="flex w-full shrink-0 flex-col gap-3 overflow-y-auto max-h-72 sm:max-h-80 lg:max-h-none lg:w-80">
                <div className="rounded-xl border border-zinc-200 bg-white p-3 shadow-xs dark:border-zinc-800 dark:bg-zinc-900">
                  <MetricsPanel socket={socket} />
                </div>
              </aside>
            )}
          </div>
        ) : (
          /* Dedicated Docker Containers Tab with Detailed UI */
          <DockerTab socket={socket} onExec={handleExecContainer} />
        )}
      </div>
    </div>
  );
}
