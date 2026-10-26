# Native cleanup and optimization

Measured on 26 October 2026 on Apple Silicon, using the workspace Cargo 1.99.1
and the existing dependency lockfile. The baseline is the native app after the
UI polish, before this cleanup. The baseline and final deliverables use the
same architecture, default release features, macOS 12 deployment target, and
ad-hoc packaging workflow.

| Artifact | Before (bytes) | After (bytes) | Reduction |
| --- | ---: | ---: | ---: |
| Stripped release executable (`target/release/ssh-console`) | 11,430,288 | 6,972,176 | 39.00% |
| Signed application ZIP (`dist/Console-macOS.zip`) | 5,882,610 | 4,279,149 | 27.26% |

The signed bundle executable is 6,931,792 bytes. Signing replaces the linker's
reserved signature, so its size differs from the raw release executable.
Mach-O UUIDs match. Executable contents match after removing signatures and
normalizing the resulting `__LINKEDIT` mapping-size difference. The app passes
`codesign --verify --strict`, the plist passes `plutil -lint`, and the ZIP passes
`unzip -t`.

## Changes and boundaries

- Release optimization changes from level 3/thin LTO to size optimization
  (`s`), full LTO, and one code generation unit. Symbol stripping remains on;
  panic unwinding remains unchanged. Full LTO increases link time. No startup,
  terminal throughput, or end-to-end speed improvement is claimed from these
  size measurements.
- Regex features now include only the Unicode tables needed by the fixed log
  patterns: Unicode case folding and Perl character classes (`\d`, `\s`). The
  optimized match engines remain enabled. No regex pattern or user-visible
  search behavior changes. There is no user-supplied regex API in this app.
- Docker events become shared immutable snapshots. Sidebar/dashboard redraws
  clone a reference-counted handle instead of every container and its strings;
  actual user actions still copy only the selected container as needed.
- Log refresh skips reparsing unchanged tails. Severity counts update with new
  content, and filtered indices update when content, query, or severity changes.
  An empty query avoids lowercase copies of every line. Failed refreshes retain
  the last successful output; copy/export continue using its original text.
- Connection and Docker screen implementations move under `src/app/` without
  changing their controls, layouts, IDs, shortcuts, or lifecycle. Fixture scenes
  and UI tests have their own modules. The main application file decreases from
  2,666 to 1,206 lines. Log internals are private to the feature module.
- Unused cargo-bundle metadata, a leftover web favicon, and obsolete Node/Next
  ignore rules are removed. Bundle metadata remains in `assets/Info.plist`.
  No unused production functions were reported by Rust/Clippy. Crate lints now
  deny dead code and ignored must-use results, and forbid unsafe code.
- `AGENTS.md` replaces obsolete Next.js guidance with the native architecture,
  ownership rules, coding conventions, security invariants, and verification
  workflow. SSH algorithms, accessibility, fallback fonts, native dialogs,
  profile formats, and credential storage remain enabled.

## Validation

All commands succeeded:

```sh
./scripts/cargo.sh fmt --all --check
./scripts/cargo.sh clippy --locked --offline --all-targets --all-features -- -D warnings
./scripts/cargo.sh test --locked --offline
./scripts/cargo.sh test --locked --offline --all-features
./scripts/cargo.sh test --release --locked --offline
./scripts/build-macos.sh
```

Each test configuration passes 17 tests. Coverage includes actual loopback SSH
traffic, password and encrypted-key authentication, concurrent shells, resize
and input, exec results, telemetry, Docker stats/actions/inspect/logs, disconnect,
host-key pinning, credential-free profile serialization, terminal controls,
UI interactions and layouts, both themes, and minimum window sizes. New tests
exercise Unicode log boundaries/case, unchanged refreshes, search/severity cache
invalidation, error recovery, and empty output.

The SSH fixture needs permission to bind temporary loopback ports. It uses
synthetic data and temporary credentials. No saved hosts or Keychain items were
used. Existing tests and application methods were retained during extraction;
the connection presentation implementation was also compared to the baseline.
These checks found no regressions within their coverage; compatibility with
every real SSH server, Linux distribution, and Docker version remains outside
the fixture's scope.
