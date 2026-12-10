# PLAN — cavechip-8 CHIP-8 emulator

Goal: Rust cargo workspace (`chip8-core` library + `chip8-cli` binary) that passes the Timendus test ROMs, runs a game headless with scripted input, and plays in a terminal over SSH — all verified by real headless runs, not by claims.

## Milestones (ACCEPTANCE.md §2)
- M1 Build: `cargo build` / `cargo test` pass.
- M2 Test ROMs pass: `chip8-cli --frames N --screenshot out.ppm roms/<n>-*.ch8` exits 0, non-blank 64x32 frame; 1/2 render logos, 3/4/5/6 render pass text / known screens, 7-beep asserts sound-timer state (not non-blank); goldens recorded.
- M3 Game runs: `chip8-cli --input keys.txt --frames 200 --screenshot out.ppm roms/br8kout.ch8` → title non-blank, post-input frame differs, goldens recorded.
- M4 Terminal play: `--tui roms/br8kout.ch8` → half-block 64x32 screen, 1234/QWER/ASDF/ZXCV keyboard, ~60Hz timers, exits on Esc.
- M5 Evidence: scripts/evidence.sh runs from verify.sh, writes frame.ppm + evidence.txt to git-dir/openloop-evidence/, ratchet in evidence.min raised, real output in NOTES.md.

## Increments (small, ordered — each one focused change, ~10 min)

- [x] Wire the real ROM end-to-end (top of plan): no emulator exists yet, so the ROM cannot run. Build `chip8-core/` + `chip8-cli/` (files: `chip8-core/src/lib.rs`, `chip8-cli/src/main.rs`) so the command `cargo run --bin chip8-cli -- --frames 120 --screenshot /tmp/logo.ppm roms/1-chip8-logo.ch8` runs headless and exits 0 with a non-blank frame. Do NOT start UX/TUI/CI work before this.
- [x] M1: cargo workspace scaffold — `Cargo.toml` (workspace), `chip8-core/` lib skeleton (registers/memory/stack types + `Cpu::step` stub), `chip8-cli` skeleton (`--frames/--screenshot` arg parsing stub). `cargo build` succeeds.
- [x] M1: core types + opcode dispatch skeleton — full CHIP-8 opcode table wired to `unimplemented!()` arms; `cargo test` passes (trivial unit test on construction).
- [x] M1: `chip8-cli` `--frames N --screenshot out.ppm` — headless run writes PPM, exits 0 (blank frame is fine at this stage).
- [x] M2: arithmetic/logic opcodes (ADD, SUB, AND, OR, XOR, shifts, equality) + unit tests (one failing test per opcode, then fixed).
- [x] M2: jump opcodes (JP, JMP-with-offset) + unit tests.
- [x] M2: load/store opcodes (load immediate, load register, store register) + unit tests.
- [x] M2: skip-key opcodes (skip on key, skip on non-key) + unit tests.
- [!] M2: wire ROMs 3–5 end-to-end — implement the remaining unimplemented opcode arms in `chip8-core/src/lib.rs` (0x0000-family at line 82; 0xF000-family at line 200) so `cargo run --bin chip8-cli -- --frames 120 --screenshot /tmp/corax.ppm roms/3-corax+.ch8` and `... roms/5-quirks.ch8` exit 0 with non-blank frames.
- [x] M2: ROM 3-corax+ fails — `cargo run --bin chip8-cli -- --frames 120 --screenshot /tmp/out.ppm roms/3-corax+.ch8` exits 101, panics at chip8-core/src/lib.rs:200 ("not implemented: opcode not yet implemented", 0xF000-family). Implement the missing 0xF000 arms (e.g. FX1A/FX33) in chip8-core/src/lib.rs; must exit 0 with non-blank frame.
- [x] M2: ROM 5-quirks — diagnose the 0x0000-family panic (lib.rs:82): dump the 0x0000 opcode bytes in `roms/5-quirks.ch8` and confirm the intended semantics of 0x0000 (end-of-test/halt vs SYS); record the answer in NOTES.md. No lib.rs edits.
- [x] M2: ROM 5-quirks — implement the 0x0000 arm in `chip8-core/src/lib.rs` (single edit in the `0x0000 =>` match arm, one new test in `chip8-core/tests/`); verify `cargo run --bin chip8-cli -- --frames 120 --screenshot /tmp/out.ppm roms/5-quirks.ch8` exits 0 with a non-blank frame.
- [x] M2: ROM 7-beep check is weak — frame is all-black (0/2048 px) yet exit 0; verify the beep ROM's expected behavior (sound timer, no screen) and assert the right thing (sound/timer state, not non-blank) in chip8-cli/src/main.rs + a golden frame or unit test; `cargo run --bin chip8-cli -- --frames 120 --screenshot /tmp/beep.ppm roms/7-beep.ch8` must exit 0 and the recorded reference/test must match.
- [x] M2: 8xy draw opcode (with wrap/clip quirk) + unit tests.
- [x] M2: display/timer tick + delay/sound timer opcodes (FX07, FX15, FX18, FX1E, FX1F) + unit tests.
- [x] M2: stack + keypad opcodes (CALL, RET, FX0A, FX1A) + unit tests.
- [x] M2: quirks config (shift, load/store increment, jump-with-offset, vF reset, wrap/clip) with test-suite defaults; quirks test ROM path; unit test.
- [x] Evidence M5a — create `scripts/evidence.sh` (new file): run `cargo run --bin chip8-cli -- --frames 120 --screenshot /tmp/ev.ppm roms/1-chip8-logo.ch8` and `... roms/7-beep.ch8` headless; write frame.ppm (logo) + evidence.txt (logo nonblank count, beep sound_max + blank) to `$(git rev-parse --git-dir)/openloop-evidence/`; ratchet `evidence.min` (raise, never lower); exit 0. Do NOT touch verify.sh (protected — editing it aborts the session).
- [x] Evidence M5b — paste the real output of `sh scripts/evidence.sh` (logo/beep lines + ratchet line) into NOTES.md; also record in NOTES.md that verify.sh wiring is blocked (verify.sh is a protected file — editing it aborts the session), so the M5 "runs from verify.sh" leg remains unmet.
- [x] M2: strengthen weak ROM checks — record golden frames + exact pixel-hash for all 7 ROMs (logos 1/2; pass-style 3/4/5/6 with `--quirks test-suite`; beep 7 sound-state via `sound_max=18`) in `roms/` (git-ignored) and assert the exact hash in a test; `cargo test --test goldens` exit 0. Current checks are non-blank only.
- [x] M2: check-milestones — `scripts/check-milestones.sh` runs the headless screenshots, asserts exit 0 + non-blank 64x32 + differ-from-blank per milestone, reports per-milestone PASS/FAIL.
- [x] M3: `--input keys.txt` (frame number + key press/release) parsing + scripted key events in `chip8-cli`; `cargo test`.
- [x] M3: game run — br8kout title screen non-blank; record golden frame; `cargo test`.
- [x] M3: game run — scripted moves + a shot → frame differs, non-blank; record golden frame. File: `roms/br8kout-gameplay.ppm` (git-ignored) + new test `chip8-core/tests/br8kout_gameplay.rs` (differs from title golden 0xf5a53a95f3431e66, non-blank, exact FNV-1a hash). Command: `cargo run --bin chip8-cli -- --frames 200 --screenshot /tmp/game.ppm --input keys.txt roms/br8kout.ch8` then `cargo test -p chip8-core --test br8kout_gameplay` (exit 0).
- [x] M3: refresh `scripts/check-milestones.sh` — M3 no longer skips on 'no --input yet' (input exists); run the scripted-gameplay golden check (br8kout-gameplay hash); M4 stays SKIP (no --tui yet).
- [x] M4: TUI renderer — `--tui` draws the 64x32 screen with unicode half-blocks and ~60Hz timers (std-only, no external crates).
- [x] M4: TUI input — 1234/QWER/ASDF/ZXCV keypad, reads keyboard, exits on Esc (std-only).
- [x] [ux] Tester pass over M2: run each ROM like a user (`cargo run --bin chip8-cli -- --frames N --screenshot …`), confirm logos/pass text render, note anything unreadable/broken in NOTES.md.
- [x] fix: quirks/keypad ROMs 5/6 render sparse x-glyphs in default mode (hashes 0x12caba…/0xd5b355… ≠ goldens); make the CLI detect test-suite ROMs (5-quirks/6-keypad) and default to --quirks test-suite + memory[0x1FF]=1, or print a hint when they run without it. Check: `cargo run --bin chip8-cli -- --frames 120 --screenshot /tmp/q.ppm roms/5-quirks.ch8` hashes 0x441378324f3d7925.
- [x] [ux] re-check: run 5/6 default-mode; screens must match goldens 0x441378324f3d7925 / 0x08681fb9fa8be425, exit 0.
- [x] [ux] Tester pass over M3: run the game headless with the script like a player, confirm title → gameplay differs, note in NOTES.md.
- [x] Strengthen danm8ku (weak: non-blank only) — record golden frame `roms/danm8ku-golden.ppm` + exact FNV-1a hash test (new `chip8-core/tests/danm8ku.rs`); check: `cargo run --bin chip8-cli -- --frames 60 --screenshot /tmp/danm.ppm roms/danm8ku.ch8` (exit 0, non-blank) then `cargo test -p chip8-core --test danm8ku` exit 0.
- [x] Refresh M4 in `scripts/check-milestones.sh` — `--tui` exists now; replace stale `SKIP M4 — no --tui yet` with a smoke check (`printf '\x1b' | --tui --frames 200 roms/br8kout.ch8` exits 0, half-block stdout, prompt Esc exit); check: `sh scripts/check-milestones.sh` exit 0 with M4 PASS (not SKIP).
- [x] [ux] Tester pass over M4: run `--tui` over SSH-style terminal, move paddle with A/D, confirm rendering + Esc exit, note in NOTES.md.
- [x] fix: TUI stdin must read in raw mode (termios cfmakeraw / no-echo, std-only via libc-free approach: read with O_NONBLOCK/poll or use termios via std::process) so keystrokes (A/D, R/S, Esc) reach the emulator over a real pty; check: pty harness — send 'R' (no Enter) and paddle cols 30-35 -> 6-11 within 1s, and Esc exits the TUI within <1s.
- [x] fix: TUI key-drain block in `chip8-cli/src/main.rs` (`while let Ok(b) = rx.try_recv()`): map 'R'/'A' -> `cpu.keys[7] = true` (left) and 'S'/'D' -> `cpu.keys[9] = true` (right), hold-on-press (not toggle); ignore other bytes. Check: `cargo run --bin chip8-cli -- --tui roms/br8kout.ch8` with 'R'/'S' bytes exits 0 and paddle moves left/right (verified via pty harness in next increment).
- [x] extend `scripts/pty_tui_check.py` + `chip8-cli/tests/tui_pty.rs` so the pty check asserts 'R' held moves paddle cols 30-35 -> 6-11 and 'S' held moves paddle back right, Esc still exits <1s; check: `cargo test -p chip8-cli --test tui_pty` exit 0 (pty PASS both directions).
- [x] fix: Esc must exit the TUI over a real pty (raw mode + Esc check on every byte, not only on pipe); check: pty harness — send 0x1b, process exits 0 within <1s.
- [x] [ux] re-check: pty harness — paddle moves with R/S, Esc exits <1s, rendering intact; check: sh scripts/check-milestones.sh exit 0.
- [x] M4 strengthen: `scripts/check-milestones.sh` M4 step currently runs only `printf '\x1b' | chip8-cli --tui` (pipe), which never exercises the pty path; add a real-pty step (`python3 scripts/pty_tui_check.py target/debug/chip8-cli roms/br8kout.ch8` + `python3 scripts/pty_esc_check.py target/debug/chip8-cli roms/br8kout.ch8`, assert exit 0 and PASS) before the pipe smoke check. Check: `sh scripts/check-milestones.sh` exit 0 with M4 PASS via pty harness.
- [x] [devops] CI pipeline (`.github/workflows/ci.yml`) that builds from a fresh clone and runs verify.sh.
- [x] [devops] set workspace version (0.1.0) + `CHANGELOG.md` entry.
- [x] Final: `verify.sh` green end-to-end (build, clippy, fmt, test, evidence), confirm check-milestones.sh all PASS, update NOTES.md with final evidence output.
