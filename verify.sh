#!/bin/sh
# Verify the repo builds and tests pass.
# Exits non-zero on any failure. Fails clearly (not silently) when the
# workspace does not exist yet.
set -e
cd "$(dirname "$0")"

if ! command -v cargo >/dev/null 2>&1; then
    echo "verify: cargo not found on PATH (install Rust: https://rustup.rs)" >&2
    exit 1
fi

if [ ! -f Cargo.toml ]; then
    echo "verify: no Cargo.toml — the chip8 workspace does not exist yet; nothing to build or test" >&2
    exit 1
fi

echo "verify: cargo check"
cargo check --workspace --all-targets

echo "verify: cargo test"
cargo test --workspace

if command -v cargo-clippy >/dev/null 2>&1 || cargo clippy --version >/dev/null 2>&1; then
    echo "verify: cargo clippy"
    cargo clippy --workspace --all-targets
fi

echo "verify: OK"
