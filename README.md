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
the original application icon, signs the app locally, and creates the zip.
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
- Host CPU, memory, disk, load and uptime with 40-sample history; polls every 3s.
- Running Docker containers and best-effort resource stats every 5s, compact
  sidebar and grid/table dashboard, search/filter/sort, exec, stop and restart.
- Inspect with environment filtering, mounts, networks, command, entrypoint and
  raw JSON. Logs include live 3s refresh, tail count, timestamps, severity and
  search filters, time ranges, wrapping, line numbers, follow mode, expandable
  JSON, ANSI colors, copy and native file export.
- System/light/dark themes, native file pickers and the original blue/zinc theme.

Host telemetry still requires a Linux SSH target with `/proc`, `free`, `df`,
`hostname` and `nproc`, as in the web application. Docker runs on the remote
host and must be accessible to the SSH user. Listing uses `docker ps`, matching
the original running-container scope. Docker shells try bash and then sh.

UI styling, interaction details and previews are documented in [UI refinement](docs/UI.md).

## Shortcuts

| Shortcut | Action |
| --- | --- |
| ⌘T | New host terminal |
| ⌘W | Close focused terminal |
| ⌘D / ⇧⌘D | Side-by-side / stacked split |
| ⌘C / ⌘V | Copy selection (or visible screen) / paste |
| ⇧Page Up / ⇧Page Down | Scroll terminal history |
| ⇧drag | Select text while remote mouse reporting is active |
| Escape | Close container details |
| ⌘Q | Quit |

Double-click a terminal tab to rename it. Double-click terminal text to select
a row. Scroll to move through history; typing returns to the live screen.

## Saved profiles and credentials

Profiles are stored in `~/Library/Application Support/com.kore.ssh-console/`.
Credentials are kept in memory unless caching is enabled; cached credentials
are stored in macOS Keychain under `com.kore.ssh-console.credentials`.
Profile JSON and exports contain no passwords, keys or passphrases.

The first connection pins the server's SHA-256 key fingerprint in
`known_hosts.json` in that data directory. A changed key is rejected before
authentication. After independently verifying a legitimate server key change,
remove that host's JSON entry and reconnect. Do not delete entries to bypass
an unexplained mismatch.

To migrate previously exported web profiles, use **import profiles** on the
native connection screen with the saved `ssh_saved_profiles` JSON file. Imported cached credentials go to
Keychain. Native **export profiles** omits credentials.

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
`docker`, `table`, `logs`, `inspect`, `profiles`, `error`, `connecting`,
`profiles-menu`, `logs-menu`. Set `SSH_CONSOLE_QA_SIZE=small` for the minimum
window size. QA fixtures are isolated from saved profiles and Keychain.
A normal release build contains no QA data
or screenshot controls.

Contributor architecture and coding conventions live in [AGENTS.md](AGENTS.md).
