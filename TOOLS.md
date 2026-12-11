# Tools / environment

Repo: CHIP-8 emulator (see GOAL.md). Intended stack: **Rust**, cargo workspace with
`chip8-core` (library) + `chip8-cli` (binary).

## Toolchain (verified 2026-12-11)

- cargo 1.100.1 (`cargo --version`)
- rustc 1.100.1 (`rustc --version`)
- cargo-clippy 0.1.100 (`cargo clippy --version`)
- cargo-fmt / rustfmt 1.11.0-stable (`cargo fmt --version`)
- No external crates allowed by GOAL.md (std-only for terminal/image output; no unsafe).

## Commands

Run from the repo root:

- Build: `cargo build --workspace`
- Test: `cargo test --workspace`
- Lint: `cargo clippy --workspace --all-targets -- -D warnings`
- Format check: `cargo fmt --check`
- verify.sh: `./verify.sh` (fmt + clippy + tests; exits non-zero on failure)

## Gotchas

- **The Rust workspace is not set up yet.** There is no `Cargo.toml` and no source
  code (only GOAL.md, .gitignore, roms/). Every cargo command fails until
  `chip8-core` + `chip8-cli` are created. `verify.sh` reports this and exits 1.
- `target/` contains stale build output from a previous attempt that died mid-run.
  It is untracked and gitignored (see .gitignore); do not commit it.
- `roms/` holds binary fixtures, not source: GPL-3.0 test suite (1-chip8-logo,
  2-ibm-logo, 3-corax+, 4-flags, 5-quirks, 6-keypad, 7-beep) and CC0 games
  (br8kout, danm8ku). Sources/licences in `roms/LICENSES.md`. Never commit ROM
  changes or link them into the emulator.
- Quirks ROM (`5-quirks.ch8`) is a non-goal (see GOAL.md); do not chase it.
- GOAL.md evidence rule: before feature work, `scripts/evidence.sh` must exist and
  be run from verify.sh, saving `frame.ppm` + `evidence.txt` under
  `$(git rev-parse --git-dir)/openloop-evidence/` with a ratchet in `evidence.min`.
  Not present yet (pre-feature-work bootstrap state).
- No network/GUI assumptions: tests and evidence must run headless over SSH.
