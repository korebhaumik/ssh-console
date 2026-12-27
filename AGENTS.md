# Console: contributor and agent guide

## Product and scope

Console is a native macOS SSH, terminal, Linux telemetry, and Docker client.
It is a Rust binary rendered with egui/eframe and connects directly using russh
on Tokio. Keep the blue/zinc appearance, both themes, accessibility, native
file dialogs, and the existing workflows. `README.md` defines the supported
features and shortcuts; `docs/DESIGN.md` describes the visual language and
`docs/ICON.md` the application icon.

Inspect `git status` before editing and preserve existing work. Do not commit to
or push `main`, reset changes, rewrite history, or publish without authorization.
Do not launch or terminate the user's app or connect to saved hosts to test.

## Branches, commits and pull requests

- Branch names: `type/kebab-case-description` (for example `fix/login-small-window`),
  using the commit types below; lowercase and hyphens only. Name branches by the
  kind of change, never by the tool that made it (no `codex/` or `claude/`
  prefixes). Add `-dev`/`-prod` only for a hotfix to that environment. Branch
  first; never commit directly to `main` or other long-lived branches.
- Commits: Conventional Commits, `type(scope): summary` with types `feat`, `fix`,
  `refactor`, `chore`, `docs`, `test`, `perf`, `ci`, `build`; imperative, lowercase,
  no trailing period, subject ≤ 72 characters. Keep messages to 1–2 lines; add a
  second line only for essential context such as a breaking change.
- Pull requests: one functionality per PR (if the title needs "and", split it).
  Keep pure refactors/renames separate from behaviour changes; docs and tests ship
  with the change they cover; unrelated fixes get their own branch and PR. Aim for
  under ~400 changed lines excluding tests and lockfiles, or explain why it cannot
  be split. Stack dependent work and name the base under "Depends on".
- PR title uses the commit format and becomes the squash-merge commit. Keep the
  description to one screen: What, Why, Changes (3–6 bullets), Testing, optional
  Depends on. Describe behaviour and motivation, not a file list; no pasted code
  or long logs. Call out anything a reviewer or deployer must do (env changes,
  migrations, redeploys) explicitly.

## Architecture and ownership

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
- `src/app/workspace/loading.rs`: CPU/memory/disk, socket and process placeholders.
- `src/app/docker/loading.rs`: grid/list and resource-tile placeholders.
- `assets/fonts/`: licensed Inter and JetBrains Mono static weights and provenance.
- `src/terminal.rs`: vt100 state, terminal painting, keyboard/mouse input,
  selection, scrollback, and terminal replies.
- `src/ssh.rs`: direct SSH authentication, channels, command execution, polling,
  and asynchronous task supervision. `Command` and `Event` are the UI boundary.
- `src/model.rs`: data types, remote command validation, and pure parsers.
- `src/model/telemetry.rs`: bounded Linux detail snapshots and network rate deltas.
- `src/logs.rs`: log parsing, viewer state, filters and polling.
- `src/logs/view.rs`: measured log controls, viewport, rows and expansion.
- `src/logs/details.rs`: bounded, syntax-colored JSON event details.
- `src/store.rs`: profiles, local credential files, and host-key pinning.
- `tests/support/server.rs`: loopback SSH protocol fixture, also reused by
  `examples/ssh_fixture.rs`. It is never a production service.
- `assets/Info.plist` and `scripts/build-macos.sh`: bundle metadata and packaging.
- `scripts/build-icon.sh`: generates `assets/Console.icns` from `assets/icon.png`.
- `scripts/cargo.sh`: selects a workspace-local toolchain when present.
- `scripts/third-party-notices.py`: license texts of linked crates for the bundle;
  `assets/licenses/` holds texts that crates omit. Packaging fails if one is missing.
- `scripts/profile-memory.py`: macOS measurements of owned, isolated QA processes.

Keep state with the feature that owns it. Keep fields private unless another
module needs them; expose a small method before exposing mutable internals.
Split substantial screen implementations into feature modules under `src/app/`
rather than growing one large file. Use direct functions and concrete types;
introduce a trait or generic abstraction only when real callers need it.
Prefer pure parsing/validation functions with focused tests over UI callbacks
that mix rendering, storage, and protocol operations.

## Rust and error handling

Use Rust 2024 conventions, descriptive names, small cohesive functions, and
`cargo fmt`. Keep dependencies locked. Review a crate's locally installed source
or documentation before relying on unfamiliar APIs. Avoid dependencies for
small tasks already covered by the standard library or current dependencies.

Use `Result` and contextual errors for network, file, and remote data
failures. Present actionable errors through the existing UI. Do not silently
replace meaningful failures with success. `unwrap`/`expect` are acceptable for
test assertions and documented internal invariants, not untrusted input.
Do not add broad lint suppressions or `unsafe` code. The manifest forbids unsafe
code and denies dead code and ignored must-use results in this crate.
Delete unused implementation/configuration instead of commenting it out.
Comments should explain invariants and tradeoffs; keep the module map current.

## UI, performance, and concurrency

Use `src/ui.rs` for fonts, colors, buttons, fields, and panel styling. Preserve
keyboard focus, disabled/hover states, shortcuts, minimum window size, popup
stack behavior, and modal dismissal. Verify both light and dark themes.
`docs/DESIGN.md` is the visual specification. Use logical pixels and
the existing responsive breakpoints. Preserve the measured 1280×800 layout,
left-aligned text, bounded long values, and functional native controls. The terminal
layout uses a 1440×900 design canvas scaled by 8/9 to 1280×800 native points;
keep its scale local to workspace controls and PTY cell measurements, not egui's
Retina zoom. Compact workspaces retain telemetry access through the chart control.
Short login windows tighten margins and hide the read-only SSH command preview so
the password form fits without a field cut at the scroll edge.
Quick actions target the focused live shell and Clear sends Ctrl+L; do not inject
prototype output, shell versions, CWDs, PTY names, latency or security claims.
The SSH handler publishes only cipher names and verified public fingerprints;
never retain key-exchange shared secrets. Extended host polls are supervised,
read-only, capped at 256 KiB, and run separately from CPU/Docker polling.
Each poll opens an SSH channel, so keep idle cadence low: one CPU sample command
every 3 s, host details every 10 s with firewall/fail2ban once a minute, and
`docker stats` only while the Docker view is visible.

Use shared vector loading visuals rather than default spinners. Pending, empty,
unavailable and stale states must remain distinct; never display zero counts as
pending data. Skeletons occupy the real content slots, remain decorative and
noninteractive, and use a low-cadence terminal cursor/character-cell animation
while visible. Avoid shimmer gradients and rounded placeholder pills. Reuse the
shared animation phase and avoid textures or unbounded caches. Keep existing
snapshots visible during refresh and preserve dismissal/cancel actions.

Keep network work off the egui thread. Preserve event-driven repaint requests (there is no fixed-rate frame loop; timed
content such as the clock, cursor blink and live logs requests its own wakeup),
bounded output delivery, command timeouts, polling cadence, and task cancellation
on disconnect/drop. Do not spawn detached tasks without an owner. Bound remote
output and keep credential material out of events, debug output, and fixtures.

Treat render calls as frequent: borrow records or share immutable snapshots
instead of deep-cloning collections every frame. Recompute expensive parsed or
filtered data when its inputs change; document cache ownership and invalidation.
Keep the fixed system-font byte cache shared: owned font buffers are copied by
egui's parsers. The 4096px atlas budget controls texture capacity, not Retina
scale; respect smaller renderer limits. Borrow framebuffer pixels for blur and
reuse text galleys. Keep scroll measurements when culling off-screen log widgets.
When changing these policies, measure macOS physical footprint with
`scripts/profile-memory.py` against a `qa` release build; RSS and executable size are different metrics.
Do not trade away Unicode, terminal semantics, accessibility, crypto algorithms,
credential protection, or UI features for smaller binaries. Measure size changes
using the same architecture, toolchain, release features, and signing state.
Keep unwind behavior unless a separately reviewed change justifies replacing it.

## Persistence and command safety

Keep the current profile JSON format and legacy profile import compatible.
Profile exports must never contain passwords, private keys, or passphrases.
Credentials belong in memory or `credentials.json` in the application data
directory, using the existing zeroizing types and read/write buffers. Local
credentials are not encrypted: keep owner-only file/directory permissions and
atomic private writes. Do not introduce Keychain access or a master-password
requirement without a user request. Keep profile exports free of credentials.
Do not read, log, alter, or delete the user's saved profiles or credential files
during development. Use temporary directories and synthetic credentials.

Keep trust-on-first-use host pinning and reject changed keys before authenticating.
Validate every container identifier, action, and log time range before composing
a remote shell command. Reuse `src/model.rs` validators. Never interpolate raw
user input into a shell command. Keep writes private and atomic via `write_private`.

## Verification and delivery

Use `./scripts/cargo.sh` so a workspace-local toolchain is selected when present:

```sh
./scripts/cargo.sh fmt --all --check
./scripts/cargo.sh clippy --locked --all-targets --all-features -- -D warnings
./scripts/cargo.sh test --locked
./scripts/cargo.sh test --locked --all-features
./scripts/build-macos.sh
```

The SSH regression test binds a temporary loopback port and invokes macOS
`ssh-keygen`; a sandbox denial is not a product failure. Run with the necessary
local-port access. Never bypass or delete a failing test to claim completion.
Add tests for changed behavior, cache invalidation, parsing, protocol boundaries,
and meaningful regressions. Avoid tests that merely restate trivial code.

UI tests cover scenes, both themes, supported sizes, text input, keyboard
activation, split identity, dropdowns, and modal focus. Keep fixtures isolated
from saved profiles and credential files. Use the optional `qa` feature for screenshots
as described in `docs/DESIGN.md`; never package it in the release app.

The release script builds with `--locked`, bundles icons, and verifies ad-hoc
signing. Deliver `dist/Console.app` and `dist/Console-macOS.zip`. Verify the
packaged executable matches the tested release binary. Report measured results
and remaining limits accurately: fixture tests cannot prove compatibility with
every real SSH server, Linux distribution, or Docker version. Do not claim a
performance gain from size measurements alone.
