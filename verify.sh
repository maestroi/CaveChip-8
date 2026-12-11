#!/bin/sh
# Runs this repo's build/check + tests. Exits non-zero on failure.
set -e
cd "$(dirname "$0")"

echo "== cargo fmt =="
cargo fmt --all -- --check

echo "== cargo clippy =="
cargo clippy --all-targets --all-features -- -D warnings

echo "== cargo test =="
cargo test --workspace

echo "== cargo build =="
cargo build --workspace

echo "verify.sh: OK"
