#!/bin/sh
# verify.sh -- run this repo's own checks. Exits non-zero on failure.
set -e
cd "$(dirname "$0")"

if [ ! -f Cargo.toml ]; then
    echo "verify.sh: FAIL - no Cargo.toml found; the chip8-core/chip8-cli workspace is not set up yet (see TOOLS.md)" >&2
    exit 1
fi

echo "== cargo fmt --check =="
cargo fmt --check

echo "== cargo clippy =="
cargo clippy --workspace --all-targets -- -D warnings

echo "== cargo test =="
cargo test --workspace

echo "verify.sh: OK"
