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
      <div className="flex flex-1 flex-col items-center justify-center gap-3 p-8 text-center bg-white dark:bg-zinc-900 rounded-xl border border-zinc-200 dark:border-zinc-800">
        <div className="flex h-12 w-12 items-center justify-center rounded-xl bg-accent/10 text-accent">
          <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
            <polyline points="4 17 10 11 4 5" />
            <line x1="12" y1="19" x2="20" y2="19" />
          </svg>
        </div>
        <div>
          <h3 className="text-sm font-semibold text-zinc-900 dark:text-zinc-100">No active terminal sessions</h3>
          <p className="mt-1 text-xs text-zinc-500 dark:text-zinc-400">
            Open a host shell to begin running commands on this machine.
          </p>
        </div>
        <button
          onClick={onNewShell}
          className="mt-2 rounded-lg bg-accent px-4 py-2 text-xs font-medium text-white shadow-xs transition-opacity hover:opacity-90"
        >
          Open Host Shell
        </button>
      </div>
    );
  }

  return (
    <div className="flex flex-1 min-h-0 flex-col overflow-hidden rounded-xl border border-zinc-200 bg-white shadow-xs dark:border-zinc-800 dark:bg-zinc-900">
      {/* Tab Strip & Window Controls */}
      <div className="flex shrink-0 items-center justify-between border-b border-zinc-200 bg-zinc-50/80 px-2 pt-1.5 dark:border-zinc-800 dark:bg-zinc-950/60">
        {/* Terminal Tabs */}
        <div className="flex min-w-0 flex-1 items-center gap-1 overflow-x-auto pr-1 pb-1">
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
                className={`group relative flex shrink-0 cursor-pointer items-center gap-1.5 sm:gap-2 rounded-t-lg px-2.5 py-1.5 sm:px-3 sm:py-2 text-xs transition-colors ${
                  isVisible
                    ? "bg-white font-medium text-zinc-900 shadow-xs dark:bg-zinc-900 dark:text-zinc-100"
                    : "text-zinc-500 hover:bg-zinc-200/50 hover:text-zinc-800 dark:text-zinc-400 dark:hover:bg-zinc-800/60 dark:hover:text-zinc-200"
                }`}
              >
                {isVisible && (
                  <span
                    className={`absolute inset-x-2 top-0 h-0.5 rounded-full ${
                      isPrimary ? "bg-accent" : "bg-purple-500"
                    }`}
                  />
                )}

                {/* Icon */}
                {t.kind === "docker" ? (
                  <svg
                    width="13"
                    height="13"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="2"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    className="shrink-0 text-sky-500"
                    aria-hidden
                  >
                    <path d="M21 8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16Z" />
                    <path d="m3.3 7 8.7 5 8.7-5" />
                    <path d="M12 22V12" />
                  </svg>
                ) : (
                  <svg
                    width="13"
                    height="13"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="2"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    className="shrink-0 text-zinc-500 dark:text-zinc-400"
                    aria-hidden
                  >
                    <polyline points="4 17 10 11 4 5" />
                    <line x1="12" y1="19" x2="20" y2="19" />
                  </svg>
                )}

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
                    className="w-20 sm:w-24 rounded border border-accent bg-zinc-100 px-1 py-0.5 font-mono text-xs text-zinc-900 outline-none dark:bg-zinc-800 dark:text-zinc-100"
                  />
                ) : (
                  <span
                    className="max-w-28 sm:max-w-36 truncate font-mono text-[11px] sm:text-[12px]"
                    title="Double-click to rename"
                  >
                    {t.title}
                  </span>
                )}

                {/* Secondary Pane Indicator */}
                {isSecondary && (
                  <span className="rounded bg-purple-500/10 px-1 font-mono text-[9px] text-purple-500 dark:text-purple-400">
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
                  className="rounded p-0.5 text-zinc-400 opacity-80 sm:opacity-0 transition-opacity hover:bg-zinc-200 hover:text-zinc-700 sm:group-hover:opacity-100 dark:hover:bg-zinc-700 dark:hover:text-zinc-200"
                  title="Close session"
                >
                  <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round">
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
            className="flex shrink-0 items-center gap-1 rounded-md px-2 py-1.5 text-xs font-medium text-zinc-500 transition-colors hover:bg-zinc-200/60 hover:text-zinc-900 dark:text-zinc-400 dark:hover:bg-zinc-800 dark:hover:text-zinc-100"
            title="Open new terminal window"
          >
            <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.5" strokeLinecap="round" strokeLinejoin="round">
              <line x1="12" y1="5" x2="12" y2="19" />
              <line x1="5" y1="12" x2="19" y2="12" />
            </svg>
            <span className="hidden sm:inline">New Terminal</span>
          </button>
        </div>

        {/* Workspace Toolbar Controls: Split View & Sidebar Toggle */}
        <div className="flex shrink-0 items-center gap-1.5 pb-1 pl-1 font-mono">
          {/* Layout controls (hidden on small mobile screens) */}
          <div className="hidden sm:flex items-center rounded-lg border border-zinc-200 bg-zinc-100/80 p-0.5 dark:border-zinc-800 dark:bg-zinc-950">
            <button
              onClick={() => handleSetLayout("single")}
              className={`rounded-md p-1.5 transition-colors ${
                layout === "single"
                  ? "bg-white text-zinc-900 shadow-xs dark:bg-zinc-800 dark:text-zinc-100"
                  : "text-zinc-400 hover:text-zinc-700 dark:hover:text-zinc-200"
              }`}
              title="Single terminal view"
              aria-label="Single terminal view"
            >
              <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
                <rect width="18" height="18" x="3" y="3" rx="2" />
              </svg>
            </button>
            <button
              onClick={() => handleSetLayout("split-vertical")}
              className={`rounded-md p-1.5 transition-colors ${
                layout === "split-vertical"
                  ? "bg-white text-zinc-900 shadow-xs dark:bg-zinc-800 dark:text-zinc-100"
                  : "text-zinc-400 hover:text-zinc-700 dark:hover:text-zinc-200"
              }`}
              title="Split side-by-side (2 columns)"
              aria-label="Split side-by-side"
            >
              <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
                <rect width="18" height="18" x="3" y="3" rx="2" />
                <line x1="12" y1="3" x2="12" y2="21" />
              </svg>
            </button>
            <button
              onClick={() => handleSetLayout("split-horizontal")}
              className={`rounded-md p-1.5 transition-colors ${
                layout === "split-horizontal"
                  ? "bg-white text-zinc-900 shadow-xs dark:bg-zinc-800 dark:text-zinc-100"
                  : "text-zinc-400 hover:text-zinc-700 dark:hover:text-zinc-200"
              }`}
              title="Split stacked (2 rows)"
              aria-label="Split stacked"
            >
              <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
                <rect width="18" height="18" x="3" y="3" rx="2" />
                <line x1="3" y1="12" x2="21" y2="12" />
              </svg>
            </button>
          </div>

          {/* Toggle Host Metrics sidebar */}
          <button
            onClick={onToggleMetrics}
            className={`flex items-center gap-1.5 rounded-lg border px-2 sm:px-2.5 py-1 sm:py-1.5 text-xs font-medium transition-colors ${
              showMetrics
                ? "border-accent/40 bg-accent/10 text-accent"
                : "border-zinc-200 bg-white text-zinc-600 hover:bg-zinc-100 dark:border-zinc-800 dark:bg-zinc-900 dark:text-zinc-400 dark:hover:bg-zinc-800"
            }`}
            title="Toggle system metrics"
          >
            <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
              <line x1="18" y1="20" x2="18" y2="10" />
              <line x1="12" y1="20" x2="12" y2="4" />
              <line x1="6" y1="20" x2="6" y2="14" />
            </svg>
            <span className="hidden sm:inline">Metrics</span>
          </button>
        </div>
      </div>

      {/* Terminal Viewports Container */}
      <div className="relative flex min-h-0 flex-1 overflow-hidden p-1 sm:p-2 bg-[#0c0e12]">
        {layout === "single" ? (
          /* Single Window Layout */
          <div className="relative h-full w-full">
            {shells.map((t) => (
              <div
                key={t.id}
                className={`absolute inset-0 ${t.id === activeId ? "" : "invisible pointer-events-none"}`}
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
            className={`flex h-full w-full gap-2 ${
              layout === "split-vertical" ? "flex-row" : "flex-col"
            }`}
          >
            {/* Primary Pane */}
            <div
              onClick={() => setFocusedPane("primary")}
              className={`flex flex-1 min-h-0 min-w-0 flex-col overflow-hidden rounded-lg border transition-colors ${
                focusedPane === "primary"
                  ? "border-accent/70 shadow-xs"
                  : "border-zinc-800/80 hover:border-zinc-700"
              }`}
            >
              {/* Pane Subheader */}
              <div className="flex shrink-0 items-center justify-between border-b border-zinc-800/80 bg-zinc-950/80 px-3 py-1.5 text-xs">
                <div className="flex items-center gap-2">
                  <span className="h-1.5 w-1.5 rounded-full bg-emerald-500" />
                  <span className="font-mono text-[11px] font-medium text-zinc-200">
                    {primaryShell?.title || "Pane 1"}
                  </span>
                </div>
                <div className="flex items-center gap-1">
                  <select
                    value={activeId || ""}
                    onChange={(e) => onSelectShell(e.target.value)}
                    className="rounded border border-zinc-800 bg-zinc-900 px-1.5 py-0.5 font-mono text-[11px] text-zinc-300 outline-none hover:bg-zinc-800"
                  >
                    {shells.map((s) => (
                      <option key={s.id} value={s.id}>
                        {s.title}
                      </option>
                    ))}
                  </select>
                  <button
                    onClick={() => setLayout("single")}
                    className="rounded p-1 text-zinc-400 hover:bg-zinc-800 hover:text-zinc-200"
                    title="Maximize pane"
                  >
                    <svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
                      <polyline points="15 3 21 3 21 9" />
                      <polyline points="9 21 3 21 3 15" />
                      <line x1="21" y1="3" x2="14" y2="10" />
                      <line x1="3" y1="21" x2="10" y2="14" />
                    </svg>
                  </button>
                </div>
              </div>

              {/* Primary Viewport */}
              <div className="relative min-h-0 flex-1 p-1">
                {shells.map((t) => (
                  <div
                    key={`p-${t.id}`}
                    className={`absolute inset-0 ${t.id === activeId ? "" : "invisible pointer-events-none"}`}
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
              className={`flex flex-1 min-h-0 min-w-0 flex-col overflow-hidden rounded-lg border transition-colors ${
                focusedPane === "secondary"
                  ? "border-accent/70 shadow-xs"
                  : "border-zinc-800/80 hover:border-zinc-700"
              }`}
            >
              {/* Pane Subheader */}
              <div className="flex shrink-0 items-center justify-between border-b border-zinc-800/80 bg-zinc-950/80 px-3 py-1.5 text-xs">
                <div className="flex items-center gap-2">
                  <span className="h-1.5 w-1.5 rounded-full bg-purple-500" />
                  <span className="font-mono text-[11px] font-medium text-zinc-200">
                    {secondaryShell?.title || "Pane 2"}
                  </span>
                </div>
                <div className="flex items-center gap-1">
                  <select
                    value={effectiveSecondaryId || ""}
                    onChange={(e) => setSecondaryId(e.target.value)}
                    className="rounded border border-zinc-800 bg-zinc-900 px-1.5 py-0.5 font-mono text-[11px] text-zinc-300 outline-none hover:bg-zinc-800"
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
                    className="rounded p-1 text-zinc-400 hover:bg-zinc-800 hover:text-zinc-200"
                    title="Maximize pane"
                  >
                    <svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
                      <polyline points="15 3 21 3 21 9" />
                      <polyline points="9 21 3 21 3 15" />
                      <line x1="21" y1="3" x2="14" y2="10" />
                      <line x1="3" y1="21" x2="10" y2="14" />
                    </svg>
                  </button>
                </div>
              </div>

              {/* Secondary Viewport */}
              <div className="relative min-h-0 flex-1 p-1">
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
                  <div className="flex h-full flex-col items-center justify-center gap-2 text-zinc-500 text-xs">
                    <p>No terminal selected for this window.</p>
                    <button
                      onClick={onNewShell}
                      className="rounded bg-zinc-800 px-2.5 py-1 text-zinc-300 hover:bg-zinc-700"
                    >
                      Open New Terminal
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
