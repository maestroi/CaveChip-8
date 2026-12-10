# LESSONS.md — cavechip-8 playbook (per-increment history lives in NOTES.md)

## Where things live
- Workspace: `Cargo.toml` (members chip8-core + chip8-cli); `verify.sh`; `roms/` (Timendus 1–7 GPL-3.0 + games br8kout/danm8ku CC0 — tracked in git despite GOAL.md's git-ignore rule; known mismatch, flag not fix).
- `chip8-core/src/lib.rs` — `Quirks` {shift_reset_vf, load_store_increment, jump_with_offset, wrap_clip(default true)}; `Cpu` {memory[4096], v[16], i, pc, stack[16], sp, delay, sound, screen[64*32], keys[16], quirks, halted}; `load_rom` (load at 0x200, asserts ≤ 0x1E00); `step()` match on `op & 0xF000`, unimplemented arms hit `unimplemented!()`; `draw()` (clip/wrap via wrap_clip); `tick_timers`; `run_frame(n)`; `non_blank()`; `rand8()` (LCG).
- `chip8-core/tests/` — logo.rs (golden FNV-1a hash 0xc5ca8a7e88b3f661), arith.rs (16), jump.rs (5), load_store.rs (7), skip_key.rs (5), f000_arms.rs (3: FX29/FX33/FX1A), unimplemented_arms.rs (2: construction + unknown opcode), halt.rs (1: 0x0000 halts).
- `chip8-cli/src/main.rs` — args `--frames N --screenshot out.ppm <rom>`; writes P6 64x32 PPM; exits 0 even on blank frame. `chip8-cli/tests/blank_frame.rs` (blank ROM exits 0 + P6 64x32 header).
- Implemented (chip8-core/src/lib.rs): 0x0000 (halt) + 0x00E0 CLS + 0x00EE RET; 0x1000 JP; 0x2000 CALL; 0x3000/0x4000/0x5000/0x9000 skip-if; 0x6000/0x7000 LD; 0x8000/0x8001–8007 ALU + shifts (0x8000 = LD Vx,Vy; 0x8001 = OR; 0x8006/0x800E shifts honor shift_reset_vf); 0xA000 LD I; 0xB000 Bnnn (quirk: pc = post-fetch pc + nnn); 0xC000 random (mask nn); 0xD000 draw; 0xE000 skip-key (0x009E/0x00A1, modulo-16 index); 0xF000: FX07/FX0A/FX1A (headless no-op)/FX29/FX33/FX15/FX18/FX1E/FX1F/FX55/FX65 (quirk-increments I).
- Not implemented (panic via `unimplemented!()`): other 0x0000-family (e.g. 0x0001), other 0x8000-family (0x8008+), other 0xE000-family (e.g. 0xE0A2), other 0xF000-family (e.g. FX0B/FX0D/FX0E/FX0F), top-level.

## Commands that work
- `sh verify.sh` → `verify: OK` (fmt --check, clippy -D warnings, build, test) — run before claiming green.
- `cargo test` — 40 tests (blank_frame 1 + logo 1 + arith 16 + jump 5 + load_store 7 + skip_key 5 + f000 3 + unimplemented 2 + halt 1).
- `cargo run --bin chip8-cli -- --frames 120 --screenshot /tmp/logo.ppm roms/1-chip8-logo.ch8` → exit 0, P6 64x32, non-blank.
- Golden check: `cargo test -p chip8-core --test logo` — never eyeball/non-blank as proof.
- `cargo test -p chip8-core --test f000_arms` — FX29/FX33/FX1A exact values.
- `cargo test -p chip8-core --test halt` — 0x0000 sets halted.
- ROMs: `cargo run --bin chip8-cli -- --frames 120 --screenshot /tmp/out.ppm roms/<n>.ch8` — 1/2/3/4/5/6 exit 0 non-blank; 7-beep exits 0 all-black by design (needs sound-state assert, not non-blank).

## Conventions
- std-only, no unsafe, no external crates; one focused change per increment.
- 0xANNN = LD I, nnn (not JP Vx+nnn — the logo ROM needs Annn as index load).
- Unhandled dispatch arms panic (`unimplemented!()`), never silently no-op; a red test must fail for the real reason.
- Golden/reference comparison over "exit 0"/"non-blank"/file-exists checks.
- verify.sh/clippy must pass with -D warnings; run `cargo fmt` before verify.
- Evidence rule (GOAL.md): no feature work counts without scripts/evidence.sh output in NOTES.md — NOT wired yet (M5); verify.sh does NOT run it.
- Quirks default off except wrap_clip=true; quirks are per-ROM config, not hardcoded.
- roms/ tracked in git despite GOAL.md's git-ignored rule — flag, don't silently fix. Never commit build output.

## Mistakes / dead ends (do not repeat)
- Plan wording can be stale (M1 scaffold already existed). Read the code first; never rip out working arms.
- Silent no-op dispatch arms hide bugs — fixed with unimplemented!() + panic-catch tests.
- 0x00A1 skip-on-non-key: [redacted] check must live inside the arm body; a match-guard fall-through panicked (fixed).
- Bnnn (0xB000): jump_with_offset quirk means pc = post-fetch pc + nnn (not V0+nnn); test red pre-fix.
- Non-blank/colour count proves nothing; compare against the golden hash (logo.rs).
- 0xF000 arms were red before fix (unimplemented!); FX29/FX33 exact-value tests pin the BCD layout (memory[i..i+3]).
- 0x0000 (0x0000-family, line ~77): intended semantics = end-of-test/halt, NOT SYS nnn — quirks ROM JP-s to zeroed memory and relies on halt; fixed to `self.halted = true` + halt.rs (red pre-fix: panicked).
- 0x0000-family diagnose note: the 0x0000 hit at 0x0100 is memory below the 0x200 ROM load region, not a trailing ROM byte.

## Current focus (from CHECKS.md)
- ROM 5-quirks now passes (exit 0, 46/2048 px). Remaining M2 gaps: 7-beep (all-black, needs sound-state assertion), 0xD000 draw unit tests, 0xF0xx timer/keypad unit tests, ROMs 1–7 headless pass-text/golden-frame recording, scripts/check-milestones.sh, scripts/evidence.sh (M5, missing).
- M3 (game scripted-input), M4 (TUI), M5 (evidence) parked until M2 green.
