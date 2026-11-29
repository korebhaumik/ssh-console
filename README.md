# Console — native macOS SSH client

The application is rewritten in Rust. Its UI is drawn in a native macOS window
with egui/eframe, its terminal uses vt100, and SSH runs directly through russh
on a Tokio runtime. The application needs no browser, WebView, Node, Bun,
Next.js, local HTTP server or WebSocket bridge.

## Run the app

Open `dist/Console.app`, or drag it to Applications. The generated
`dist/Console-macOS.zip` contains the same app. This build targets Apple Silicon
macOS 12 or later. Local builds are ad-hoc signed; distribution with an Apple
Developer ID and notarization is a separate release step.

## Build from source

Install stable Rust 1.89 or newer and Apple's command line tools. Then:

```sh
./scripts/cargo.sh run
./scripts/build-macos.sh
```

`cargo.sh` uses the workspace-local Rust toolchain if one is present, otherwise
it uses `cargo` from PATH. The bundle script compiles the release binary, adds
the neon cube application icon, signs the app locally, and creates the zip.
`assets/icon.png` is the 1024px icon master; `scripts/build-icon.sh` generates
the standard and Retina sizes in `assets/Console.icns` during packaging.
Builds use the checked-in `Cargo.lock`. They target the current Mac's architecture.
Release builds optimize for size with full LTO and one code generation unit;
this trades a longer link step for a smaller executable. See
[optimization notes](docs/OPTIMIZATION.md) for measurements and validation.

## Features

- Password or OpenSSH/PEM private-key authentication, including encrypted keys,
  file loading, saved host profiles and optional credential caching.
- Independent persistent shell tabs, rename and close, single pane, side-by-side
  and stacked splits, pane selection and maximize. Switching layouts preserves
  the remote channels and terminal contents.
- ANSI/256-color/true-color terminal rendering, Unicode, alternate screen,
  cursor/application-key mode, function/control keys, bracketed paste,
  clipboard selection, mouse reporting and 5,000 lines of scrollback.
- Reference terminal workbench with host summary, compact tabs, layout controls,
  Ctrl+L Clear and Quick Exec commands targeting the focused shell.
- Host CPU history, memory/cache/swap, disk/inodes, load and uptime every 3s.
  Net & Ports shows interface byte rates and listening sockets; Processes shows
  CPU/RSS snapshots; Security shows the negotiated cipher, pinned fingerprint
  and available UFW/Fail2ban status. Small windows open telemetry in a popup.
- Running Docker containers and best-effort resource stats every 5s, compact
  grid/list dashboard, search/filter/sort, exec, stop and restart.
  The Docker overview follows the supplied HTML design with embedded Inter and
  JetBrains Mono fonts; sorting includes memory usage as well as CPU/name/image.
- Inspect with environment filtering, mounts, networks, command, entrypoint and
  raw JSON. Logs include live 3s refresh, tail count, timestamps, severity and
  search filters, time ranges, wrapping, line numbers, follow mode, expandable
  JSON, ANSI colors, copy and native file export.
- System/light/dark themes, native file pickers and the original blue/zinc theme.

Host telemetry still requires a Linux SSH target with `/proc`, `free`, `df`,
`hostname` and `nproc`, as in the web application. Docker runs on the remote
host and must be accessible to the SSH user. Listing uses `docker ps`, matching
the original running-container scope. Docker shells try bash and then sh.
Extended telemetry uses `uname`, `/proc/meminfo`, `/proc/net`, `df`, `ss` and
`ps`; UFW and Fail2ban checks are read-only and never request sudo. Missing tools
or permissions are displayed explicitly. Network rates appear after two samples
and reset when the interface changes or its counters reset.
Quick Exec replaces pending prompt input with the selected command and executes
it in the focused terminal. The report action runs a read-only host report there.

UI styling, interaction details and previews are documented in [UI refinement](docs/UI.md).
Runtime memory measurements and profiling instructions are documented in
[Native memory measurements](docs/PERFORMANCE.md).

## Shortcuts

| Shortcut | Action |
| --- | --- |
| ⌘1 / ⌘2 | Terminals / Docker view |
| ⌘R | Refresh containers (Docker view) |
| ⌘T | New host terminal |
| ⌘W | Close focused terminal |
| ⌘D / ⇧⌘D | Side-by-side / stacked split |
| ⌘C / ⌘V | Copy selection (or visible screen) / paste |
| ⇧Page Up / ⇧Page Down | Scroll terminal history |
| ⇧drag | Select text while remote mouse reporting is active |
| Escape | Close container details |
| / | Focus Docker search when no text field is active |
| ⌘Q | Quit |

Double-click a terminal tab to rename it. Double-click terminal text to select
a row. Scroll to move through history; typing returns to the live screen.

## Saved profiles and credentials

Profiles are stored in `~/Library/Application Support/com.kore.ssh-console/`.
Credentials stay in memory unless **Save** in the login credential card is enabled.
Cached passwords, private keys and passphrases are stored by profile ID in
`credentials.json` in the same directory. The file is not encrypted. Its
permissions are `0600` (owner read/write), and the data directory is `0700`.
Writes replace the file atomically through a unique private temporary file.
Profile JSON and profile exports contain no passwords, keys or passphrases.
Disabling credential caching or deleting a profile removes its local entry.

The app no longer uses Keychain for credentials. Previously cached Keychain-only
credentials must be entered and saved once to populate the local file; existing
Keychain entries are left untouched and are never read by this version.

The first connection pins the server's SHA-256 key fingerprint in
`known_hosts.json` in that data directory. A changed key is rejected before
authentication. After independently verifying a legitimate server key change,
remove that host's JSON entry and reconnect. Do not delete entries to bypass
an unexplained mismatch.

To migrate previously exported web profiles, use **import profiles** on the
native connection screen with the saved `ssh_saved_profiles` JSON file. Imported
cached credentials go to the private local file. Native **export profiles**
omits credentials.

## Verification

```sh
./scripts/cargo.sh fmt --all --check
./scripts/cargo.sh clippy --locked --all-targets --all-features -- -D warnings
./scripts/cargo.sh test --locked
./scripts/cargo.sh test --locked --all-features
```

Tests cover actual SSH protocol traffic against a loopback fixture: password
and encrypted-key authentication, concurrent shells, resize and input, command
stdout/stderr/exit status, telemetry, Docker listing/stats, logs, inspect,
actions and disconnect. Unit tests cover parsing, shell-injection rejection,
host-key changes, terminal control sequences and profile serialization. Native
screens render in both themes at desktop and minimum supported window sizes.
This fixture does not establish compatibility with every real SSH server or
Docker version; a real Linux/Docker host still needs an acceptance pass.

To capture deterministic native UI previews (fixture data, excluded from normal
release builds):

```sh
./scripts/cargo.sh build --features qa
SSH_CONSOLE_QA_SCENE=workspace SSH_CONSOLE_QA_OUTPUT=/tmp/workspace.png \
  ./target/debug/ssh-console
```

Scenes: `login`, `login-light`, `key`, `workspace`, `workspace-light`, `split`,
`docker`, `table`, `logs`, `logs-expanded`, `inspect`, `profiles`, `error`, `connecting`,
`profiles-menu`, `logs-menu`, `logs-tail-menu`, `logs-time-menu`.
`logs-reference` reproduces the supplied console modal with 500 synthetic resource
events and the second-newest JSON entry expanded.
`login-reference`, `login-reference-key` and `login-appearance-menu` preview the
connection workbench with three synthetic host cards. Set
`SSH_CONSOLE_QA_SIZE=login-reference` for its supplied 1278×689 logical canvas.
`workspace-reference`, `workspace-reference-processes` and
`workspace-reference-security` preview the supplied terminal workbench and radar
panels using synthetic data. Its 1440×900 design canvas scales by 8/9 to the app's
1280×800 native points, matching the supplied 2560×1600 screenshot.
`docker-reference` and `table-reference` reproduce the provided single-container
design with fixture values. Screenshot builds use borderless windows so a
1280×800 logical canvas can be captured without macOS titlebar constraints;
production retains native macOS window buttons.
Set `SSH_CONSOLE_QA_SIZE=small` for the minimum
window size. Append `-light` to a scene (for example `table-light` or
`inspect-light`, or `logs-time-light-menu`) to check its light theme. QA fixtures are isolated from saved
profiles and credentials.
Loading previews: `telemetry-loading`, `processes-loading`, `security-loading`,
`telemetry-error`, `docker-loading`, `table-loading`, `docker-refreshing`,
`action-loading`, `inspect-loading`, `logs-loading`, `logs-refreshing`, `shell-loading`
and `connecting`. Use `telemetry-loading-compact` with `SSH_CONSOLE_QA_SIZE=small`
to check the compact telemetry popup. Append `-light` for the light theme.
Docker error states: `docker-error-missing`, `docker-error-permission`,
`docker-error-daemon` and `docker-error-other`.
`key-filled` and `key-revealed` show a synthetic private key masked and previewed.
A normal release build contains no QA data
or QA screenshot controls.

Contributor architecture and coding conventions live in [AGENTS.md](AGENTS.md).
