# Tools

## Stack (from GOAL.md)
Rust, cargo workspace. No emulation crates; no `unsafe`.
- `chip8-core` — emulator core, no I/O.
- `chip8-cli` — terminal CLI binary (`chip8-cli`).

## Toolchain
- Rust stable, currently **1.100.1** (rustc/cargo 1.100.1, 2026-11-25).
- `rustfmt` 1.11.0 and `clippy` 0.1.100 (both in the toolchain).
- No other dependencies yet. Terminal handling may use one small crate (e.g. crossterm) or std only.
- ROMs in `roms/` (GPL-3.0 test suite + CC0 games); provenance in `roms/LICENSES.md`. Do not add ROMs.

## Commands (run from repo root)
- Build: `cargo build --workspace`
- Test: `cargo test --workspace`
- Lint: `cargo clippy --all-targets --all-features -- -D warnings`
- Format check: `cargo fmt --all -- --check` (fix with `cargo fmt --all`)
- Full check: `./verify.sh` (fmt + clippy + test + build; exits non-zero on failure)

## Gotchas
- `verify.sh` requires `cargo`, `rustfmt` and `clippy` on PATH.
- `cargo fmt`/`clippy` need the components installed (`rustup component add rustfmt clippy`).
- Workspace builds from the root; do not run cargo from inside a crate.
- `chip8-cli` is a binary crate; the smoke test uses `CARGO_BIN_EXE_chip8-cli` (integration tests only).
- Build output goes to `target/` (gitignored); never commit binaries or build artifacts.
- GOAL.md defines the target (TUI, `--headless`, timers, keypad map); the emulator itself is not implemented yet — the workspace is a bootstrap skeleton. `chip8-cli` currently prints a version line and does nothing else.
