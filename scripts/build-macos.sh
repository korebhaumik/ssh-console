#!/bin/sh
# Build a self-contained application for the current Mac's architecture.
set -eu
cd "$(dirname "$0")/.."
export MACOSX_DEPLOYMENT_TARGET=12.0
# Panic locations embed source paths; keep the builder's home folder out of them.
# Later remaps win, so list the most specific prefix last. The unit separator
# lets paths contain spaces.
cargo_home="${CARGO_HOME:-$HOME/.cargo}"
if [ -x "$PWD/.tools/cargo/bin/cargo" ]; then
  cargo_home="$PWD/.tools/cargo"
fi
separator="$(printf '\037')"
remap="--remap-path-prefix=$HOME=/home"
remap="$remap$separator--remap-path-prefix=$PWD=/console"
remap="$remap$separator--remap-path-prefix=$cargo_home=/cargo"
export CARGO_ENCODED_RUSTFLAGS="${CARGO_ENCODED_RUSTFLAGS:+$CARGO_ENCODED_RUSTFLAGS$separator}$remap"
./scripts/cargo.sh build --release --locked
if LC_ALL=C grep -aqF "$HOME/" target/release/ssh-console; then
  echo "error: the release binary contains paths from $HOME" >&2
  exit 1
fi
./scripts/build-icon.sh
bundle="$PWD/dist/Console.app"
mkdir -p "$bundle/Contents/MacOS" "$bundle/Contents/Resources"
mkdir -p "$bundle/Contents/Resources/Licenses"
# Keep any running instance's mapped executable intact during an update.
cp target/release/ssh-console "$bundle/Contents/MacOS/ssh-console.next"
mv -f "$bundle/Contents/MacOS/ssh-console.next" "$bundle/Contents/MacOS/ssh-console"
cp assets/Console.icns "$bundle/Contents/Resources/Console.icns"
cp LICENSE "$bundle/Contents/Resources/Licenses/Console-LICENSE.txt"
cp assets/fonts/*-OFL.txt "$bundle/Contents/Resources/Licenses/"
./scripts/third-party-notices.py "$bundle/Contents/Resources/Licenses/Third-Party-Notices.txt"
# The statically linked standard library ships its own notices with rustc.
rust_docs="$(./scripts/cargo.sh rustc --release --locked --quiet -- --print sysroot)/share/doc/rust"
cp "$rust_docs/COPYRIGHT-library.html" "$bundle/Contents/Resources/Licenses/Rust-Standard-Library.html"
cp assets/Info.plist "$bundle/Contents/Info.plist"
printf 'APPL????' > "$bundle/Contents/PkgInfo"
/usr/bin/plutil -lint "$bundle/Contents/Info.plist"
/usr/bin/codesign --force --sign - "$bundle"
/usr/bin/codesign --verify --strict "$bundle"
/usr/bin/ditto -c -k --sequesterRsrc --keepParent "$bundle" "$PWD/dist/Console-macOS.zip"
printf '\nBuilt: %s\n' "$bundle"
