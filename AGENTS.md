# Console: contributor and agent guide

## Product and scope

Console is a native macOS SSH, terminal, Linux telemetry, and Docker client.
It is a Rust binary rendered with egui/eframe and connects directly using russh
on Tokio. Keep the blue/zinc appearance, both themes, accessibility, native
file dialogs, and the existing workflows. `README.md` defines the supported
features and shortcuts; `docs/UI.md` describes the visual language.

Work on a `codex/<description>` branch unless the user specifies another branch.
Inspect `git status` before editing and preserve existing work. Do not commit to
or push `main`, reset changes, rewrite history, or publish without authorization.
Do not launch or terminate the user's app or connect to saved hosts to test.

## Architecture and ownership

- `src/main.rs`: native window and application startup. Keep this small.
- `src/app.rs`: `Console` state, connection lifecycle, backend event handling,
  workspace, terminal layouts, and telemetry presentation.
- `src/app/connection.rs`: login, authentication form, and profile import UI.
- `src/app/docker.rs`: Docker sidebar/dashboard, actions, and inspect modal.
- `src/app/fixtures.rs`: synthetic scenes, compiled only for tests or `qa`.
- `src/app/tests.rs`: headless UI interaction and layout regression tests.
- `src/ui.rs`: shared palette, fonts, vector icons, and reusable controls.
- `src/terminal.rs`: vt100 state, terminal painting, keyboard/mouse input,
  selection, scrollback, and terminal replies.
- `src/ssh.rs`: direct SSH authentication, channels, command execution, polling,
  and asynchronous task supervision. `Command` and `Event` are the UI boundary.
- `src/model.rs`: data types, remote command validation, and pure parsers.
- `src/logs.rs`: log parsing, viewer state, filters, polling, and rendering.
- `src/store.rs`: profile persistence, Keychain, and host-key pinning.
- `tests/support/server.rs`: loopback SSH protocol fixture, also reused by
  `examples/ssh_fixture.rs`. It is never a production service.
- `assets/Info.plist` and `scripts/build-macos.sh`: bundle metadata and packaging.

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

Use `Result` and contextual errors for network, file, Keychain, and remote data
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

Keep network work off the egui thread. Preserve event-driven repaint requests,
bounded output delivery, command timeouts, polling cadence, and task cancellation
on disconnect/drop. Do not spawn detached tasks without an owner. Bound remote
output and keep credential material out of events, debug output, and fixtures.

Treat render calls as frequent: borrow records or share immutable snapshots
instead of deep-cloning collections every frame. Recompute expensive parsed or
filtered data when its inputs change; document cache ownership and invalidation.
Do not trade away Unicode, terminal semantics, accessibility, crypto algorithms,
credential protection, or UI features for smaller binaries. Measure size changes
using the same architecture, toolchain, release features, and signing state.
Keep unwind behavior unless a separately reviewed change justifies replacing it.

## Persistence and command safety

Keep the current profile JSON format and legacy profile import compatible.
Profile exports must never contain passwords, private keys, or passphrases.
Credentials belong in memory or macOS Keychain, using the existing zeroizing
types. Do not read, log, alter, or delete the user's saved profiles or Keychain
items during development. Use temporary directories and synthetic credentials.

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
from saved profiles and Keychain. Use the optional `qa` feature for screenshots
as described in `README.md`; never package it in the release app.

The release script builds with `--locked`, bundles icons, and verifies ad-hoc
signing. Deliver `dist/Console.app` and `dist/Console-macOS.zip`. Verify the
packaged executable matches the tested release binary. Report measured results
and remaining limits accurately: fixture tests cannot prove compatibility with
every real SSH server, Linux distribution, or Docker version. Do not claim a
performance gain from size measurements alone.
