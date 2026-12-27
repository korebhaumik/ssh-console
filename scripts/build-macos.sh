#!/bin/sh
# Build a self-contained application for the current Mac's architecture.
set -eu
cd "$(dirname "$0")/.."
export MACOSX_DEPLOYMENT_TARGET=12.0
./scripts/cargo.sh build --release --locked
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
