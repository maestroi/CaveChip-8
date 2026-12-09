#!/bin/sh
# verify.sh — repo build/check + tests. Exits non-zero on failure.
set -eu

cd "$(dirname "$0")"

if [ ! -f Cargo.toml ]; then
  echo "verify: FAIL — no Cargo.toml: emulator not implemented yet (see GOAL.md)" >&2
  exit 1
fi

cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo build
cargo test
echo "verify: OK"
