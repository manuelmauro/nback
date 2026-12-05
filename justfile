# List available recipes
default:
    @just --list

# Setup development environment (rust-toolchain.toml pins the toolchain,
# its components and the wasm target)
setup:
    rustup toolchain install
    just install-wasm-bindgen
    cargo fetch
    lefthook install

# Cleanup compilation outputs
clean:
    cargo clean

# Check the code format
fmt-check:
    cargo fmt --all -- --check

# Format the code
fmt:
    cargo fmt --all

# Run rust clippy with debug profile
clippy:
    cargo clippy --all --all-targets --all-features -- -D warnings

# Run rust clippy for the browser build
clippy-wasm:
    cargo clippy --target wasm32-unknown-unknown -- -D warnings

# Run rust clippy for the iOS build (the device and simulator share the code)
clippy-ios:
    rustup target add aarch64-apple-ios
    cargo clippy --target aarch64-apple-ios -- -D warnings

# Run rust clippy with release profile
clippy-release:
    cargo clippy --release --all --all-targets --all-features -- -D warnings

# Check code with debug profile
check:
    cargo check --all-features

# Check code with release profile
check-release:
    cargo check --release --all-features

# Build all binaries with debug profile
build:
    cargo build --all-features

# Build all binaries with release profile
build-release:
    cargo build --release --all-features

# Run all unit tests with debug profile
test:
    cargo test --all --all-features

# Run all unit tests with release profile
test-release:
    cargo test --release --all --all-features

# Run the game with the dev profile. Bevy is linked dynamically for faster
# incremental builds (dev only, never ship this).
dev *args:
    cargo run --features bevy/dynamic_linking {{args}}

# Run the game with the release profile
release:
    cargo run --release

# Install the wasm-bindgen CLI matching the wasm-bindgen version in Cargo.lock
install-wasm-bindgen:
    #!/usr/bin/env bash
    set -euo pipefail
    version="$(cargo metadata --format-version 1 | jq -r '.packages[] | select(.name == "wasm-bindgen") | .version')"
    if [ "$(wasm-bindgen --version 2>/dev/null)" = "wasm-bindgen $version" ]; then
        echo "wasm-bindgen $version is already installed"
    else
        # --force: a cached ~/.cargo/bin may hold a binary cargo has no record of
        cargo install wasm-bindgen-cli --locked --force --version "$version"
    fi

# Build the browser version into target/web and zip it for itch.io
web:
    #!/usr/bin/env bash
    set -euo pipefail
    cargo build --profile wasm-release --target wasm32-unknown-unknown
    rm -rf target/web target/nback-web.zip
    wasm-bindgen --target web --no-typescript --remove-name-section \
        --out-dir target/web --out-name nback \
        target/wasm32-unknown-unknown/wasm-release/nback.wasm
    if command -v wasm-opt >/dev/null; then
        wasm-opt -Oz --all-features -o target/web/nback_bg.wasm target/web/nback_bg.wasm
    else
        echo "wasm-opt (binaryen) not found, skipping the extra size pass"
    fi
    cp -R wasm/index.html wasm/privacy.html wasm/restart-audio-context.js wasm/manifest.webmanifest wasm/sw.js wasm/icons target/web/
    (cd target/web && zip -qr ../nback-web.zip .)
    ls -lh target/web/nback_bg.wasm target/nback-web.zip

# Build the game's native library for arm64 Android into the Gradle project
# (needs the Android SDK and NDK, with ANDROID_HOME set, a JDK 17+ and
# `cargo install cargo-ndk`)
android-lib:
    rustup target add aarch64-linux-android
    cargo ndk -t arm64-v8a -P 26 -o android/app/src/main/jniLibs \
        build --lib --profile android-release

# Build a debug-signed APK for arm64 phones
android: android-lib
    cd android && ./gradlew assembleDebug
    cp android/app/build/outputs/apk/debug/app-debug.apk target/nback-debug.apk
    @echo "APK: target/nback-debug.apk"

# Build a release APK (to sideload) and App Bundle (for Google Play), both
# signed with the keystore in ANDROID_KEYSTORE_PATH (plus
# ANDROID_KEYSTORE_PASSWORD, ANDROID_KEY_ALIAS, ANDROID_KEY_PASSWORD)
android-release:
    #!/usr/bin/env bash
    set -euo pipefail
    if [ -z "${ANDROID_KEYSTORE_PATH:-}" ]; then
        echo "ANDROID_KEYSTORE_PATH is not set: cannot sign the release build" >&2
        exit 1
    fi
    just android-lib
    (cd android && ./gradlew assembleRelease bundleRelease)
    mkdir -p target
    cp android/app/build/outputs/apk/release/app-release.apk target/nback-release.apk
    cp android/app/build/outputs/bundle/release/app-release.aab target/nback-release.aab
    echo "APK: target/nback-release.apk"
    echo "AAB: target/nback-release.aab"

# Install the debug APK on the connected device and start it
android-run: android
    adb install -r target/nback-debug.apk
    adb shell am start -n dev.nutsandbolts.nback/.MainActivity

# Build the iOS app for the simulator (needs Xcode)
ios-sim:
    rustup target add aarch64-apple-ios-sim
    xcodebuild -project ios/nback.xcodeproj -scheme nback -configuration Debug \
        -sdk iphonesimulator -derivedDataPath ios/build build

# Build, install and launch the iOS app on a booted simulator (or the first
# available iPhone simulator)
ios-sim-run: ios-sim
    #!/usr/bin/env bash
    set -euo pipefail
    device="$(xcrun simctl list devices booted | grep -Eo '[0-9A-F-]{36}' | head -1 || true)"
    if [ -z "$device" ]; then
        device="$(xcrun simctl list devices available | grep -m1 iPhone | grep -Eo '[0-9A-F-]{36}')"
        xcrun simctl boot "$device"
    fi
    # Xcode 27 replaced Simulator.app with DeviceHub; without either window
    # the simulator runs headless (the game's audio still plays).
    open -a "$(xcode-select -p)/../Applications/DeviceHub.app" 2>/dev/null || open -a Simulator
    xcrun simctl install "$device" ios/build/Build/Products/Debug-iphonesimulator/nback.app
    xcrun simctl launch --console-pty "$device" dev.nutsandbolts.nback

# Build the iOS app for an iPhone. Set your team in Xcode first (Signing &
# Capabilities), or pass DEVELOPMENT_TEAM=<team id>.
ios-device:
    rustup target add aarch64-apple-ios
    xcodebuild -project ios/nback.xcodeproj -scheme nback -configuration Release \
        -sdk iphoneos -derivedDataPath ios/build -allowProvisioningUpdates build

# Build the browser version and serve it on http://localhost:8000
web-serve: web
    python3 -m http.server 8000 -d target/web

# Run all CI checks (fmt, clippy for native and wasm, test, build)
ci: fmt clippy clippy-wasm test build

# Synthesize the spoken letters of the sound cue (needs espeak-ng)
letters:
    scripts/synth-letters.sh

# Render the soundtrack loop (needs oggenc from vorbis-tools)
soundtrack:
    #!/usr/bin/env bash
    set -euo pipefail
    wav="$(mktemp -t drift).wav"
    cargo run --release --manifest-path tools/soundtrack/Cargo.toml -- "$wav"
    oggenc -Q -q 3 -o assets/audio/drift.ogg "$wav"
    rm "$wav"
    ls -lh assets/audio/drift.ogg

# Generate documentation
doc:
    cargo doc --no-deps --open
