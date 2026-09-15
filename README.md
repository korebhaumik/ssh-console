# Console — web SSH client

A modern, minimalist web SSH client. Connect to a VM with host, username and
password (or private key), get an interactive shell in the browser, watch live
host metrics, and list + exec into running Docker containers — all from one page.

Built with Next.js + TypeScript + Tailwind CSS, Bun, `ssh2` (SSH), `ws`
(WebSocket bridge) and xterm.js (terminal).

## Quick start

```bash
cd ssh-client
bun install
bun run dev      # http://localhost:3000
```

Production:

```bash
bun run build
bun run start    # respects $PORT
```

## How it works

`server.mjs` runs Next.js plus a WebSocket bridge at `/ws/ssh`. Each browser
WebSocket maps to one SSH connection on the server; shell sessions, one-shot
commands, metrics and Docker queries are multiplexed over it:

| Message | Purpose |
|---|---|
| `connect` | Open the SSH connection (host, port, user, password/key) |
| `shell:open` | Interactive host shell (`user@host` tab) |
| `shell:open-docker` | `docker exec -it <container> …` session in a new tab |
| `shell:input` / `shell:resize` / `shell:close` | Terminal I/O |
| `exec` | One-shot command, returns stdout/stderr/exit code |
| `metrics` | CPU %, memory, disk, load, uptime (parsed server-side from `/proc`) |
| `docker:list` | `docker ps` + best-effort `docker stats`, parsed to JSON |

The frontend (`lib/ssh-socket.ts`) wraps this in a promise-based client with
per-shell data subscriptions. Terminals render with xterm.js; each open tab
keeps its own remote shell so switching tabs never drops a session.

## Notes

- Credentials live in server memory only for the life of the connection —
  nothing is written to disk.
- Metrics poll every 3s, containers every 5s; both are plain SSH exec
  channels, no agent needed on the VM.
- Docker exec tries `/bin/bash`, `bash`, `/bin/sh`, `sh` in order, so slim
  images (alpine, distroless-adjacent) still work.
- Container names are validated server-side (`[a-zA-Z0-9_.-]`) before exec.
