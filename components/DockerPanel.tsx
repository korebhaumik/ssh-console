"use client";

import { useCallback, useEffect, useState } from "react";
import type { SshSocket } from "../lib/ssh-socket";
import type { ContainerInfo } from "../lib/types";

const POLL_MS = 5000;

interface InspectState {
  loading?: boolean;
  error?: string;
  data?: any;
}

export default function DockerPanel({
  socket,
  onExec,
}: {
  socket: SshSocket;
  onExec: (c: ContainerInfo) => void;
}) {
  const [containers, setContainers] = useState<ContainerInfo[] | null>(null);
  const [unavailable, setUnavailable] = useState<string | null>(null);
  const [refreshing, setRefreshing] = useState(false);
  const [expandedIds, setExpandedIds] = useState<Set<string>>(new Set());
  const [inspectCache, setInspectCache] = useState<Record<string, InspectState>>({});

  const load = useCallback(async () => {
    setRefreshing(true);
    try {
      const res = await socket.listDocker();
      if (res.available) {
        setContainers(res.containers);
        setUnavailable(null);
      } else {
        setContainers(null);
        setUnavailable(res.error);
      }
    } catch (e) {
      setContainers(null);
      setUnavailable(e instanceof Error ? e.message : "Docker query failed.");
    } finally {
      setRefreshing(false);
    }
  }, [socket]);

  useEffect(() => {
    let alive = true;
    load();
    const t = setInterval(() => {
      if (alive) load();
    }, POLL_MS);
    return () => {
      alive = false;
      clearInterval(t);
    };
  }, [load]);

  const toggleExpand = useCallback(
    (id: string) => {
      setExpandedIds((prev) => {
        const next = new Set(prev);
        if (next.has(id)) {
          next.delete(id);
        } else {
          next.add(id);
        }
        return next;
      });

      setInspectCache((prev) => {
        if (prev[id]) {
          return prev;
        }

        if (!/^[a-zA-Z0-9_.-]+$/.test(id)) {
          return {
            ...prev,
            [id]: { error: "Invalid container." },
          };
        }

        socket
          .exec(`docker inspect ${id}`)
          .then((res) => {
            if (res.exitCode !== 0 && !res.output.trim()) {
              throw new Error(res.stderr.trim() || "Failed to inspect container.");
            }
            const raw = JSON.parse(res.output.trim());
            const first = Array.isArray(raw) ? raw[0] : raw;
            if (!first || typeof first !== "object") {
              throw new Error("No inspect details found.");
            }
            setInspectCache((curr) => ({
              ...curr,
              [id]: { data: first },
            }));
          })
          .catch((err) => {
            setInspectCache((curr) => ({
              ...curr,
              [id]: {
                error: err instanceof Error ? err.message : "Failed to inspect container.",
              },
            }));
          });

        return {
          ...prev,
          [id]: { loading: true },
        };
      });
    },
    [socket]
  );

  return (
    <section aria-label="Docker containers" className="flex min-h-0 flex-1 flex-col gap-3">
      <div className="flex items-baseline justify-between">
        <h2 className="text-xs font-semibold tracking-wide text-zinc-500 uppercase dark:text-zinc-400">
          Containers {containers ? `· ${containers.length}` : ""}
        </h2>
        <button
          onClick={load}
          disabled={refreshing}
          className="rounded px-2 py-0.5 text-xs text-zinc-500 transition-colors hover:bg-zinc-100 disabled:opacity-50 dark:text-zinc-400 dark:hover:bg-zinc-800"
        >
          {refreshing ? "Refreshing…" : "Refresh"}
        </button>
      </div>

      {unavailable ? (
        <p className="rounded-lg border border-zinc-200 bg-white px-3 py-4 text-center text-xs text-zinc-500 dark:border-zinc-800 dark:bg-zinc-900 dark:text-zinc-400">
          {unavailable}
        </p>
      ) : !containers ? (
        <div className="flex flex-col gap-2">
          {[0, 1].map((i) => (
            <div
              key={i}
              className="h-16 animate-pulse rounded-lg border border-zinc-200 bg-white dark:border-zinc-800 dark:bg-zinc-900"
            />
          ))}
        </div>
      ) : containers.length === 0 ? (
        <p className="rounded-lg border border-zinc-200 bg-white px-3 py-4 text-center text-xs text-zinc-500 dark:border-zinc-800 dark:bg-zinc-900 dark:text-zinc-400">
          No running containers on this host.
        </p>
      ) : (
        <ul className="flex min-h-0 flex-col gap-2 overflow-y-auto pr-0.5">
          {containers.map((c) => {
            const isExpanded = expandedIds.has(c.id);
            const inspect = inspectCache[c.id];
            const data = inspect?.data;

            // Overview data
            const shortId = data?.Id ? data.Id.slice(0, 12) : c.shortId;
            const image = data?.Config?.Image || data?.Image || c.image;
            const created = data?.Created;
            const entryParts = Array.isArray(data?.Config?.Entrypoint)
              ? data.Config.Entrypoint
              : typeof data?.Config?.Entrypoint === "string"
              ? [data.Config.Entrypoint]
              : [];
            const cmdParts = Array.isArray(data?.Config?.Cmd)
              ? data.Config.Cmd
              : typeof data?.Config?.Cmd === "string"
              ? [data.Config.Cmd]
              : [];
            const joinedCmd = [...entryParts, ...cmdParts]
              .filter((x) => typeof x === "string" && x.length > 0)
              .join(" ");
            const restartName = data?.HostConfig?.RestartPolicy?.Name;
            const maxRetry = data?.HostConfig?.RestartPolicy?.MaximumRetryCount;
            const restartPolicy = restartName
              ? `${restartName}${
                  typeof maxRetry === "number" && maxRetry > 0 ? ` (max ${maxRetry})` : ""
                }`
              : undefined;
            const hasOverview = !!(shortId || image || created || joinedCmd || restartPolicy);

            // State data
            const stateStatus = data?.State?.Status;
            const startedAt = data?.State?.StartedAt;
            const healthStatus = data?.State?.Health?.Status;
            const oomKilled = data?.State?.OOMKilled === true;
            const hasState = !!(stateStatus || startedAt || healthStatus || oomKilled);

            // Ports data
            const rawPorts = data?.NetworkSettings?.Ports ?? data?.HostConfig?.PortBindings;
            const hasPorts = rawPorts !== undefined && rawPorts !== null;
            const portMappings: string[] = [];
            if (hasPorts && typeof rawPorts === "object") {
              for (const [containerPort, bindings] of Object.entries(rawPorts)) {
                if (Array.isArray(bindings) && bindings.length > 0) {
                  for (const b of bindings) {
                    if (b && typeof b === "object") {
                      const ip = (b as any).HostIp || "";
                      const publicPort = (b as any).HostPort || "";
                      portMappings.push(`${ip}:${publicPort}->${containerPort}`);
                    }
                  }
                }
              }
            }

            // Mounts data
            const hasMounts = Array.isArray(data?.Mounts);
            const mountItems: string[] = [];
            if (hasMounts) {
              for (const m of data.Mounts) {
                if (m && typeof m === "object") {
                  const src = m.Source ?? "";
                  const dst = m.Destination ?? "";
                  const mode = m.Mode || (m.RW !== undefined ? (m.RW ? "rw" : "ro") : "");
                  mountItems.push(`${src} → ${dst}${mode ? ` (${mode})` : ""}`);
                }
              }
            }

            // Networks data
            const rawNetworks = data?.NetworkSettings?.Networks;
            const networkItems: string[] = [];
            if (rawNetworks && typeof rawNetworks === "object") {
              for (const [name, net] of Object.entries(rawNetworks)) {
                if (net && typeof net === "object") {
                  const ip = (net as any).IPAddress ?? "";
                  networkItems.push(`${name}: ${ip}`);
                }
              }
            }
            const hasNetworks = networkItems.length > 0;

            // Env data
            const envList: string[] = Array.isArray(data?.Config?.Env) ? data.Config.Env : [];
            const hasEnv = envList.length > 0;

            return (
              <li
                key={c.id}
                onClick={() => toggleExpand(c.id)}
                className="group relative cursor-pointer rounded-lg border border-zinc-200 bg-white p-3 transition-colors hover:bg-zinc-50 dark:border-zinc-800 dark:bg-zinc-900 dark:hover:bg-zinc-800/60"
              >
                {isExpanded && (
                  <span
                    aria-hidden
                    className="absolute left-0 top-2 bottom-2 w-[2px] bg-accent"
                  />
                )}
                <div className="flex items-center justify-between gap-2">
                  <span className="flex min-w-0 items-center gap-2">
                    <span
                      className="h-1.5 w-1.5 shrink-0 rounded-full bg-emerald-500"
                      title="running"
                    />
                    <span className="truncate font-mono text-sm font-medium text-zinc-900 dark:text-zinc-100">
                      {c.name || c.shortId}
                    </span>
                  </span>
                  <button
                    onClick={(e) => {
                      e.stopPropagation();
                      onExec(c);
                    }}
                    title={`Open shell in ${c.name || c.shortId}`}
                    className="shrink-0 rounded-md border border-accent/40 px-2.5 py-1 text-xs font-medium text-accent transition-colors hover:bg-accent/10"
                  >
                    Exec
                  </button>
                </div>
                <p className="mt-1 truncate font-mono text-[11px] text-zinc-400 dark:text-zinc-500">
                  {c.image}
                </p>
                <p className="mt-0.5 truncate text-[11px] text-zinc-500 dark:text-zinc-400">
                  {c.status}
                  {c.cpuPct ? ` · CPU ${c.cpuPct}` : ""}
                  {c.memUsage ? ` · ${c.memUsage}` : ""}
                </p>

                {isExpanded && (
                  <div
                    onClick={(e) => e.stopPropagation()}
                    className="mt-3 border-t border-zinc-200 pt-3 text-[11px] font-mono dark:border-zinc-800"
                  >
                    {inspect?.loading && (
                      <p className="text-zinc-400 dark:text-zinc-500">Loading details…</p>
                    )}
                    {inspect?.error && (
                      <p className="text-red-500 dark:text-red-400">{inspect.error}</p>
                    )}
                    {data && (
                      <div className="flex flex-col gap-2.5">
                        {hasOverview && (
                          <div className="flex flex-col gap-0.5">
                            <span className="text-[10px] font-semibold tracking-wider text-zinc-400 uppercase dark:text-zinc-500">
                              Overview
                            </span>
                            <div className="grid grid-cols-[max-content_1fr] gap-x-2 gap-y-0.5 text-zinc-600 dark:text-zinc-300">
                              {shortId && (
                                <>
                                  <span className="text-zinc-400 dark:text-zinc-500">ID:</span>
                                  <span className="truncate">{shortId}</span>
                                </>
                              )}
                              {image && (
                                <>
                                  <span className="text-zinc-400 dark:text-zinc-500">Image:</span>
                                  <span className="truncate">{image}</span>
                                </>
                              )}
                              {created && (
                                <>
                                  <span className="text-zinc-400 dark:text-zinc-500">Created:</span>
                                  <span className="truncate">{created}</span>
                                </>
                              )}
                              {joinedCmd && (
                                <>
                                  <span className="text-zinc-400 dark:text-zinc-500">Command:</span>
                                  <span className="break-all">{joinedCmd}</span>
                                </>
                              )}
                              {restartPolicy && (
                                <>
                                  <span className="text-zinc-400 dark:text-zinc-500">Restart:</span>
                                  <span className="truncate">{restartPolicy}</span>
                                </>
                              )}
                            </div>
                          </div>
                        )}

                        {hasState && (
                          <div className="flex flex-col gap-0.5">
                            <span className="text-[10px] font-semibold tracking-wider text-zinc-400 uppercase dark:text-zinc-500">
                              State
                            </span>
                            <div className="grid grid-cols-[max-content_1fr] gap-x-2 gap-y-0.5 text-zinc-600 dark:text-zinc-300">
                              {stateStatus && (
                                <>
                                  <span className="text-zinc-400 dark:text-zinc-500">Status:</span>
                                  <span>{stateStatus}</span>
                                </>
                              )}
                              {startedAt && (
                                <>
                                  <span className="text-zinc-400 dark:text-zinc-500">Started:</span>
                                  <span className="truncate">{startedAt}</span>
                                </>
                              )}
                              {healthStatus && (
                                <>
                                  <span className="text-zinc-400 dark:text-zinc-500">Health:</span>
                                  <span>{healthStatus}</span>
                                </>
                              )}
                              {oomKilled && (
                                <>
                                  <span className="text-zinc-400 dark:text-zinc-500">OOMKilled:</span>
                                  <span className="font-semibold text-red-500 dark:text-red-400">
                                    true
                                  </span>
                                </>
                              )}
                            </div>
                          </div>
                        )}

                        {hasPorts && (
                          <div className="flex flex-col gap-0.5">
                            <span className="text-[10px] font-semibold tracking-wider text-zinc-400 uppercase dark:text-zinc-500">
                              Ports
                            </span>
                            <div className="text-zinc-600 dark:text-zinc-300">
                              {portMappings.length > 0 ? (
                                portMappings.map((p, idx) => (
                                  <div key={idx} className="break-all">
                                    {p}
                                  </div>
                                ))
                              ) : (
                                <div>none</div>
                              )}
                            </div>
                          </div>
                        )}

                        {hasMounts && (
                          <div className="flex flex-col gap-0.5">
                            <span className="text-[10px] font-semibold tracking-wider text-zinc-400 uppercase dark:text-zinc-500">
                              Mounts
                            </span>
                            <div className="text-zinc-600 dark:text-zinc-300">
                              {mountItems.length > 0 ? (
                                mountItems.map((m, idx) => (
                                  <div key={idx} className="break-all">
                                    {m}
                                  </div>
                                ))
                              ) : (
                                <div>none</div>
                              )}
                            </div>
                          </div>
                        )}

                        {hasNetworks && (
                          <div className="flex flex-col gap-0.5">
                            <span className="text-[10px] font-semibold tracking-wider text-zinc-400 uppercase dark:text-zinc-500">
                              Networks
                            </span>
                            <div className="text-zinc-600 dark:text-zinc-300">
                              {networkItems.map((net, idx) => (
                                <div key={idx} className="break-all">
                                  {net}
                                </div>
                              ))}
                            </div>
                          </div>
                        )}

                        {hasEnv && (
                          <div className="flex flex-col gap-0.5">
                            <span className="text-[10px] font-semibold tracking-wider text-zinc-400 uppercase dark:text-zinc-500">
                              Env
                            </span>
                            <div className="max-h-32 overflow-auto rounded border border-zinc-200/60 bg-zinc-50 p-1.5 text-[10px] text-zinc-600 dark:border-zinc-800/60 dark:bg-zinc-800/40 dark:text-zinc-300">
                              {envList.map((env, idx) => (
                                <div key={idx} className="break-all">
                                  {env}
                                </div>
                              ))}
                            </div>
                          </div>
                        )}
                      </div>
                    )}
                  </div>
                )}
              </li>
            );
          })}
        </ul>
      )}
    </section>
  );
}
