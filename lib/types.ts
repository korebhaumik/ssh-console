export interface MemoryInfo {
  total: number;
  used: number;
  free: number;
  available: number;
  pct: number;
}

export interface DiskInfo {
  total: number;
  used: number;
  available: number;
  pct: number;
  mount: string;
}

export interface HostMetrics {
  cpuPct: number;
  cpus: number;
  mem: MemoryInfo | null;
  disk: DiskInfo | null;
  uptimeSec: number;
  load: [number, number, number];
  hostname: string;
  at: number;
}

export interface ContainerInfo {
  id: string;
  shortId: string;
  name: string;
  image: string;
  status: string;
  state: string;
  ports: string;
  cpuPct?: string;
  memUsage?: string;
}

export type DockerResult =
  | { available: true; containers: ContainerInfo[] }
  | { available: false; error: string };

export interface ShellTab {
  id: string;
  title: string;
  kind: "host" | "docker";
  container?: string;
}

export interface ConnectionInfo {
  host: string;
  port: number;
  username: string;
}

export interface SavedProfile {
  id: string;
  name: string;
  host: string;
  port: number;
  username: string;
  authMode: "password" | "key";
  password?: string;
  privateKey?: string;
  passphrase?: string;
  saveCredentials?: boolean;
  updatedAt: number;
}


export type WorkspaceView = "terminals" | "docker";

export type TerminalLayout = "single" | "split-vertical" | "split-horizontal";

export interface DockerLogsOptions {
  tail?: number;
  timestamps?: boolean;
  since?: string;
  until?: string;
}

export interface DockerLogsResult {
  output: string;
  exitCode: number;
}

export type LogLevel = "error" | "warn" | "info" | "debug" | "success" | "unknown";

export interface ParsedLogLine {
  id: number;
  raw: string;
  timestamp?: string;
  level: LogLevel;
  message: string;
  jsonPayload?: Record<string, unknown> | null;
}

export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes < 0) return "—";
  if (bytes === 0) return "0 B";
  const units = ["B", "KB", "MB", "GB", "TB", "PB"];
  const i = Math.min(units.length - 1, Math.floor(Math.log(bytes) / Math.log(1024)));
  const v = bytes / Math.pow(1024, i);
  return `${v >= 100 ? Math.round(v) : Math.round(v * 10) / 10} ${units[i]}`;
}

export function formatUptime(totalSec: number): string {
  if (!Number.isFinite(totalSec) || totalSec < 0) return "—";
  const d = Math.floor(totalSec / 86400);
  const h = Math.floor((totalSec % 86400) / 3600);
  const m = Math.floor((totalSec % 3600) / 60);
  if (d > 0) return `${d}d ${h}h`;
  if (h > 0) return `${h}h ${m}m`;
  if (m > 0) return `${m}m`;
  return `${Math.floor(totalSec)}s`;
}
