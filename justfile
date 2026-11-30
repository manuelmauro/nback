# List available recipes
default:
    @just --list

# Setup development environment
setup:
    rustup component add rustfmt clippy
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

# Run the game with the dev profile
dev:
    cargo run

# Run the game with the release profile
release:
    cargo run --release

# Run the game with debug UI
run-debug:
    cargo run --features debug

# Run all CI checks (fmt, clippy, test, build)
ci: fmt clippy test build

# Generate documentation
doc:
    cargo doc --no-deps --open
