# Tools

Detected on 2026-12-10 by inspecting the repo. Status: **bootstrap** — the workspace
does not exist yet. GOAL.md describes the intended stack; nothing is implemented
until the build loop creates it.

## Language / stack
- Rust (per GOAL.md): a cargo workspace with a `chip8-core` library and a `chip8-cli`
  binary that plays the ROMs in `roms/` in a terminal.
- No source code, `Cargo.toml`, tests, or lint config exist yet. Do not assume
  commands below succeed today; they are the intended commands.

## Build system
- Cargo workspace (not created yet). Expected layout:
  `chip8-core/` (library) + `chip8-cli/` (binary), root `Cargo.toml`.
- Build/run: `cargo build` / `cargo run --bin chip8-cli -- <args>`

## Test runner
- `cargo test --workspace` (not present yet; no test files exist).

## Lint / format
- `cargo clippy --workspace --all-targets` (clippy 0.1.100 present)
- `cargo fmt` (rustfmt 1.11.0-stable present) — not enforced yet

## Versions (verified on this machine, 2026-12-10)
- cargo 1.100.1
- rustc 1.100.1 (20ddd0171 2026-11-25)
- cargo-clippy 0.1.100 (20ddd01716 2026-11-25)
- rustfmt 1.11.0-stable (20ddd01716 2026-11-25)

## Gotchas
- `verify.sh` currently fails by design: there is no `Cargo.toml`, so there is nothing
  to build or test. It will pass once the workspace exists. Do not treat the current
  failure as a regression.
- `roms/` holds fixture ROMs (Timendus test suite, GPL-3.0; Br8kout/Danm8ku, CC0 —
  see `roms/LICENSES.md`). They are test fixtures, not code; never commit build output.
- `.gitignore` already excludes build output (`target/`, `*.rlib`, etc.) — keep it that way.
- ROMs are binary fixtures; do not modify them.
- Evidence rule from GOAL.md: nothing counts as working until a command's real output
  is shown; `scripts/evidence.sh` (to be created) ratchets a minimum evidence level.
