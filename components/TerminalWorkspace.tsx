"use client";

import { useCallback, useMemo, useState } from "react";
import type { SshSocket } from "../lib/ssh-socket";
import type { ShellTab, TerminalLayout } from "../lib/types";
import TerminalView from "./TerminalView";

interface TerminalWorkspaceProps {
  socket: SshSocket;
  shells: ShellTab[];
  activeId: string | null;
  onSelectShell: (id: string) => void;
  onNewShell: () => void;
  onCloseShell: (id: string) => void;
  onRenameShell: (id: string, newTitle: string) => void;
  showMetrics: boolean;
  onToggleMetrics: () => void;
}

export default function TerminalWorkspace({
  socket,
  shells,
  activeId,
  onSelectShell,
  onNewShell,
  onCloseShell,
  onRenameShell,
  showMetrics,
  onToggleMetrics,
}: TerminalWorkspaceProps) {
  const [layout, setLayout] = useState<TerminalLayout>("single");
  const [secondaryId, setSecondaryId] = useState<string | null>(null);
  const [focusedPane, setFocusedPane] = useState<"primary" | "secondary">("primary");

  // Tab renaming state
  const [editingId, setEditingId] = useState<string | null>(null);
  const [editingTitle, setEditingTitle] = useState<string>("");

  // Derive effective secondary ID cleanly without setState in effect
  const effectiveSecondaryId = useMemo(() => {
    if (layout === "single" || shells.length < 2) return null;
    if (secondaryId && secondaryId !== activeId && shells.some((s) => s.id === secondaryId)) {
      return secondaryId;
    }
    const candidate = shells.find((s) => s.id !== activeId);
    return candidate ? candidate.id : null;
  }, [layout, shells, secondaryId, activeId]);

  const handleSetLayout = useCallback(
    (newLayout: TerminalLayout) => {
      if (newLayout !== "single" && shells.length === 1) {
        // Spawning second terminal automatically when splitting if only 1 terminal exists
        onNewShell();
      }
      setLayout(newLayout);
    },
    [shells.length, onNewShell]
  );

  const startRename = (tab: ShellTab, e: React.MouseEvent) => {
    e.stopPropagation();
    setEditingId(tab.id);
    setEditingTitle(tab.title);
  };

  const commitRename = () => {
    if (editingId && editingTitle.trim()) {
      onRenameShell(editingId, editingTitle.trim());
    }
    setEditingId(null);
  };

  const primaryShell = useMemo(() => {
    return shells.find((s) => s.id === activeId) || shells[0] || null;
  }, [shells, activeId]);

  const secondaryShell = useMemo(() => {
    if (layout === "single") return null;
    return shells.find((s) => s.id === effectiveSecondaryId) || null;
  }, [shells, layout, effectiveSecondaryId]);

  // Which shells are currently visible on screen
  const visibleShellIds = useMemo(() => {
    const ids = new Set<string>();
    if (primaryShell) ids.add(primaryShell.id);
    if (secondaryShell) ids.add(secondaryShell.id);
    return ids;
  }, [primaryShell, secondaryShell]);

  if (shells.length === 0) {
    return (
      <div className="flex flex-1 flex-col items-center justify-center gap-3 rounded-lg border border-zinc-200 dark:border-zinc-800/90 bg-white dark:bg-[#0c0e12] p-8 text-center animate-fade-up">
        <div className="font-mono text-sm text-zinc-500">
          # no active terminal sessions
        </div>
        <p className="font-mono text-xs text-zinc-400 dark:text-zinc-500">
          Open a shell session to execute commands on remote host.
        </p>
        <button
          onClick={onNewShell}
          className="mt-2 flex items-center gap-1.5 rounded bg-accent px-3 py-1.5 font-mono text-xs font-semibold text-white transition-colors hover:bg-accent-strong"
        >
          <span>❯</span>
          <span>open host shell</span>
        </button>
      </div>
    );
  }

  return (
    <div className="flex flex-1 min-h-0 flex-col overflow-hidden rounded-lg border border-zinc-200 dark:border-zinc-800/90 bg-white dark:bg-[#0c0e12] animate-fade-up">
      {/* Tab Strip & Window Controls */}
      <div className="flex shrink-0 items-center justify-between border-b border-zinc-200 dark:border-zinc-800/80 bg-zinc-100/90 dark:bg-[#090b10] px-1">
        {/* Terminal Tabs */}
        <div className="flex min-w-0 flex-1 items-center gap-0.5 overflow-x-auto">
          {shells.map((t) => {
            const isPrimary = t.id === activeId;
            const isSecondary = layout !== "single" && t.id === effectiveSecondaryId;
            const isVisible = isPrimary || isSecondary;
            const isEditing = t.id === editingId;

            return (
              <div
                key={t.id}
                onClick={() => {
                  if (focusedPane === "secondary" && layout !== "single") {
                    setSecondaryId(t.id);
                  } else {
                    onSelectShell(t.id);
                  }
                }}
                onDoubleClick={(e) => startRename(t, e)}
                className={`group relative flex shrink-0 cursor-pointer items-center gap-2 border-r border-zinc-200 dark:border-zinc-800/80 px-3 py-2 font-mono text-xs transition-colors ${
                  isVisible
                    ? "bg-white dark:bg-[#0c0e12] text-zinc-900 dark:text-zinc-100 font-medium"
                    : "text-zinc-500 hover:text-zinc-800 dark:text-zinc-400 dark:hover:text-zinc-200 hover:bg-zinc-200/40 dark:hover:bg-zinc-800/40"
                }`}
              >
                {isVisible && (
                  <span
                    className={`absolute inset-x-0 top-0 h-[2px] ${
                      isPrimary ? "bg-accent" : "bg-purple-500"
                    }`}
                  />
                )}

                {/* Status Dot */}
                <span
                  className={`h-1.5 w-1.5 shrink-0 rounded-full ${
                    t.kind === "docker"
                      ? "bg-sky-500"
                      : "bg-emerald-500 animate-pulse"
                  }`}
                />

                {/* Title or Inline Edit Input */}
                {isEditing ? (
                  <input
                    type="text"
                    value={editingTitle}
                    autoFocus
                    onChange={(e) => setEditingTitle(e.target.value)}
                    onKeyDown={(e) => {
                      if (e.key === "Enter") commitRename();
                      if (e.key === "Escape") setEditingId(null);
                    }}
                    onBlur={commitRename}
                    className="w-20 sm:w-28 rounded border border-accent bg-zinc-100 dark:bg-zinc-800 px-1 py-0.5 font-mono text-xs text-zinc-900 dark:text-zinc-100 outline-none"
                  />
                ) : (
                  <span
                    className="max-w-28 sm:max-w-36 truncate font-mono text-xs"
                    title="Double-click to rename"
                  >
                    {t.title}
                  </span>
                )}

                {/* Secondary Pane Indicator */}
                {isSecondary && (
                  <span className="rounded bg-purple-500/10 px-1 font-mono text-[9px] text-purple-400">
                    p2
                  </span>
                )}

                {/* Close Button */}
                <button
                  onClick={(e) => {
                    e.stopPropagation();
                    onCloseShell(t.id);
                  }}
                  aria-label={`Close ${t.title}`}
                  className="rounded p-0.5 text-zinc-400 opacity-60 hover:opacity-100 hover:bg-zinc-200 dark:hover:bg-zinc-800 hover:text-zinc-700 dark:hover:text-zinc-200 transition-opacity"
                  title="Close session"
                >
                  <svg width="10" height="10" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.5" strokeLinecap="round">
                    <path d="M18 6 6 18" />
                    <path d="m6 6 12 12" />
                  </svg>
                </button>
              </div>
            );
          })}

          {/* [+] Add New Terminal Button */}
          <button
            onClick={onNewShell}
            className="flex shrink-0 items-center gap-1 px-2.5 py-2 font-mono text-xs text-zinc-500 hover:text-zinc-800 dark:text-zinc-400 dark:hover:text-zinc-100 transition-colors hover:bg-zinc-200/40 dark:hover:bg-zinc-800/40"
            title="Open new terminal session"
          >
            <span>+</span>
            <span className="hidden sm:inline">term</span>
          </button>
        </div>

        {/* Workspace Toolbar Controls: Split View & Sidebar Toggle */}
        <div className="flex shrink-0 items-center gap-1 px-1 font-mono">
          {/* Layout controls */}
          <div className="hidden sm:flex items-center rounded border border-zinc-300 dark:border-zinc-800/80 bg-zinc-200/50 dark:bg-zinc-900/50 p-0.5">
            <button
              onClick={() => handleSetLayout("single")}
              className={`rounded px-1.5 py-0.5 text-[11px] font-mono transition-colors ${
                layout === "single"
                  ? "bg-white dark:bg-zinc-800 text-zinc-900 dark:text-zinc-100"
                  : "text-zinc-500 dark:text-zinc-400 hover:text-zinc-900 dark:hover:text-zinc-100"
              }`}
              title="Single terminal view"
              aria-label="Single terminal view"
            >
              [1]
            </button>
            <button
              onClick={() => handleSetLayout("split-vertical")}
              className={`rounded px-1.5 py-0.5 text-[11px] font-mono transition-colors ${
                layout === "split-vertical"
                  ? "bg-white dark:bg-zinc-800 text-zinc-900 dark:text-zinc-100"
                  : "text-zinc-500 dark:text-zinc-400 hover:text-zinc-900 dark:hover:text-zinc-100"
              }`}
              title="Split side-by-side (2 columns)"
              aria-label="Split side-by-side"
            >
              [‖]
            </button>
            <button
              onClick={() => handleSetLayout("split-horizontal")}
              className={`rounded px-1.5 py-0.5 text-[11px] font-mono transition-colors ${
                layout === "split-horizontal"
                  ? "bg-white dark:bg-zinc-800 text-zinc-900 dark:text-zinc-100"
                  : "text-zinc-500 dark:text-zinc-400 hover:text-zinc-900 dark:hover:text-zinc-100"
              }`}
              title="Split stacked (2 rows)"
              aria-label="Split stacked"
            >
              [=]
            </button>
          </div>

          {/* Toggle Host Metrics sidebar */}
          <button
            onClick={onToggleMetrics}
            className={`flex items-center gap-1 rounded border px-2 py-1 font-mono text-[11px] transition-colors ${
              showMetrics
                ? "border-accent/40 bg-accent/10 text-accent"
                : "border-zinc-300 dark:border-zinc-800/80 text-zinc-500 dark:text-zinc-400 hover:bg-zinc-200/50 dark:hover:bg-zinc-800/50 hover:text-zinc-900 dark:hover:text-zinc-200"
            }`}
            title="Toggle system metrics"
          >
            <span>#</span>
            <span className="hidden sm:inline">metrics</span>
          </button>
        </div>
      </div>

      {/* Terminal Viewports Container - perfectly matches xterm background with 0 layout shift */}
      <div className="relative flex min-h-0 flex-1 overflow-hidden bg-white dark:bg-[#0c0e12]">
        {layout === "single" ? (
          /* Single Window Layout */
          <div className="relative h-full w-full">
            {shells.map((t) => (
              <div
                key={t.id}
                className={`absolute inset-0 ${
                  t.id === activeId ? "visible z-10" : "invisible pointer-events-none z-0"
                }`}
                aria-hidden={t.id !== activeId}
              >
                <TerminalView
                  socket={socket}
                  shellId={t.id}
                  kind={t.kind}
                  container={t.container}
                  active={t.id === activeId}
                />
              </div>
            ))}
          </div>
        ) : (
          /* Split Multi-Window Layout (Vertical or Horizontal) */
          <div
            className={`flex h-full w-full gap-1 p-1 ${
              layout === "split-vertical" ? "flex-row" : "flex-col"
            }`}
          >
            {/* Primary Pane */}
            <div
              onClick={() => setFocusedPane("primary")}
              className={`flex flex-1 min-h-0 min-w-0 flex-col overflow-hidden rounded border transition-colors ${
                focusedPane === "primary"
                  ? "border-accent/70"
                  : "border-zinc-300 dark:border-zinc-800 hover:border-zinc-400 dark:hover:border-zinc-700"
              }`}
            >
              {/* Pane Subheader */}
              <div className="flex shrink-0 items-center justify-between border-b border-zinc-200 dark:border-zinc-800 bg-zinc-100 dark:bg-[#07090d] px-2.5 py-1 font-mono text-[11px]">
                <div className="flex items-center gap-2">
                  <span className="h-1.5 w-1.5 rounded-full bg-emerald-500 animate-pulse" />
                  <span className="font-semibold text-zinc-800 dark:text-zinc-200">
                    {primaryShell?.title || "pane-1"}
                  </span>
                </div>
                <div className="flex items-center gap-1">
                  <select
                    value={activeId || ""}
                    onChange={(e) => onSelectShell(e.target.value)}
                    className="rounded border border-zinc-300 dark:border-zinc-800 bg-white dark:bg-zinc-900 px-1.5 py-0.5 font-mono text-[10px] text-zinc-700 dark:text-zinc-300 outline-none"
                  >
                    {shells.map((s) => (
                      <option key={s.id} value={s.id}>
                        {s.title}
                      </option>
                    ))}
                  </select>
                  <button
                    onClick={() => setLayout("single")}
                    className="rounded px-1 text-zinc-400 hover:text-zinc-100 hover:bg-zinc-800"
                    title="Maximize pane"
                  >
                    [max]
                  </button>
                </div>
              </div>

              {/* Primary Viewport */}
              <div className="relative min-h-0 flex-1 bg-white dark:bg-[#0c0e12]">
                {shells.map((t) => (
                  <div
                    key={`p-${t.id}`}
                    className={`absolute inset-0 ${
                      t.id === activeId ? "visible z-10" : "invisible pointer-events-none z-0"
                    }`}
                    aria-hidden={t.id !== activeId}
                  >
                    {visibleShellIds.has(t.id) && t.id === activeId && (
                      <TerminalView
                        socket={socket}
                        shellId={t.id}
                        kind={t.kind}
                        container={t.container}
                        active={true}
                      />
                    )}
                  </div>
                ))}
              </div>
            </div>

            {/* Secondary Pane */}
            <div
              onClick={() => setFocusedPane("secondary")}
              className={`flex flex-1 min-h-0 min-w-0 flex-col overflow-hidden rounded border transition-colors ${
                focusedPane === "secondary"
                  ? "border-accent/70"
                  : "border-zinc-300 dark:border-zinc-800 hover:border-zinc-400 dark:hover:border-zinc-700"
              }`}
            >
              {/* Pane Subheader */}
              <div className="flex shrink-0 items-center justify-between border-b border-zinc-200 dark:border-zinc-800 bg-zinc-100 dark:bg-[#07090d] px-2.5 py-1 font-mono text-[11px]">
                <div className="flex items-center gap-2">
                  <span className="h-1.5 w-1.5 rounded-full bg-purple-500" />
                  <span className="font-semibold text-zinc-800 dark:text-zinc-200">
                    {secondaryShell?.title || "pane-2"}
                  </span>
                </div>
                <div className="flex items-center gap-1">
                  <select
                    value={effectiveSecondaryId || ""}
                    onChange={(e) => setSecondaryId(e.target.value)}
                    className="rounded border border-zinc-300 dark:border-zinc-800 bg-white dark:bg-zinc-900 px-1.5 py-0.5 font-mono text-[10px] text-zinc-700 dark:text-zinc-300 outline-none"
                  >
                    {shells.map((s) => (
                      <option key={s.id} value={s.id}>
                        {s.title}
                      </option>
                    ))}
                  </select>
                  <button
                    onClick={() => {
                      if (effectiveSecondaryId) onSelectShell(effectiveSecondaryId);
                      setLayout("single");
                    }}
                    className="rounded px-1 text-zinc-400 hover:text-zinc-100 hover:bg-zinc-800"
                    title="Maximize pane"
                  >
                    [max]
                  </button>
                </div>
              </div>

              {/* Secondary Viewport */}
              <div className="relative min-h-0 flex-1 bg-white dark:bg-[#0c0e12]">
                {secondaryShell ? (
                  <TerminalView
                    key={`s-${secondaryShell.id}`}
                    socket={socket}
                    shellId={secondaryShell.id}
                    kind={secondaryShell.kind}
                    container={secondaryShell.container}
                    active={true}
                  />
                ) : (
                  <div className="flex h-full flex-col items-center justify-center gap-2 font-mono text-zinc-500 text-xs">
                    <p># no session in pane 2</p>
                    <button
                      onClick={onNewShell}
                      className="rounded bg-zinc-200 dark:bg-zinc-800 px-2 py-1 text-zinc-800 dark:text-zinc-300 hover:bg-zinc-300 dark:hover:bg-zinc-700"
                    >
                      [+ open terminal]
                    </button>
                  </div>
                )}
              </div>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
