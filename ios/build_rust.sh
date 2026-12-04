#!/usr/bin/env bash
# Xcode pre-build phase: compile the Rustudio editor for the selected iOS
# platform and stage the static library where the linker can find it.
set -euo pipefail

# Xcode's build environment may not include rustup or Homebrew in PATH.
export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:$PATH"
export IPHONEOS_DEPLOYMENT_TARGET="${IPHONEOS_DEPLOYMENT_TARGET:-26.0}"

ROOT="$(cd "$PROJECT_DIR/.." && pwd)"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
cd "$ROOT"

if [ "${PLATFORM_NAME:-iphoneos}" != "iphoneos" ]; then
  echo "Rustudio's current iOS target is device-only (arm64); got ${PLATFORM_NAME:-unset}" >&2
  exit 2
fi

if [ "${CONFIGURATION:-Debug}" = "Release" ]; then
  PROFILE="release"
  cargo build --lib --release --target aarch64-apple-ios
else
  PROFILE="debug"
  cargo build --lib --target aarch64-apple-ios
fi

DEST="$PROJECT_DIR/rustlib/iphoneos"
mkdir -p "$DEST"
cp -f "$CARGO_TARGET_DIR/aarch64-apple-ios/$PROFILE/librustudio.a" "$DEST/librustudio.a"
echo "build_rust.sh: staged $DEST/librustudio.a"
