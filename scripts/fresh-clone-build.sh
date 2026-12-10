#!/bin/sh
# Build the workspace from a fresh clone in a temp dir (cargo package-style).
# Exits non-zero if the clone or build fails. Usage: scripts/fresh-clone-build.sh [repo-path]
set -e
REPO="${1:-.}"
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
git clone --quiet "$REPO" "$TMP/clone"
cd "$TMP/clone"
cargo build --workspace
cargo test --workspace
echo "fresh-clone-build: OK"
