# PLAN — cavechip-8 CHIP-8 emulator

Goal: Rust cargo workspace (`chip8-core` library + `chip8-cli` binary) that passes the Timendus test ROMs, runs a game headless with scripted input, and plays in a terminal over SSH — all verified by real headless runs, not by claims.

## Milestones (ACCEPTANCE.md §2)
- M1 Build: `cargo build` / `cargo test` pass.
- M2 Test ROMs pass: `chip8-cli --frames N --screenshot out.ppm roms/<n>-*.ch8` exits 0, non-blank 64x32 frame; 1/2 render logos, 3/4/5/6/7 render pass text / known screens; goldens recorded.
- M3 Game runs: `chip8-cli --input keys.txt --frames 200 --screenshot out.ppm roms/br8kout.ch8` → title non-blank, post-input frame differs, goldens recorded.
- M4 Terminal play: `--tui roms/br8kout.ch8` → half-block 64x32 screen, 1234/QWER/ASDF/ZXCV keyboard, ~60Hz timers, exits on Esc.
- M5 Evidence: scripts/evidence.sh runs from verify.sh, writes frame.ppm + evidence.txt to git-dir/openloop-evidence/, ratchet in evidence.min raised, real output in NOTES.md.

## Increments (small, ordered — each one focused change, ~10 min)

- [ ] Wire the real ROM end-to-end (top of plan): no emulator exists yet, so the ROM cannot run. Build `chip8-core/` + `chip8-cli/` (files: `chip8-core/src/lib.rs`, `chip8-cli/src/main.rs`) so the command `cargo run --bin chip8-cli -- --frames 120 --screenshot /tmp/logo.ppm roms/1-chip8-logo.ch8` runs headless and exits 0 with a non-blank frame — then run the full ROM set. Do NOT start UX/TUI/CI work before this.
- [ ] M1: cargo workspace scaffold — `Cargo.toml` (workspace), `chip8-core/` lib skeleton (registers/memory/stack types + `Cpu::step` stub), `chip8-cli` skeleton (`--frames/--screenshot` arg parsing stub). `cargo build` succeeds.
- [ ] M1: core types + opcode dispatch skeleton — full CHIP-8 opcode table wired to `unimplemented!()` arms; `cargo test` passes (trivial unit test on construction).
- [ ] M1: `chip8-cli` `--frames N --screenshot out.ppm` — headless run writes PPM, exits 0 (blank frame is fine at this stage).
- [ ] M2: core arithmetic/logic/jump/load/store/skip-key opcodes + `cargo test` unit tests (one failing test per opcode group, then fixed).
- [ ] M2: I/O opcodes — 8xy draw (with wrap/clip quirk), display/timer tick, stack, keypad, delay/sound timers; unit tests.
- [ ] M2: quirks config (shift, load/store increment, jump-with-offset, vF reset, wrap/clip) with test-suite defaults; quirks test ROM path; unit test.
- [ ] M2: run 1–7 headless, verify each renders non-blank and shows pass text/logo; record golden frames + hashes in `roms/` (git-ignored) and reference comparison script.
- [ ] M2: check-milestones — `scripts/check-milestones.sh` runs the headless screenshots, asserts exit 0 + non-blank 64x32 + differ-from-blank per milestone, reports per-milestone PASS/FAIL.
- [ ] M3: `--input keys.txt` (frame number + key press/release) parsing + scripted key events in `chip8-cli`; `cargo test`.
- [ ] M3: game run — br8kout title screen non-blank; scripted moves + a shot → frame differs, non-blank; record golden frames for both; `cargo test`.
- [ ] M5: `scripts/evidence.sh` — runs the ROM/game headless, writes frame.ppm + evidence.txt to git-dir/openloop-evidence/, ratchets evidence.min; wire into verify.sh; real output pasted into NOTES.md.
- [ ] M4: TUI — `--tui` draws 64x32 screen with unicode half-blocks, ~60Hz timers, 1234/QWER/ASDF/ZXCV keypad, reads keyboard, exits on Esc (std-only, no external crates).
- [ ] [ux] Tester pass over M2: run each ROM like a user (`cargo run --bin chip8-cli -- --frames N --screenshot …`), confirm logos/pass text render, note anything unreadable/broken in NOTES.md.
- [ ] [ux] Tester pass over M3: run the game headless with the script like a player, confirm title → gameplay differs, note in NOTES.md.
- [ ] [ux] Tester pass over M4: run `--tui` over SSH-style terminal, move paddle with A/D, confirm rendering + Esc exit, note in NOTES.md.
- [ ] [devops] CI pipeline (`.github/workflows/ci.yml`) that builds from a fresh clone, runs verify.sh; set workspace version (0.1.0) + `CHANGELOG.md` entry.
- [ ] Final: `verify.sh` green end-to-end (build, clippy, fmt, test, evidence), confirm check-milestones.sh all PASS, update NOTES.md with final evidence output.
