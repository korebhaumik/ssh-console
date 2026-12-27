# Architecture

Console is a single Rust binary. egui/eframe draws the interface on the main
thread, and russh handles SSH on a Tokio runtime. There is no helper process,
WebView or remote agent: everything shown about a host comes from commands run
over the SSH connection.

[DESIGN.md](DESIGN.md) covers the visual language, and
[AGENTS.md](../AGENTS.md) the rules for changing the code.

## Overview

```text
 main thread                              Tokio runtime
+--------------------+    Command     +------------------------+
| app::Console       | -------------> | ssh::run (supervisor)  |
|   screens, state   |                |   shells, polls, exec  | <--> SSH host
|   terminal, logs   | <------------- |                        |
+--------------------+     Event      +------------------------+
          |                                       |
     store: profiles, credentials       store: host-key pins
```

`Console` in `src/app.rs` owns all interface state and the Tokio runtime.
`Backend` in `src/ssh.rs` is its only handle to a connection. The two sides share
no mutable state: the interface sends a `Command`, and results return as an
`Event`. Each event requests a repaint, so there is no fixed-rate frame loop.
Timed content such as the clock and cursor blink schedules its own wakeup.

## Connection lifecycle

1. `Backend::connect` starts one task that has 15 seconds to connect, check the
   host key and authenticate.
2. The host-key fingerprint is compared with the pinned one before any credential
   is sent. An unknown host is pinned, and a changed key ends the attempt.
3. `run` becomes the supervisor. It owns every shell, poll and one-off request for
   the connection in a single `JoinSet`.
4. On disconnect the supervisor aborts those tasks and closes the session.
   Dropping `Backend` aborts the supervisor, including during authentication.

Each terminal and remote command uses its own channel on the same SSH connection.
Commands have timeouts and output limits. The event channel is bounded, so a busy
shell waits for the interface instead of filling memory.

## Background polling

| Data | Interval |
| --- | --- |
| CPU, memory and disk | 3 seconds |
| Network, sockets and processes | 10 seconds |
| Firewall and Fail2ban | Every sixth host-details poll, about once a minute |
| Containers, Docker view visible | 5 seconds, with `docker stats` |
| Containers, Docker view hidden | 15 seconds, without `docker stats` |

Every poll opens a channel and starts a process on the host, so these intervals
limit the load Console adds. Polls are read-only.

## Remote data and commands

`src/model.rs` and `src/model/telemetry.rs` turn command output into typed data
with pure functions that can be tested without a server. The same layer validates
container identifiers and log options before they become part of a remote command.

Failures travel as `Result` values inside events, so the interface can tell
pending, empty, unavailable and stale data apart.

## Terminal

Shell output goes to the vt100 parser in `src/terminal.rs`, which holds the screen
and scrollback, paints the cells and encodes keyboard and mouse input. Resizing a
pane changes the remote PTY size. Splits show two terminals from the same list.

## Local storage

`src/store.rs` keeps three JSON files in the application data directory:

| File | Contents |
| --- | --- |
| `profiles.json` | Saved hosts, without credentials |
| `credentials.json` | Credentials the user chose to save, unencrypted |
| `known_hosts.json` | Pinned host-key fingerprints |

Writes replace the file atomically, with owner-only permissions on the file and its
directory.

## Module map

### Application and screens

- `src/main.rs`: native window and application startup. Keep this small.
- `src/app.rs`: `Console` state, connection lifecycle,
  and backend event handling.
- `src/app/connection.rs`: login, authentication form, and profile import UI.
- `src/app/connection/form.rs`: measured authentication fields and key-file loading.
- `src/app/connection/profiles.rs`: saved-host cards and credential-storage choices.
- `src/app/chrome.rs`: shared terminal/Docker navigation and status bar.
- `src/app/workspace.rs`: measured terminal grid, quick actions and compact telemetry.
- `src/app/workspace/tabs.rs` and `pane.rs`: tabs, rename, splits and terminal focus.
- `src/app/workspace/telemetry.rs`, `radar.rs`: btop-style host matrix and the
  net/procs/security tables, inside titled frames.
- `src/app/backdrop.rs`: transient in-memory blur capture for container modals.
- `src/app/docker.rs`: container dashboard and modal module entry point.
- `src/app/docker/modal.rs`: shared container-modal chrome and logs/inspect routing.
- `src/app/docker/dashboard.rs`: reference overview, summary tiles, filters and grid.
- `src/app/docker/cards.rs`: measured container cards, image copy and action menus.
- `src/app/docker/list.rs`: responsive list cards and shared action-menu contents.
- `src/app/docker/unavailable.rs`: classified Docker errors with fixes and recovery actions.
- `src/app/inspect.rs`: configuration sections, environment search, and JSON view.
- `src/app/fixtures.rs`: synthetic scenes, compiled only for tests or `qa`.
- `src/app/tests.rs`: headless UI interaction and layout regression tests.
- `src/app/workspace/loading.rs`: CPU/memory/disk, socket and process placeholders.
- `src/app/docker/loading.rs`: grid/list and resource-tile placeholders.

### Interface toolkit

- `src/ui.rs`: shared palette, fonts, vector icons, and reusable controls.
- `src/ui/tui.rs`: terminal-UI language for connected screens: square frames with
  titles in the top border, inverse-video tabs, bracketed key-hint buttons, cell
  meters and sparklines. Key hints name real shortcuts only.
- `src/ui/select.rs`: shared dropdown triggers and options with native popup,
  keyboard focus, and accessibility behavior.
- `src/ui/docker.rs`: reference colors, embedded font families and measured controls.
- `src/ui/console.rs`: console modal colors, typography, buttons, fields and slots.
- `src/ui/login.rs`: login canvas, square fields, `[x]` checkbox and gradient
  `⏎ connect` control.
- `src/ui/workspace.rs`: terminal reference scale, typography and measured controls.
- `src/ui/loading.rs`: prompt cursors, character-cell skeletons and console loading buffers.

### Terminal and logs

- `src/terminal.rs`: vt100 state, terminal painting, keyboard/mouse input,
  selection, scrollback, and terminal replies.
- `src/logs.rs`: log parsing, viewer state, filters and polling.
- `src/logs/view.rs`: measured log controls, viewport, rows and expansion.
- `src/logs/details.rs`: bounded, syntax-colored JSON event details.

### Protocol, data and storage

- `src/ssh.rs`: direct SSH authentication, channels, command execution, polling,
  and asynchronous task supervision. `Command` and `Event` are the UI boundary.
- `src/model.rs`: data types, remote command validation, and pure parsers.
- `src/model/telemetry.rs`: bounded Linux detail snapshots and network rate deltas.
- `src/store.rs`: profiles, local credential files, and host-key pinning.

## Testing

- Parsers, validators and storage have unit tests beside the code.
- `src/app/tests.rs` drives the interface without a window, using synthetic scenes
  from `src/app/fixtures.rs`.
- `tests/support/server.rs` is a loopback SSH server for protocol tests. It is also
  available through `examples/ssh_fixture.rs`.
- The optional `qa` feature renders fixture scenes to images; see
  [DESIGN.md](DESIGN.md#previews). It is never part of a release build.
