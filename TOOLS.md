# TOOLS — cavechip-8

Status: **bootstrap / pre-implementation**. This repo currently contains no code
(no Cargo.toml, no sources, no test harness). GOAL.md specifies the intended
stack; everything below that is marked "planned" is not yet in the tree.

## Detected / intended stack
- Language: Rust (per GOAL.md) — cargo workspace: `chip8-core` library + `chip8-cli` binary.
- Build system: Cargo (workspace). Not created yet.
- Test runner: `cargo test` (planned). Not created yet.
- Linter/formatter: `cargo clippy` / `cargo fmt` (planned).
- External tools needed: `cargo` / `rustc` (1.100.1 verified present in `~/.cargo/bin`).
- No GUI, no external emulation crates (GOAL.md constraint).

## Commands (once implemented)
- Build: `cargo build`
- Test: `cargo test`
- Lint: `cargo clippy --all-targets -- -D warnings`
- Format check: `cargo fmt --check`
- Headless run (once implemented): `chip8-cli --frames N --screenshot out.ppm roms/<rom>.ch8`

## Gotchas / notes
- roms/ is committed in git despite GOAL.md saying ROMs are git-ignored
  ("Test ROMs and game ROMs live in roms/ (git-ignored); never commit them").
  Flagged, not changed.
- Test ROMs (1-7) are GPL-3.0 Timendus suite; games (br8kout, danm8ku) are CC0.
  See roms/LICENSES.md.
- GOAL.md requires `scripts/evidence.sh` (ratchet in git-dir/openloop-evidence/)
  before feature work; not created in bootstrap.
- `.gitignore` already covers build output (target/, *.o, *.rlib, ...) but not `roms/`.

## verify.sh
Runs the repo's build/check/tests. Exits non-zero ("not yet implemented") until
`Cargo.toml` exists. See verify.sh.
