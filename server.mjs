import { createServer } from "node:http";
import { parse } from "node:url";
import next from "next";
import { WebSocketServer } from "ws";
import { Client } from "ssh2";

const dev = process.env.NODE_ENV !== "production";
const port = parseInt(process.env.PORT || "3000", 10);
let handle;
const server = createServer((req, res) => {
  const { pathname } = parse(req.url || "/", true);
  if (pathname === "/ws/ssh") {
    res.writeHead(426, { "Content-Type": "text/plain" });
    res.end("Upgrade required");
    return;
  }
  handle(req, res);
});
const app = next({ dev, httpServer: server });
handle = app.getRequestHandler();

const delay = (ms) => new Promise((r) => setTimeout(r, ms));

function send(ws, obj) {
  if (ws.readyState === 1) ws.send(JSON.stringify(obj));
}

function execOnce(conn, command, timeoutMs = 15000) {
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error("exec timed out")), timeoutMs);
    conn.exec(command, (err, stream) => {
      if (err) {
        clearTimeout(timer);
        reject(err);
        return;
      }
      let out = "";
      let errOut = "";
      stream.on("data", (d) => (out += d.toString()));
      stream.stderr.on("data", (d) => (errOut += d.toString()));
      stream.on("close", (code) => {
        clearTimeout(timer);
        resolve({ out, errOut, code });
      });
      stream.on("error", (e) => {
        clearTimeout(timer);
        reject(e);
      });
    });
  });
}

function parseCpuTimes(statOut) {
  const line = statOut.split("\n").find((l) => l.startsWith("cpu "));
  if (!line) return null;
  const nums = line.trim().split(/\s+/).slice(1).map(Number);
  if (nums.length < 4 || nums.some(Number.isNaN)) return null;
  const idle = nums[3] + (nums[4] || 0);
  const total = nums.reduce((a, b) => a + b, 0);
  return { idle, total };
}

function parseMetrics(first, second, memOut, diskOut, upOut, loadOut, hostOut) {
  const a = parseCpuTimes(first);
  const b = parseCpuTimes(second);
  let cpuPct = 0;
  if (a && b && b.total - a.total > 0) {
    cpuPct = Math.max(
      0,
      Math.min(100, ((1 - (b.idle - a.idle) / (b.total - a.total)) * 100))
    );
    cpuPct = Math.round(cpuPct * 10) / 10;
  }

  let mem = null;
  const memLine = memOut.split("\n").find((l) => l.startsWith("Mem:"));
  if (memLine) {
    const p = memLine.trim().split(/\s+/).map(Number);
    // Mem: total used free shared buff/cache available
    if (p.length >= 7 && !p.slice(1).some(Number.isNaN)) {
      mem = {
        total: p[1],
        used: p[2],
        free: p[3],
        available: p[6],
        pct: p[1] > 0 ? Math.round(((p[2] / p[1]) * 1000)) / 10 : 0,
      };
    }
  }

  let disk = null;
  const diskLines = diskOut.trim().split("\n");
  if (diskLines.length >= 2) {
    const p = diskLines[1].trim().split(/\s+/);
    const total = Number(p[1]);
    const used = Number(p[2]);
    const avail = Number(p[3]);
    if (![total, used, avail].some(Number.isNaN)) {
      disk = {
        total,
        used,
        available: avail,
        pct: total > 0 ? Math.round(((used / total) * 1000)) / 10 : 0,
        mount: p[5] || "/",
      };
    }
  }

  const upParts = upOut.trim().split(/\s+/);
  const uptimeSec = upParts.length ? Math.floor(Number(upParts[0])) : 0;
  const loadParts = loadOut.trim().split(/\s+/).slice(0, 3).map(Number);
  const cpus = parseInt(hostOut.trim().split("\n").pop() || "0", 10) || 0;
  const hostname = (hostOut.trim().split("\n")[0] || "").trim();

  return {
    cpuPct,
    cpus,
    mem,
    disk,
    uptimeSec: Number.isNaN(uptimeSec) ? 0 : uptimeSec,
    load: loadParts.some(Number.isNaN) ? [0, 0, 0] : loadParts,
    hostname,
    at: Date.now(),
  };
}

const CONTAINER_RE = /^[a-zA-Z0-9_.-]+$/;
const TIME_PARAM_RE = /^[a-zA-Z0-9_.:\-+TZ ]+$/;

async function handleMetrics(conn) {
  const first = await execOnce(conn, "cat /proc/stat | head -5", 8000);
  await delay(500);
  const secondCmd =
    "cat /proc/stat | head -5; echo '===METRICS_SEP==='; " +
    "free -b; echo '===METRICS_SEP==='; " +
    "df -B1 /; echo '===METRICS_SEP==='; " +
    "cat /proc/uptime; cat /proc/loadavg; echo '===METRICS_SEP==='; " +
    "hostname; nproc";
  const second = await execOnce(conn, secondCmd, 8000);
  const parts = second.out.split("===METRICS_SEP===");
  const secondStat = (parts[0] || "").trim();
  const memOut = (parts[1] || "").trim();
  const diskOut = (parts[2] || "").trim();
  const upOut = (parts[3] || "").trim();
  const hostOut = (parts[4] || "").trim();
  const upLines = upOut.split("\n");
  return parseMetrics(
    first.out,
    secondStat,
    memOut,
    diskOut,
    upLines[0] || "",
    upLines[1] || "",
    hostOut
  );
}

async function handleDockerList(conn) {
  let ps;
  const statsPromise = execOnce(
    conn,
    "docker stats --no-stream --format '{{json .}}'",
    12000
  ).catch(() => null);

  try {
    ps = await execOnce(conn, "docker ps --format '{{json .}}'", 12000);
  } catch (e) {
    return { available: false, error: e.message || "docker query failed" };
  }
  if (ps.code !== 0) {
    const msg = (ps.errOut || ps.out || "docker ps failed").trim().slice(0, 300);
    return {
      available: false,
      error: /not found|no such|command not found/i.test(msg)
        ? "Docker is not installed on this host."
        : msg,
    };
  }
  const containers = [];
  for (const line of ps.out.split("\n")) {
    const t = line.trim();
    if (!t) continue;
    try {
      const c = JSON.parse(t);
      containers.push({
        id: c.ID || "",
        shortId: (c.ID || "").slice(0, 12),
        name: (c.Names || "").split(",")[0] || "",
        image: c.Image || "",
        status: c.Status || "",
        state: c.State || "",
        ports: c.Ports || "",
      });
    } catch {
      // skip malformed lines
    }
  }

  // Best-effort per-container cpu/mem (never fails the listing)
  if (containers.length > 0) {
    try {
      const stats = await statsPromise;
      if (stats && stats.code === 0 && stats.out) {
        const byId = new Map();
        for (const line of stats.out.split("\n")) {
          const t = line.trim();
          if (!t) continue;
          try {
            const s = JSON.parse(t);
            const data = {
              cpuPct: s.CPUPerc || s.CPUPct || s.cpu || "",
              memUsage: s.MemUsage || s.mem || s.Memory || "",
            };
            if (s.ID) {
              byId.set(s.ID, data);
              byId.set(s.ID.slice(0, 12), data);
            }
            if (s.Container) {
              byId.set(s.Container, data);
              byId.set(s.Container.slice(0, 12), data);
            }
            if (s.Name) {
              byId.set(s.Name, data);
              byId.set(s.Name.replace(/^\//, ""), data);
            }
          } catch {
            // Fallback for tabular docker stats output
            const parts = t.split(/\s{2,}/);
            if (parts.length >= 4 && !t.startsWith("CONTAINER")) {
              const id = parts[0]?.trim();
              const name = parts[1]?.trim();
              const cpu = parts[2]?.trim();
              const mem = parts[3]?.trim();
              const data = { cpuPct: cpu || "", memUsage: mem || "" };
              if (id) {
                byId.set(id, data);
                byId.set(id.slice(0, 12), data);
              }
              if (name) {
                byId.set(name, data);
                byId.set(name.replace(/^\//, ""), data);
              }
            }
          }
        }
        for (const c of containers) {
          const s =
            byId.get(c.id) ||
            byId.get(c.shortId) ||
            byId.get(c.name) ||
            byId.get(c.name.replace(/^\//, "")) ||
            (c.id.length >= 12 ? byId.get(c.id.slice(0, 12)) : null);
          if (s) {
            c.cpuPct = s.cpuPct;
            c.memUsage = s.memUsage;
          }
        }
      }
    } catch {
      // stats are optional
    }
  }
  return { available: true, containers };
}

await app.prepare();

const wss = new WebSocketServer({ noServer: true });

server.on("upgrade", (req, socket, head) => {
  const { pathname } = parse(req.url || "/", true);
  if (pathname !== "/ws/ssh") {
    // Leave other upgrades (e.g. Next.js HMR) for Next's own upgrade
    // handler. Destroying them silently prevents client hydration.
    return;
  }
  wss.handleUpgrade(req, socket, head, (ws) => {
    wss.emit("connection", ws, req);
  });
});

wss.on("connection", (ws) => {
  let conn = null;
  const shells = new Map(); // shellId -> stream

  const closeShell = (shellId) => {
    const stream = shells.get(shellId);
    if (stream) {
      shells.delete(shellId);
      try {
        stream.close();
      } catch {
        // already closed
      }
    }
  };

  const teardown = () => {
    for (const [id] of shells) closeShell(id);
    if (conn) {
      try {
        conn.end();
      } catch {
        // ignore
      }
      conn = null;
    }
  };

  ws.on("close", teardown);
  ws.on("error", () => {});

  ws.on("message", async (raw) => {
    let msg;
    try {
      msg = JSON.parse(raw.toString());
    } catch {
      return;
    }

    try {
      switch (msg.type) {
        case "connect": {
          if (conn) {
            try {
              conn.end();
            } catch {
              // ignore
            }
            conn = null;
          }
          const { host, port, username, password, privateKey, passphrase } =
            msg;
          if (!host || !username || (!password && !privateKey)) {
            send(ws, {
              type: "error",
              id: msg.id,
              message: "Host, username and a credential are required.",
            });
            break;
          }
          const client = new Client();
          conn = client;
          client
            .on("ready", () => {
              send(ws, { type: "connected", id: msg.id });
            })
            .on("error", (err) => {
              send(ws, {
                type: "error",
                id: msg.id,
                message: err.message || "SSH connection failed.",
              });
            })
            .on("close", () => {
              send(ws, { type: "disconnected" });
            })
            .connect({
              host: String(host).trim(),
              port: Number(port) || 22,
              username: String(username),
              password: password || undefined,
              privateKey: privateKey || undefined,
              passphrase: passphrase || undefined,
              readyTimeout: 15000,
              keepaliveInterval: 10000,
            });
          break;
        }

        case "shell:open": {
          if (!conn) {
            send(ws, { type: "error", id: msg.id, message: "Not connected." });
            break;
          }
          const { shellId, cols, rows } = msg;
          if (!shellId) break;
          conn.shell(
            { term: "xterm-256color", cols: cols || 80, rows: rows || 24 },
            (err, stream) => {
              if (err) {
                send(ws, {
                  type: "error",
                  id: msg.id,
                  message: err.message || "Failed to open shell.",
                });
                return;
              }
              shells.set(shellId, stream);
              stream.on("data", (d) =>
                send(ws, { type: "shell:data", shellId, data: d.toString() })
              );
              stream.stderr.on("data", (d) =>
                send(ws, { type: "shell:data", shellId, data: d.toString() })
              );
              stream.on("close", () => {
                shells.delete(shellId);
                send(ws, { type: "shell:closed", shellId });
              });
              send(ws, { type: "shell:opened", shellId, id: msg.id });
            }
          );
          break;
        }

        case "shell:open-docker": {
          if (!conn) {
            send(ws, { type: "error", id: msg.id, message: "Not connected." });
            break;
          }
          const { shellId, container, cols, rows } = msg;
          if (!shellId || !container || !CONTAINER_RE.test(container)) {
            send(ws, {
              type: "error",
              id: msg.id,
              message: "Invalid container.",
            });
            break;
          }
          const cmd =
            `docker exec -it ${container} /bin/bash || ` +
            `docker exec -it ${container} bash || ` +
            `docker exec -it ${container} /bin/sh || ` +
            `docker exec -it ${container} sh`;
          conn.exec(
            cmd,
            { pty: { term: "xterm-256color", cols: cols || 80, rows: rows || 24 } },
            (err, stream) => {
              if (err) {
                send(ws, {
                  type: "error",
                  id: msg.id,
                  message: err.message || "Failed to exec into container.",
                });
                return;
              }
              shells.set(shellId, stream);
              stream.on("data", (d) =>
                send(ws, { type: "shell:data", shellId, data: d.toString() })
              );
              stream.stderr.on("data", (d) =>
                send(ws, { type: "shell:data", shellId, data: d.toString() })
              );
              stream.on("close", () => {
                shells.delete(shellId);
                send(ws, { type: "shell:closed", shellId });
              });
              send(ws, { type: "shell:opened", shellId, id: msg.id });
            }
          );
          break;
        }

        case "shell:input": {
          const stream = shells.get(msg.shellId);
          if (stream) stream.write(msg.data || "");
          break;
        }

        case "shell:resize": {
          const stream = shells.get(msg.shellId);
          if (stream && msg.cols && msg.rows) {
            try {
              stream.setWindow(msg.rows, msg.cols, 0, 0);
            } catch {
              // not all streams support windowing
            }
          }
          break;
        }

        case "shell:close": {
          closeShell(msg.shellId);
          break;
        }

        case "exec": {
          if (!conn) {
            send(ws, { type: "error", id: msg.id, message: "Not connected." });
            break;
          }
          try {
            const r = await execOnce(conn, msg.command, msg.timeoutMs || 15000);
            send(ws, {
              type: "exec:result",
              id: msg.id,
              output: r.out,
              stderr: r.errOut,
              exitCode: r.code,
            });
          } catch (e) {
            send(ws, {
              type: "error",
              id: msg.id,
              message: e.message || "Command failed.",
            });
          }
          break;
        }

        case "metrics": {
          if (!conn) {
            send(ws, { type: "error", id: msg.id, message: "Not connected." });
            break;
          }
          try {
            const metrics = await handleMetrics(conn);
            send(ws, { type: "metrics:result", id: msg.id, metrics });
          } catch (e) {
            send(ws, {
              type: "error",
              id: msg.id,
              message: e.message || "Failed to read metrics.",
            });
          }
          break;
        }

        case "docker:list": {
          if (!conn) {
            send(ws, { type: "error", id: msg.id, message: "Not connected." });
            break;
          }
          try {
            const result = await handleDockerList(conn);
            send(ws, { type: "docker:result", id: msg.id, ...result });
          } catch (e) {
            send(ws, {
              type: "error",
              id: msg.id,
              message: e.message || "Failed to list containers.",
            });
          }
          break;
        }

        case "docker:logs": {
          if (!conn) {
            send(ws, { type: "error", id: msg.id, message: "Not connected." });
            break;
          }
          const { container, tail = 500, timestamps = true, since, until } = msg;
          if (!container || !CONTAINER_RE.test(container)) {
            send(ws, {
              type: "error",
              id: msg.id,
              message: "Invalid container name or id.",
            });
            break;
          }
          try {
            const tailCount = Math.min(Math.max(Number(tail) || 200, 10), 5000);
            const tsFlag = timestamps ? "-t" : "";
            const sinceFlag =
              since && TIME_PARAM_RE.test(String(since))
                ? `--since "${String(since).trim()}"`
                : "";
            const untilFlag =
              until && TIME_PARAM_RE.test(String(until))
                ? `--until "${String(until).trim()}"`
                : "";
            const r = await execOnce(
              conn,
              `docker logs ${sinceFlag} ${untilFlag} --tail ${tailCount} ${tsFlag} ${container} 2>&1`,
              15000
            );
            send(ws, {
              type: "docker:logs:result",
              id: msg.id,
              container,
              output: r.out || r.errOut || "",
              exitCode: r.code,
            });
          } catch (e) {
            send(ws, {
              type: "error",
              id: msg.id,
              message: e.message || "Failed to fetch container logs.",
            });
          }
          break;
        }

        case "disconnect": {
          teardown();
          send(ws, { type: "disconnected", id: msg.id });
          break;
        }

        default:
          break;
      }
    } catch (e) {
      send(ws, {
        type: "error",
        id: msg.id,
        message: e.message || "Request failed.",
      });
    }
  });
});

server.listen(port, () => {
  console.log(`ssh-client ready on http://localhost:${port}`);
});
