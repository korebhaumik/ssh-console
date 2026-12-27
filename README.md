# Console

A native macOS SSH client with a terminal, live Linux telemetry and a Docker
dashboard. Written in Rust with egui, russh and Tokio — no browser or WebView.

![Terminal workspace with host telemetry](docs/assets/workspace-reference.png)

| Login | Containers | Logs |
| --- | --- | --- |
| ![Login](docs/assets/login-reference.png) | ![Docker](docs/assets/docker-reference.png) | ![Logs](docs/assets/logs-reference.png) |

<sub>Screenshots use synthetic fixture data.</sub>

## Features

- **SSH** — password or OpenSSH/PEM keys (including encrypted), saved hosts,
  optional credential caching and trust-on-first-use host-key pinning.
- **Terminal** — tabs, side-by-side/stacked splits, true color, Unicode, mouse
  reporting, bracketed paste and 5,000 lines of scrollback.
- **Telemetry** — CPU, memory, swap, disk, network rates, listening sockets,
  processes, SSH cipher and UFW/Fail2ban status for Linux hosts.
- **Docker** — grid/list dashboard with search, filters and sorting; exec,
  stop and restart; inspect and live logs with JSON expansion and export.
- System, light and dark themes.

## Install

Requires an Apple Silicon Mac with macOS 12 or later.

1. Download `Console-macOS.zip` from the
   [latest release](https://github.com/korebhaumik/ssh-console/releases/latest).
2. Unzip it and move `Console.app` to Applications.
3. Open it. The app is not notarized by Apple, so macOS blocks the first launch.
   Go to System Settings → Privacy & Security, choose **Open Anyway** and confirm.

Each release includes a SHA-256 checksum. To check the download, run
`shasum -a 256 -c Console-macOS.zip.sha256` in the folder with both files.

## Build

Requires Rust 1.89+ and Apple's command line tools.

```sh
./scripts/cargo.sh run          # run from source
./scripts/build-macos.sh        # build dist/Console.app and the zip
```

## Shortcuts

| Shortcut | Action |
| --- | --- |
| ⌘1 / ⌘2 | Terminals / Docker |
| ⌘T / ⌘W | New / close terminal |
| ⌘D / ⇧⌘D | Side-by-side / stacked split |
| ⌘R | Refresh containers |
| ⌘C / ⌘V | Copy / paste |
| ⇧Page Up / Down | Scroll history |
| / | Focus search |
| Escape | Close container details |

Double-click a tab to rename it.

## Data and security

Profiles live in `~/Library/Application Support/com.kore.ssh-console/`.
Credentials stay in memory unless **Save** is enabled; saved credentials go to
`credentials.json` there, **unencrypted** but owner-only (`0600`). Profile
exports never include credentials. Changed host keys are rejected before
authentication — remove the entry from `known_hosts.json` only after verifying
the change.

Telemetry needs a Linux host with `/proc`; Docker must be usable by the SSH
user. Missing tools or permissions are shown, never hidden.

## Development

```sh
./scripts/cargo.sh fmt --all --check
./scripts/cargo.sh clippy --locked --all-targets --all-features -- -D warnings
./scripts/cargo.sh test --locked --all-features
```

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for how the code fits together,
[AGENTS.md](AGENTS.md) for contribution conventions and
[docs/DESIGN.md](docs/DESIGN.md) for the visual language and fixture previews.

## License

Console is released under the [MIT License](LICENSE). The bundled Inter and
JetBrains Mono fonts are licensed separately under the
[SIL Open Font License](assets/fonts/README.md). Packaged builds include the
notices for every linked crate in `Console.app/Contents/Resources/Licenses`.
