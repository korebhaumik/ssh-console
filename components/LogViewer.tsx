"use client";

import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import type { SshSocket } from "../lib/ssh-socket";
import type { ContainerInfo, LogLevel, ParsedLogLine } from "../lib/types";

interface LogViewerProps {
  socket: SshSocket;
  container: ContainerInfo;
  onClose?: () => void;
  onExec?: (c: ContainerInfo) => void;
}

const ISO_TIMESTAMP_RE =
  /^(\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d+)?(?:Z|[+-]\d{2}:\d{2}))\s+(.*)$/;

const ANSI_REGEX = /\x1b\[([0-9;]*)m/g;

function stripAnsi(text: string): string {
  return text.replace(ANSI_REGEX, "");
}

// Convert ANSI escape sequences to styled spans
function renderAnsi(text: string) {
  const parts: { text: string; className: string }[] = [];
  let lastIndex = 0;
  let currentClass = "";

  const colorMap: Record<string, string> = {
    "30": "text-zinc-500",
    "31": "text-red-400 font-medium",
    "32": "text-emerald-400",
    "33": "text-amber-400",
    "34": "text-sky-400",
    "35": "text-purple-400",
    "36": "text-cyan-400",
    "37": "text-zinc-200",
    "90": "text-zinc-500",
    "91": "text-red-400",
    "92": "text-emerald-400",
    "93": "text-amber-400",
    "94": "text-sky-400",
    "95": "text-purple-400",
    "96": "text-cyan-400",
    "97": "text-zinc-100",
    "1": "font-bold",
    "2": "opacity-70",
    "3": "italic",
    "4": "underline",
  };

  let match: RegExpExecArray | null;
  const regex = new RegExp(ANSI_REGEX.source, "g");

  while ((match = regex.exec(text)) !== null) {
    if (match.index > lastIndex) {
      parts.push({
        text: text.slice(lastIndex, match.index),
        className: currentClass,
      });
    }
    const codes = match[1].split(";");
    for (const code of codes) {
      if (code === "" || code === "0") {
        currentClass = "";
      } else if (colorMap[code]) {
        currentClass = `${currentClass} ${colorMap[code]}`.trim();
      }
    }
    lastIndex = regex.lastIndex;
  }

  if (lastIndex < text.length) {
    parts.push({
      text: text.slice(lastIndex),
      className: currentClass,
    });
  }

  if (parts.length === 0) {
    return text;
  }

  return parts.map((part, i) => (
    <span key={i} className={part.className || undefined}>
      {part.text}
    </span>
  ));
}

function detectLogLevel(rawMessage: string, json?: Record<string, unknown> | null): LogLevel {
  if (json) {
    const l = String(json.level || json.severity || json.log_level || "").toLowerCase();
    if (/err|fatal|panic|crit|fail/.test(l)) return "error";
    if (/warn/.test(l)) return "warn";
    if (/info|notice/.test(l)) return "info";
    if (/debug|trace|verb/.test(l)) return "debug";
  }

  const clean = stripAnsi(rawMessage);
  if (/(?:^|\s|\[|\()(?:error|err|fatal|panic|crit|critical|exception|failed|failure)(?:\]|\)|\:|\s|$)/i.test(clean)) {
    return "error";
  }
  if (/(?:^|\s|\[|\()(?:warn|warning)(?:\]|\)|\:|\s|$)/i.test(clean)) {
    return "warn";
  }
  if (/(?:^|\s|\[|\()(?:info|notice)(?:\]|\)|\:|\s|$)/i.test(clean)) {
    return "info";
  }
  if (/(?:^|\s|\[|\()(?:debug|trace|verbose)(?:\]|\)|\:|\s|$)/i.test(clean)) {
    return "debug";
  }
  if (/(?:^|\s|\[|\()(?:ready|success|listening|ok)(?:\]|\)|\:|\s|$)/i.test(clean)) {
    return "success";
  }
  return "unknown";
}

function parseLogLine(line: string, index: number): ParsedLogLine {
  let timestamp: string | undefined;
  let message = line;

  const tsMatch = line.match(ISO_TIMESTAMP_RE);
  if (tsMatch) {
    timestamp = tsMatch[1];
    message = tsMatch[2];
  }

  let jsonPayload: Record<string, unknown> | null = null;
  const cleanMsg = stripAnsi(message).trim();
  if (cleanMsg.startsWith("{") && cleanMsg.endsWith("}")) {
    try {
      const parsed = JSON.parse(cleanMsg);
      if (parsed && typeof parsed === "object" && !Array.isArray(parsed)) {
        jsonPayload = parsed;
      }
    } catch {
      // not json
    }
  }

  const level = detectLogLevel(message, jsonPayload);

  return {
    id: index,
    raw: line,
    timestamp,
    level,
    message,
    jsonPayload,
  };
}

// Formats short time for readability: HH:mm:ss.SSS
function formatShortTime(isoStr: string): string {
  try {
    const d = new Date(isoStr);
    if (isNaN(d.getTime())) return isoStr.slice(11, 23);
    const pad = (n: number, z = 2) => String(n).padStart(z, "0");
    return `${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())}.${pad(
      d.getMilliseconds(),
      3
    )}`;
  } catch {
    return isoStr.slice(11, 23);
  }
}

// Pretty prints JSON with syntax styling
function JsonViewer({ data }: { data: Record<string, unknown> }) {
  const jsonString = JSON.stringify(data, null, 2);
  const highlighted = useMemo(() => {
    return jsonString.split("\n").map((line, idx) => {
      // Color keys and values
      const keyMatch = line.match(/^(\s*)(".*?")(\s*:\s*)(.*)$/);
      if (keyMatch) {
        const [, indent, key, colon, value] = keyMatch;
        let valueSpan = <span className="text-zinc-300">{value}</span>;
        if (value.startsWith('"')) {
          valueSpan = <span className="text-emerald-400">{value}</span>;
        } else if (/^(true|false)$/.test(value.replace(/,$/, ""))) {
          valueSpan = <span className="text-purple-400 font-semibold">{value}</span>;
        } else if (/^-?\d+(\.\d+)?$/.test(value.replace(/,$/, ""))) {
          valueSpan = <span className="text-amber-400">{value}</span>;
        } else if (/^null,?$/.test(value)) {
          valueSpan = <span className="text-zinc-500 italic">{value}</span>;
        }
        return (
          <div key={idx} className="font-mono text-[11px] leading-relaxed">
            <span className="whitespace-pre">{indent}</span>
            <span className="text-sky-400 font-medium">{key}</span>
            <span className="text-zinc-500">{colon}</span>
            {valueSpan}
          </div>
        );
      }
      return (
        <div key={idx} className="font-mono text-[11px] leading-relaxed text-zinc-400">
          <span className="whitespace-pre">{line}</span>
        </div>
      );
    });
  }, [jsonString]);

  return (
    <div className="mt-1 rounded-md border border-zinc-800/80 bg-zinc-950/70 p-2 text-left">
      {highlighted}
    </div>
  );
}

export default function LogViewer({
  socket,
  container,
  onClose,
  onExec,
}: LogViewerProps) {
  const [logsText, setLogsText] = useState<string>("");
  const [loading, setLoading] = useState(true);
  const [refreshing, setRefreshing] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // Controls
  const [tail, setTail] = useState<number>(500);
  const [timestamps, setTimestamps] = useState<boolean>(true);
  const [autoScroll, setAutoScroll] = useState<boolean>(true);
  const [autoRefresh, setAutoRefresh] = useState<boolean>(true);
  const [searchQuery, setSearchQuery] = useState<string>("");
  const [levelFilter, setLevelFilter] = useState<LogLevel | "all">("all");
  const [wrapLines, setWrapLines] = useState<boolean>(false);
  const [showLineNumbers, setShowLineNumbers] = useState<boolean>(true);
  const [expandedJson, setExpandedJson] = useState<Set<number>>(new Set());
  const [copied, setCopied] = useState(false);

  // Time range controls
  const [timePreset, setTimePreset] = useState<string>("all");
  const [sinceTime, setSinceTime] = useState<string>("");
  const [untilTime, setUntilTime] = useState<string>("");
  const [activeSince, setActiveSince] = useState<string | undefined>(undefined);
  const [activeUntil, setActiveUntil] = useState<string | undefined>(undefined);
  const [showTimePicker, setShowTimePicker] = useState<boolean>(false);
  const timePickerRef = useRef<HTMLDivElement>(null);

  const scrollRef = useRef<HTMLDivElement>(null);
  const isUserScrollingRef = useRef(false);

  // Close time picker on click outside
  useEffect(() => {
    const handleClickOutside = (e: MouseEvent) => {
      if (
        timePickerRef.current &&
        !timePickerRef.current.contains(e.target as Node)
      ) {
        setShowTimePicker(false);
      }
    };
    if (showTimePicker) {
      document.addEventListener("mousedown", handleClickOutside);
    }
    return () => {
      document.removeEventListener("mousedown", handleClickOutside);
    };
  }, [showTimePicker]);

  const fetchLogs = useCallback(
    async (mode: "initial" | "manual" | "poll" = "poll") => {
      if (mode === "manual") setRefreshing(true);
      try {
        const res = await socket.getDockerLogs(container.id, {
          tail,
          timestamps,
          since: activeSince,
          until: activeUntil,
        });
        setLogsText(res.output);
        setError(null);
      } catch (err) {
        setError(err instanceof Error ? err.message : "Failed to load container logs.");
      } finally {
        setLoading(false);
        if (mode === "manual") setRefreshing(false);
      }
    },
    [socket, container.id, tail, timestamps, activeSince, activeUntil]
  );

  const applyPreset = (preset: string) => {
    setTimePreset(preset);
    if (preset === "all") {
      setActiveSince(undefined);
      setActiveUntil(undefined);
      setSinceTime("");
      setUntilTime("");
    } else if (preset !== "custom") {
      setActiveSince(preset);
      setActiveUntil(undefined);
      setSinceTime("");
      setUntilTime("");
    }
    setShowTimePicker(false);
  };

  const applyCustomRange = () => {
    if (!sinceTime && !untilTime) {
      applyPreset("all");
      return;
    }
    setTimePreset("custom");
    let s: string | undefined = undefined;
    let u: string | undefined = undefined;
    if (sinceTime) {
      const d = new Date(sinceTime);
      s = !isNaN(d.getTime()) ? d.toISOString() : sinceTime;
    }
    if (untilTime) {
      const d = new Date(untilTime);
      u = !isNaN(d.getTime()) ? d.toISOString() : untilTime;
    }
    setActiveSince(s);
    setActiveUntil(u);
    setShowTimePicker(false);
  };

  const clearTimeRange = () => {
    setTimePreset("all");
    setActiveSince(undefined);
    setActiveUntil(undefined);
    setSinceTime("");
    setUntilTime("");
    setShowTimePicker(false);
  };

  const timeRangeLabel = useMemo(() => {
    if (timePreset === "all" && !activeSince && !activeUntil) return "All Time";
    if (timePreset === "5m") return "Last 5m";
    if (timePreset === "15m") return "Last 15m";
    if (timePreset === "30m") return "Last 30m";
    if (timePreset === "1h") return "Last 1h";
    if (timePreset === "6h") return "Last 6h";
    if (timePreset === "12h") return "Last 12h";
    if (timePreset === "24h") return "Last 24h";
    if (timePreset === "7d") return "Last 7d";
    if (activeSince || activeUntil) {
      const sStr = activeSince
        ? activeSince.length > 16
          ? activeSince.slice(5, 16).replace("T", " ")
          : activeSince
        : "start";
      const uStr = activeUntil
        ? activeUntil.length > 16
          ? activeUntil.slice(5, 16).replace("T", " ")
          : activeUntil
        : "now";
      return `${sStr} → ${uStr}`;
    }
    return "Time Range";
  }, [timePreset, activeSince, activeUntil]);

  // Initial load and tail/timestamp change
  useEffect(() => {
    let active = true;
    void (async () => {
      if (active) await fetchLogs("initial");
    })();
    return () => {
      active = false;
    };
  }, [fetchLogs]);

  // Auto-refresh interval (3 seconds)
  useEffect(() => {
    if (!autoRefresh) return;
    const interval = setInterval(() => {
      fetchLogs("poll");
    }, 3000);
    return () => clearInterval(interval);
  }, [autoRefresh, fetchLogs]);

  // Parse lines
  const parsedLines = useMemo(() => {
    if (!logsText) return [];
    const rawLines = logsText.split("\n");
    // Ignore trailing empty line if present
    if (rawLines.length > 0 && rawLines[rawLines.length - 1] === "") {
      rawLines.pop();
    }
    return rawLines.map((line, index) => parseLogLine(line, index + 1));
  }, [logsText]);

  // Counts by log level for quick badges
  const levelCounts = useMemo(() => {
    const counts = { error: 0, warn: 0, info: 0, debug: 0, total: parsedLines.length };
    for (const line of parsedLines) {
      if (line.level === "error") counts.error++;
      else if (line.level === "warn") counts.warn++;
      else if (line.level === "info") counts.info++;
      else if (line.level === "debug") counts.debug++;
    }
    return counts;
  }, [parsedLines]);

  // Filtered lines
  const filteredLines = useMemo(() => {
    let lines = parsedLines;
    if (levelFilter !== "all") {
      lines = lines.filter((l) => l.level === levelFilter);
    }
    if (searchQuery.trim()) {
      const q = searchQuery.toLowerCase();
      lines = lines.filter((l) => l.raw.toLowerCase().includes(q));
    }
    return lines;
  }, [parsedLines, levelFilter, searchQuery]);

  // Handle auto-scroll to bottom
  useEffect(() => {
    if (autoScroll && scrollRef.current && !isUserScrollingRef.current) {
      scrollRef.current.scrollTop = scrollRef.current.scrollHeight;
    }
  }, [filteredLines, autoScroll]);

  // Track if user manually scrolled up
  const handleScroll = () => {
    if (!scrollRef.current) return;
    const { scrollTop, scrollHeight, clientHeight } = scrollRef.current;
    const atBottom = scrollHeight - scrollTop - clientHeight < 40;
    if (atBottom) {
      isUserScrollingRef.current = false;
    } else {
      isUserScrollingRef.current = true;
    }
  };

  const toggleJsonExpand = (id: number) => {
    setExpandedJson((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  };

  const handleCopyLogs = async () => {
    try {
      await navigator.clipboard.writeText(logsText);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } catch {
      // fallback
    }
  };

  const handleDownloadLogs = () => {
    const blob = new Blob([logsText], { type: "text/plain;charset=utf-8" });
    const url = URL.createObjectURL(blob);
    const link = document.createElement("a");
    link.href = url;
    link.download = `${container.name || container.shortId}-logs.log`;
    link.click();
    URL.revokeObjectURL(url);
  };

  return (
    <div className="flex h-full flex-col overflow-hidden rounded-xl border border-zinc-200 bg-zinc-900 text-zinc-100 shadow-xl dark:border-zinc-800">
      {/* Header */}
      <div className="flex shrink-0 flex-wrap items-center justify-between gap-2.5 sm:gap-3 border-b border-zinc-800 bg-zinc-950/80 px-3 sm:px-4 py-2 sm:py-3 backdrop-blur-sm">
        <div className="flex min-w-0 items-center gap-2.5 sm:gap-3">
          <span className="flex h-7 w-7 sm:h-8 sm:w-8 shrink-0 items-center justify-center rounded-lg bg-accent/20 text-accent">
            <svg
              width="15"
              height="15"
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
          <div className="min-w-0">
            <div className="flex flex-wrap items-center gap-1.5 sm:gap-2">
              <h3 className="truncate font-mono text-xs sm:text-sm font-semibold text-zinc-100">
                {container.name || container.shortId}
              </h3>
              <span className="rounded bg-zinc-800 px-1.5 py-0.5 font-mono text-[10px] text-zinc-400">
                {container.shortId}
              </span>
              <span
                className={`inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[10px] font-medium ${
                  container.state === "running" || container.status.toLowerCase().startsWith("up")
                    ? "bg-emerald-500/10 text-emerald-400 border border-emerald-500/20"
                    : "bg-zinc-800 text-zinc-400"
                }`}
              >
                <span className="h-1.5 w-1.5 rounded-full bg-emerald-400 animate-pulse" />
                {container.status || "running"}
              </span>
              {container.cpuPct && (
                <span className="hidden sm:inline-flex items-center gap-1 rounded bg-zinc-800/80 px-2 py-0.5 font-mono text-[10px] text-zinc-300 border border-zinc-700/50">
                  <span className="text-zinc-500">CPU:</span>
                  <span className="font-semibold text-zinc-200">{container.cpuPct}</span>
                </span>
              )}
              {container.memUsage && (
                <span className="hidden sm:inline-flex items-center gap-1 rounded bg-zinc-800/80 px-2 py-0.5 font-mono text-[10px] text-zinc-300 border border-zinc-700/50">
                  <span className="text-zinc-500">MEM:</span>
                  <span className="font-semibold text-zinc-200">{container.memUsage}</span>
                </span>
              )}
            </div>
            <p className="truncate font-mono text-[10px] sm:text-[11px] text-zinc-400">
              {container.image}
            </p>
          </div>
        </div>

        <div className="flex items-center gap-1.5 sm:gap-2">
          {onExec && (
            <button
              onClick={() => onExec(container)}
              className="flex items-center gap-1.5 rounded-md border border-accent/40 bg-accent/10 px-2 sm:px-2.5 py-1 sm:py-1.5 text-xs font-medium text-accent transition-colors hover:bg-accent/20"
              title="Open interactive terminal in container"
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
                aria-hidden
              >
                <polyline points="4 17 10 11 4 5" />
                <line x1="12" y1="19" x2="20" y2="19" />
              </svg>
              <span>Exec</span>
            </button>
          )}

          <button
            onClick={handleCopyLogs}
            disabled={!logsText}
            className="flex items-center gap-1 rounded-md border border-zinc-700 bg-zinc-800/80 px-2 sm:px-2.5 py-1 sm:py-1.5 text-xs text-zinc-300 transition-colors hover:bg-zinc-700 disabled:opacity-40"
            title="Copy logs to clipboard"
          >
            {copied ? (
              <>
                <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.5" strokeLinecap="round" strokeLinejoin="round" className="text-emerald-400">
                  <polyline points="20 6 9 17 4 12" />
                </svg>
                <span className="text-emerald-400">Copied</span>
              </>
            ) : (
              <>
                <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
                  <rect width="14" height="14" x="8" y="8" rx="2" ry="2" />
                  <path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2" />
                </svg>
                <span className="hidden sm:inline">Copy</span>
              </>
            )}
          </button>

          <button
            onClick={handleDownloadLogs}
            disabled={!logsText}
            className="flex items-center gap-1 rounded-md border border-zinc-700 bg-zinc-800/80 px-2 sm:px-2.5 py-1 sm:py-1.5 text-xs text-zinc-300 transition-colors hover:bg-zinc-700 disabled:opacity-40"
            title="Download log file"
          >
            <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
              <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
              <polyline points="7 10 12 15 17 10" />
              <line x1="12" y1="15" x2="12" y2="3" />
            </svg>
            <span className="hidden sm:inline">Download</span>
          </button>

          {onClose && (
            <button
              onClick={onClose}
              className="rounded-md p-1 sm:p-1.5 text-zinc-400 transition-colors hover:bg-zinc-800 hover:text-zinc-200"
              aria-label="Close logs"
            >
              <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
                <path d="M18 6 6 18" />
                <path d="m6 6 12 12" />
              </svg>
            </button>
          )}
        </div>
      </div>

      {/* Toolbar / Filters */}
      <div className="flex shrink-0 flex-wrap items-center justify-between gap-2.5 border-b border-zinc-800/80 bg-zinc-950/40 px-3 sm:px-4 py-2 text-xs">
        {/* Search */}
        <div className="flex min-w-0 w-full sm:w-auto flex-1 items-center gap-2">
          <div className="relative flex-1 max-w-sm">
            <svg
              width="13"
              height="13"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth="2"
              strokeLinecap="round"
              strokeLinejoin="round"
              className="absolute left-2.5 top-1/2 -translate-y-1/2 text-zinc-500"
            >
              <circle cx="11" cy="11" r="8" />
              <path d="m21 21-4.3-4.3" />
            </svg>
            <input
              type="text"
              placeholder="Search container logs…"
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
              className="w-full rounded-md border border-zinc-800 bg-zinc-900 py-1.5 pl-8 pr-7 text-xs text-zinc-100 placeholder-zinc-500 outline-none focus:border-accent"
            />
            {searchQuery && (
              <button
                onClick={() => setSearchQuery("")}
                className="absolute right-2 top-1/2 -translate-y-1/2 text-zinc-500 hover:text-zinc-300"
              >
                ✕
              </button>
            )}
          </div>

          {/* Level Filter Buttons */}
          <div className="flex items-center gap-1">
            <button
              onClick={() => setLevelFilter("all")}
              className={`rounded px-2 py-1 text-[11px] font-medium transition-colors ${
                levelFilter === "all"
                  ? "bg-zinc-700 text-white"
                  : "text-zinc-400 hover:bg-zinc-800/80 hover:text-zinc-200"
              }`}
            >
              All ({levelCounts.total})
            </button>
            {levelCounts.error > 0 && (
              <button
                onClick={() => setLevelFilter("error")}
                className={`rounded px-2 py-1 text-[11px] font-medium transition-colors ${
                  levelFilter === "error"
                    ? "bg-red-500/20 text-red-300 border border-red-500/40"
                    : "text-red-400 hover:bg-red-950/40"
                }`}
              >
                Errors ({levelCounts.error})
              </button>
            )}
            {levelCounts.warn > 0 && (
              <button
                onClick={() => setLevelFilter("warn")}
                className={`rounded px-2 py-1 text-[11px] font-medium transition-colors ${
                  levelFilter === "warn"
                    ? "bg-amber-500/20 text-amber-300 border border-amber-500/40"
                    : "text-amber-400 hover:bg-amber-950/40"
                }`}
              >
                Warnings ({levelCounts.warn})
              </button>
            )}
            {levelCounts.info > 0 && (
              <button
                onClick={() => setLevelFilter("info")}
                className={`rounded px-2 py-1 text-[11px] font-medium transition-colors ${
                  levelFilter === "info"
                    ? "bg-sky-500/20 text-sky-300 border border-sky-500/40"
                    : "text-sky-400 hover:bg-sky-950/40"
                }`}
              >
                Info ({levelCounts.info})
              </button>
            )}
          </div>
        </div>

        {/* View Options & Live Toggle */}
        <div className="flex flex-wrap items-center gap-2 font-mono">
          {/* Time Range Selector */}
          <div className="relative" ref={timePickerRef}>
            <button
              onClick={() => setShowTimePicker((prev) => !prev)}
              className={`flex items-center gap-1.5 rounded px-2 py-1 text-[11px] transition-colors ${
                activeSince || activeUntil || timePreset !== "all"
                  ? "bg-accent/20 text-accent border border-accent/40 font-medium"
                  : "bg-zinc-900 text-zinc-300 border border-zinc-800 hover:bg-zinc-800"
              }`}
              title="Filter logs by date / timestamp range"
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
                <circle cx="12" cy="12" r="10" />
                <polyline points="12 6 12 12 16 14" />
              </svg>
              <span>{timeRangeLabel}</span>
              <svg
                width="9"
                height="9"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                strokeWidth="2"
                strokeLinecap="round"
                strokeLinejoin="round"
                className={showTimePicker ? "rotate-180" : ""}
              >
                <polyline points="6 9 12 15 18 9" />
              </svg>
            </button>

            {/* Time Range Popover Dropdown */}
            {showTimePicker && (
              <div className="absolute right-0 top-full z-50 mt-1.5 w-[calc(100vw-2rem)] max-w-xs sm:w-80 rounded-xl border border-zinc-700 bg-zinc-950 p-3.5 shadow-2xl backdrop-blur-md">
                <div className="flex items-center justify-between border-b border-zinc-800 pb-2 text-[11px] font-medium text-zinc-300">
                  <span className="flex items-center gap-1.5">
                    <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
                      <circle cx="12" cy="12" r="10" />
                      <polyline points="12 6 12 12 16 14" />
                    </svg>
                    Timestamp Range
                  </span>
                  {(activeSince || activeUntil || timePreset !== "all") && (
                    <button
                      onClick={clearTimeRange}
                      className="text-[10px] text-accent hover:underline"
                    >
                      Reset to All
                    </button>
                  )}
                </div>

                {/* Preset Pills */}
                <div className="mt-2.5">
                  <span className="text-[10px] font-semibold tracking-wider text-zinc-500 uppercase">
                    Quick Presets
                  </span>
                  <div className="mt-1.5 grid grid-cols-3 gap-1">
                    {[
                      { id: "all", label: "All Time" },
                      { id: "5m", label: "Last 5m" },
                      { id: "15m", label: "Last 15m" },
                      { id: "30m", label: "Last 30m" },
                      { id: "1h", label: "Last 1h" },
                      { id: "6h", label: "Last 6h" },
                      { id: "12h", label: "Last 12h" },
                      { id: "24h", label: "Last 24h" },
                      { id: "7d", label: "Last 7d" },
                    ].map((p) => (
                      <button
                        key={p.id}
                        onClick={() => applyPreset(p.id)}
                        className={`rounded px-1.5 py-1 text-[10px] font-medium transition-colors ${
                          timePreset === p.id && !activeUntil
                            ? "bg-accent text-white font-semibold"
                            : "bg-zinc-900 text-zinc-400 hover:bg-zinc-800 hover:text-zinc-200 border border-zinc-800/80"
                        }`}
                      >
                        {p.label}
                      </button>
                    ))}
                  </div>
                </div>

                {/* Custom Range Picker */}
                <div className="mt-3 border-t border-zinc-800/80 pt-2.5">
                  <span className="text-[10px] font-semibold tracking-wider text-zinc-500 uppercase">
                    Custom Date Range
                  </span>
                  <div className="mt-2 space-y-2">
                    <div>
                      <label className="mb-0.5 block text-[10px] text-zinc-400">
                        Since (From):
                      </label>
                      <input
                        type="datetime-local"
                        value={sinceTime}
                        onChange={(e) => setSinceTime(e.target.value)}
                        className="w-full rounded border border-zinc-800 bg-zinc-900 px-2 py-1 text-[11px] text-zinc-200 outline-none focus:border-accent"
                      />
                    </div>
                    <div>
                      <label className="mb-0.5 block text-[10px] text-zinc-400">
                        Until (To):
                      </label>
                      <input
                        type="datetime-local"
                        value={untilTime}
                        onChange={(e) => setUntilTime(e.target.value)}
                        className="w-full rounded border border-zinc-800 bg-zinc-900 px-2 py-1 text-[11px] text-zinc-200 outline-none focus:border-accent"
                      />
                    </div>
                    <div className="flex items-center justify-end gap-2 pt-1">
                      <button
                        onClick={clearTimeRange}
                        className="rounded px-2 py-1 text-[10px] text-zinc-400 hover:bg-zinc-900 hover:text-zinc-200"
                      >
                        Clear
                      </button>
                      <button
                        onClick={applyCustomRange}
                        disabled={!sinceTime && !untilTime}
                        className="rounded bg-accent px-2.5 py-1 text-[10px] font-semibold text-white shadow-xs transition-opacity hover:opacity-90 disabled:opacity-40"
                      >
                        Apply Range
                      </button>
                    </div>
                  </div>
                </div>
              </div>
            )}
          </div>

          {/* Tail select */}
          <div className="flex items-center gap-1.5 text-zinc-400">
            <span>Tail:</span>
            <select
              value={tail}
              onChange={(e) => setTail(Number(e.target.value))}
              className="rounded border border-zinc-800 bg-zinc-900 px-1.5 py-1 text-xs text-zinc-200 outline-none focus:border-accent"
            >
              <option value={100}>100</option>
              <option value={250}>250</option>
              <option value={500}>500</option>
              <option value={1000}>1000</option>
              <option value={2000}>2000</option>
            </select>
          </div>

          {/* Timestamps toggle */}
          <button
            onClick={() => setTimestamps(!timestamps)}
            className={`rounded px-2 py-1 text-[11px] transition-colors ${
              timestamps
                ? "bg-zinc-800 text-zinc-200 border border-zinc-700"
                : "text-zinc-500 hover:text-zinc-300"
            }`}
            title="Toggle timestamp display"
          >
            Time
          </button>

          {/* Line Numbers toggle */}
          <button
            onClick={() => setShowLineNumbers(!showLineNumbers)}
            className={`rounded px-2 py-1 text-[11px] transition-colors ${
              showLineNumbers
                ? "bg-zinc-800 text-zinc-200 border border-zinc-700"
                : "text-zinc-500 hover:text-zinc-300"
            }`}
            title="Toggle line numbers"
          >
            #
          </button>

          {/* Wrap toggle */}
          <button
            onClick={() => setWrapLines(!wrapLines)}
            className={`rounded px-2 py-1 text-[11px] transition-colors ${
              wrapLines
                ? "bg-zinc-800 text-zinc-200 border border-zinc-700"
                : "text-zinc-500 hover:text-zinc-300"
            }`}
            title="Toggle line wrapping"
          >
            Wrap
          </button>

          {/* Auto-scroll toggle */}
          <button
            onClick={() => {
              setAutoScroll(!autoScroll);
              if (!autoScroll && scrollRef.current) {
                scrollRef.current.scrollTop = scrollRef.current.scrollHeight;
              }
            }}
            className={`flex items-center gap-1 rounded px-2 py-1 text-[11px] transition-colors ${
              autoScroll
                ? "bg-accent/20 text-accent border border-accent/40"
                : "text-zinc-500 hover:text-zinc-300"
            }`}
            title="Auto-scroll to latest log entries"
          >
            <span className={`h-1.5 w-1.5 rounded-full ${autoScroll ? "bg-accent" : "bg-zinc-600"}`} />
            Follow
          </button>

          {/* Live Refresh toggle */}
          <button
            onClick={() => setAutoRefresh(!autoRefresh)}
            className={`flex items-center gap-1 rounded px-2 py-1 text-[11px] transition-colors ${
              autoRefresh
                ? "bg-emerald-500/20 text-emerald-400 border border-emerald-500/30"
                : "text-zinc-500 hover:text-zinc-300"
            }`}
            title="Live polling every 3 seconds"
          >
            <span className={`h-1.5 w-1.5 rounded-full ${autoRefresh ? "bg-emerald-400 animate-pulse" : "bg-zinc-600"}`} />
            Live
          </button>

          {/* Manual Refresh */}
          <button
            onClick={() => fetchLogs("manual")}
            disabled={refreshing}
            className="rounded border border-zinc-800 bg-zinc-900 p-1.5 text-zinc-400 transition-colors hover:bg-zinc-800 hover:text-zinc-200 disabled:opacity-40"
            title="Refresh logs now"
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
              className={refreshing ? "animate-spin" : ""}
            >
              <path d="M21 12a9 9 0 0 0-9-9 9.75 9.75 0 0 0-6.74 2.74L3 8" />
              <path d="M3 3v5h5" />
              <path d="M3 12a9 9 0 0 0 9 9 9.75 9.75 0 0 0 6.74-2.74L21 16" />
              <path d="M16 16h5v5" />
            </svg>
          </button>
        </div>
      </div>

      {/* Logs View Body */}
      <div
        ref={scrollRef}
        onScroll={handleScroll}
        className="flex-1 overflow-auto bg-[#0a0c10] p-3 font-mono text-[12px] leading-relaxed selection:bg-accent/30 selection:text-white"
      >
        {loading ? (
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
            <p>Fetching container logs…</p>
          </div>
        ) : error ? (
          <div className="flex h-full flex-col items-center justify-center gap-2 p-6 text-center text-red-400">
            <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
              <circle cx="12" cy="12" r="10" />
              <line x1="12" y1="8" x2="12" y2="12" />
              <line x1="12" y1="16" x2="12.01" y2="16" />
            </svg>
            <p>{error}</p>
            <button
              onClick={() => fetchLogs("manual")}
              className="mt-2 rounded bg-zinc-800 px-3 py-1 text-xs text-zinc-200 hover:bg-zinc-700"
            >
              Retry
            </button>
          </div>
        ) : filteredLines.length === 0 ? (
          <div className="flex h-full flex-col items-center justify-center gap-1 text-zinc-500">
            <p>No log entries match your filter.</p>
            {searchQuery && (
              <button
                onClick={() => setSearchQuery("")}
                className="text-xs text-accent underline hover:opacity-80"
              >
                Clear search query
              </button>
            )}
          </div>
        ) : (
          <div className="flex flex-col">
            {filteredLines.map((line) => {
              const isError = line.level === "error";
              const isWarn = line.level === "warn";
              const isInfo = line.level === "info";
              const isDebug = line.level === "debug";
              const isSuccess = line.level === "success";
              const isJsonExpanded = expandedJson.has(line.id);

              return (
                <div
                  key={line.id}
                  className={`group flex items-start gap-2.5 rounded px-1.5 py-0.5 transition-colors hover:bg-zinc-800/40 ${
                    isError
                      ? "bg-red-950/20 text-red-200"
                      : isWarn
                      ? "bg-amber-950/20 text-amber-200"
                      : "text-zinc-300"
                  }`}
                >
                  {/* Line Number */}
                  {showLineNumbers && (
                    <span className="w-8 shrink-0 select-none text-right font-mono text-[10px] text-zinc-600 group-hover:text-zinc-500">
                      {line.id}
                    </span>
                  )}

                  {/* Timestamp */}
                  {timestamps && line.timestamp && (
                    <span
                      className="shrink-0 select-none text-[11px] text-zinc-500"
                      title={line.timestamp}
                    >
                      {formatShortTime(line.timestamp)}
                    </span>
                  )}

                  {/* Log Level Badge */}
                  {line.level !== "unknown" && (
                    <span
                      className={`inline-flex shrink-0 select-none items-center rounded px-1.5 py-0.2 text-[9px] font-semibold uppercase tracking-wider ${
                        isError
                          ? "bg-red-500/20 text-red-400 border border-red-500/30"
                          : isWarn
                          ? "bg-amber-500/20 text-amber-400 border border-amber-500/30"
                          : isInfo
                          ? "bg-sky-500/20 text-sky-400 border border-sky-500/30"
                          : isDebug
                          ? "bg-purple-500/20 text-purple-400 border border-purple-500/30"
                          : isSuccess
                          ? "bg-emerald-500/20 text-emerald-400 border border-emerald-500/30"
                          : "bg-zinc-800 text-zinc-400"
                      }`}
                    >
                      {line.level}
                    </span>
                  )}

                  {/* Message Content */}
                  <div className={`min-w-0 flex-1 ${wrapLines ? "break-words" : "whitespace-pre overflow-x-auto"}`}>
                    {renderAnsi(line.message)}

                    {/* JSON Inspector toggle if line contains JSON */}
                    {line.jsonPayload && (
                      <div className="mt-1">
                        <button
                          onClick={() => toggleJsonExpand(line.id)}
                          className="inline-flex items-center gap-1 rounded bg-zinc-800/80 px-1.5 py-0.5 text-[10px] text-sky-400 hover:bg-zinc-700/80"
                        >
                          <svg
                            width="10"
                            height="10"
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                            strokeWidth="2"
                            strokeLinecap="round"
                            strokeLinejoin="round"
                            className={isJsonExpanded ? "rotate-90" : ""}
                          >
                            <polyline points="9 18 15 12 9 6" />
                          </svg>
                          {isJsonExpanded ? "Hide formatted JSON" : "Format JSON payload"}
                        </button>
                        {isJsonExpanded && <JsonViewer data={line.jsonPayload} />}
                      </div>
                    )}
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </div>

      {/* Footer Info */}
      <div className="flex shrink-0 items-center justify-between border-t border-zinc-800/80 bg-zinc-950/60 px-4 py-1.5 text-[11px] text-zinc-500">
        <div>
          Showing {filteredLines.length} lines {filteredLines.length !== parsedLines.length && `(filtered from ${parsedLines.length})`}
        </div>
        <div className="flex items-center gap-3">
          <span>Esc or Close to exit</span>
        </div>
      </div>
    </div>
  );
}
