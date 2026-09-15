import type {
  ContainerInfo,
  DockerLogsOptions,
  DockerLogsResult,
  DockerResult,
  HostMetrics,
} from "./types";

type ShellDataHandler = (data: string) => void;
type ShellClosedHandler = () => void;
type StatusHandler = (connected: boolean) => void;

interface Pending {
  resolve: (value: any) => void;
  reject: (err: Error) => void;
  kind: string;
}

/**
 * Multiplexed WebSocket client for the /ws/ssh bridge.
 * One WS = one SSH connection. Shells are multiplexed by shellId;
 * request/response calls (exec, metrics, docker) are matched by id.
 */
export class SshSocket {
  private ws: WebSocket | null = null;
  private seq = 0;
  private pending = new Map<string, Pending>();
  private shellData = new Map<string, Set<ShellDataHandler>>();
  private shellClosed = new Map<string, Set<ShellClosedHandler>>();
  private statusHandlers = new Set<StatusHandler>();
  private manuallyClosed = false;

  get connected(): boolean {
    return !!this.ws && this.ws.readyState === WebSocket.OPEN;
  }

  onStatusChange(fn: StatusHandler): () => void {
    this.statusHandlers.add(fn);
    return () => this.statusHandlers.delete(fn);
  }

  private setStatus(connected: boolean) {
    for (const fn of this.statusHandlers) {
      try {
        fn(connected);
      } catch {
        // ignore listener errors
      }
    }
  }

  private nextId(): string {
    this.seq += 1;
    return `r${this.seq}`;
  }

  connect(): Promise<void> {
    if (this.ws && this.ws.readyState === WebSocket.OPEN) {
      return Promise.resolve();
    }
    this.manuallyClosed = false;
    const proto = window.location.protocol === "https:" ? "wss" : "ws";
    const url = `${proto}://${window.location.host}/ws/ssh`;
    return new Promise((resolve, reject) => {
      const ws = new WebSocket(url);
      const timer = setTimeout(() => {
        ws.close();
        reject(new Error("WebSocket connection timed out."));
      }, 10000);
      ws.onopen = () => {
        clearTimeout(timer);
        this.ws = ws;
        this.attach(ws);
        this.setStatus(true);
        resolve();
      };
      ws.onerror = () => {
        clearTimeout(timer);
        reject(new Error("Could not reach the relay server."));
      };
    });
  }

  private attach(ws: WebSocket) {
    ws.onmessage = (ev) => {
      let msg: any;
      try {
        msg = JSON.parse(ev.data);
      } catch {
        return;
      }
      if (msg.type === "shell:data" && typeof msg.shellId === "string") {
        const set = this.shellData.get(msg.shellId);
        if (set) for (const fn of set) fn(msg.data || "");
        return;
      }
      if (msg.type === "shell:closed" && typeof msg.shellId === "string") {
        const set = this.shellClosed.get(msg.shellId);
        if (set) for (const fn of set) fn();
        return;
      }
      if (msg.type === "disconnected") {
        this.setStatus(false);
        return;
      }
      if (msg.id && this.pending.has(msg.id)) {
        const p = this.pending.get(msg.id)!;
        this.pending.delete(msg.id);
        if (msg.type === "error") {
          p.reject(new Error(msg.message || "Request failed."));
        } else {
          p.resolve(msg);
        }
      }
    };
    ws.onclose = () => {
      this.setStatus(false);
      if (!this.manuallyClosed) {
        const err = new Error("Connection to relay lost.");
        for (const [, p] of this.pending) p.reject(err);
        this.pending.clear();
      }
      if (this.ws === ws) this.ws = null;
    };
  }

  private send(obj: Record<string, unknown>) {
    if (!this.ws || this.ws.readyState !== WebSocket.OPEN) {
      throw new Error("Socket is not open.");
    }
    this.ws.send(JSON.stringify(obj));
  }

  private request<T>(kind: string, payload: Record<string, unknown>): Promise<T> {
    const id = this.nextId();
    return new Promise<T>((resolve, reject) => {
      const timer = setTimeout(() => {
        this.pending.delete(id);
        reject(new Error("Request timed out."));
      }, 30000);
      this.pending.set(id, {
        kind,
        resolve: (v) => {
          clearTimeout(timer);
          resolve(v as T);
        },
        reject: (e) => {
          clearTimeout(timer);
          reject(e);
        },
      });
      try {
        this.send({ ...payload, id });
      } catch (e) {
        this.pending.delete(id);
        clearTimeout(timer);
        reject(e as Error);
      }
    });
  }

  sshConnect(opts: {
    host: string;
    port: number;
    username: string;
    password?: string;
    privateKey?: string;
    passphrase?: string;
  }): Promise<void> {
    return this.request("connect", { type: "connect", ...opts }).then(() => {});
  }

  exec(command: string, timeoutMs = 15000): Promise<{ output: string; stderr: string; exitCode: number }> {
    return this.request<any>("exec", { type: "exec", command, timeoutMs }).then(
      (m) => ({ output: m.output || "", stderr: m.stderr || "", exitCode: m.exitCode ?? 0 })
    );
  }

  getMetrics(): Promise<HostMetrics> {
    return this.request<any>("metrics", { type: "metrics" }).then((m) => m.metrics as HostMetrics);
  }

  listDocker(): Promise<DockerResult> {
    return this.request<any>("docker:list", { type: "docker:list" }).then((m) => {
      if (m.available) {
        return { available: true, containers: (m.containers || []) as ContainerInfo[] };
      }
      return { available: false, error: m.error || "Docker unavailable." };
    });
  }

  getDockerLogs(
    container: string,
    opts?: DockerLogsOptions
  ): Promise<DockerLogsResult> {
    const tail = opts?.tail ?? 500;
    const timestamps = opts?.timestamps ?? true;
    const since = opts?.since;
    const until = opts?.until;
    return this.request<any>("docker:logs", {
      type: "docker:logs",
      container,
      tail,
      timestamps,
      since,
      until,
    })
      .then((m) => ({
        output: m.output || "",
        exitCode: m.exitCode ?? 0,
      }))
      .catch(() => {
        // Fallback to exec in case of legacy bridge or unexpected error
        const tsFlag = timestamps ? "-t" : "";
        const sinceFlag = since ? `--since "${since.replace(/"/g, "")}"` : "";
        const untilFlag = until ? `--until "${until.replace(/"/g, "")}"` : "";
        return this.exec(
          `docker logs ${sinceFlag} ${untilFlag} --tail ${tail} ${tsFlag} ${container} 2>&1`
        ).then((res) => ({
          output: res.output || res.stderr || "",
          exitCode: res.exitCode,
        }));
      });
  }

  openShell(shellId: string, cols: number, rows: number): Promise<void> {
    return this.request("shell:open", { type: "shell:open", shellId, cols, rows }).then(() => {});
  }

  openDockerShell(shellId: string, container: string, cols: number, rows: number): Promise<void> {
    return this.request("shell:open-docker", {
      type: "shell:open-docker",
      shellId,
      container,
      cols,
      rows,
    }).then(() => {});
  }

  writeShell(shellId: string, data: string) {
    try {
      this.send({ type: "shell:input", shellId, data });
    } catch {
      // socket gone; terminal close path handles it
    }
  }

  resizeShell(shellId: string, cols: number, rows: number) {
    try {
      this.send({ type: "shell:resize", shellId, cols, rows });
    } catch {
      // ignore
    }
  }

  closeShell(shellId: string) {
    this.shellData.delete(shellId);
    this.shellClosed.delete(shellId);
    try {
      this.send({ type: "shell:close", shellId });
    } catch {
      // ignore
    }
  }

  onShellData(shellId: string, fn: ShellDataHandler): () => void {
    let set = this.shellData.get(shellId);
    if (!set) {
      set = new Set();
      this.shellData.set(shellId, set);
    }
    set.add(fn);
    return () => set!.delete(fn);
  }

  onShellClosed(shellId: string, fn: ShellClosedHandler): () => void {
    let set = this.shellClosed.get(shellId);
    if (!set) {
      set = new Set();
      this.shellClosed.set(shellId, set);
    }
    set.add(fn);
    return () => set!.delete(fn);
  }

  disconnect() {
    this.manuallyClosed = true;
    try {
      this.send({ type: "disconnect" });
    } catch {
      // ignore
    }
    if (this.ws) {
      try {
        this.ws.close();
      } catch {
        // ignore
      }
      this.ws = null;
    }
    this.setStatus(false);
  }
}

export function newShellId(): string {
  if (typeof crypto !== "undefined" && "randomUUID" in crypto) {
    return crypto.randomUUID();
  }
  return `s-${Date.now()}-${Math.floor(Math.random() * 1e9)}`;
}
