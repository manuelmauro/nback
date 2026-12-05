#!/usr/bin/env bash
# Xcode's "Rust" build phase: builds the game binary for the device or the
# simulator and puts it where Xcode expects the app's executable. Based on
# Bevy's examples/mobile/build_rust_deps.sh.
set -euo pipefail

# Debug builds use the dev profile; Release the size-optimized ios-release.
if [[ "$CONFIGURATION" == "Debug" ]]; then
    PROFILE_FLAG=(--profile dev)
    PROFILE_DIR=debug
else
    PROFILE_FLAG=(--profile ios-release)
    PROFILE_DIR=ios-release
fi

# Share the repository's target directory, and its build cache, with the
# other builds.
export CARGO_TARGET_DIR="$SRCROOT/../target"

# Xcode puts its own toolchain first in PATH, which breaks linking build
# scripts for the Mac ("ld: library 'System' not found",
# rust-lang/rust#80817). Put cargo and the system's cc first, and keep the
# rest of PATH after them for wherever else cargo may be installed (CI).
export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin:/opt/homebrew/bin:$PATH"
cd "$SRCROOT/.."

EXECUTABLES=()
for arch in $ARCHS; do
    case "$arch" in
        arm64)
            if [[ "${LLVM_TARGET_TRIPLE_SUFFIX-}" == "-simulator" ]]; then
                TARGET=aarch64-apple-ios-sim
            else
                TARGET=aarch64-apple-ios
            fi
            ;;
        *)
            echo "error: unsupported architecture $arch (Intel simulators are excluded in the project)" >&2
            exit 2
            ;;
    esac
    cargo build "${PROFILE_FLAG[@]}" --target "$TARGET" --bin nback
    EXECUTABLES+=("$CARGO_TARGET_DIR/$TARGET/$PROFILE_DIR/nback")
done

lipo -create -output "$TARGET_BUILD_DIR/$EXECUTABLE_PATH" "${EXECUTABLES[@]}"
