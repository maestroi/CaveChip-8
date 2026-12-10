# LESSONS.md — cavechip-8 playbook (per-increment history in NOTES.md)

## Where things live
- Workspace `Cargo.toml` (members chip8-core + chip8-cli); `verify.sh` (fmt --check, clippy -D warnings, build, test); `roms/` (Timendus 1–7 GPL-3.0 + br8kout/danm8ku CC0; git-tracked despite GOAL.md's git-ignore rule — flagged, not fixed).
- `chip8-core/src/lib.rs` — `Quirks` {shift_reset_vf, shift_v_x_only, vf_reset_on_logic, load_store_increment, jump_with_offset, wrap_clip}; `Quirks::default()` = all off + wrap_clip=true; `Quirks::test_suite()` = all off (wrap). `Cpu` {memory[4096], v[16], i, pc, stack[16], sp, delay, sound, screen[64*32], keys[16], quirks, halted}; `load_rom` (load at 0x200); `step()` (match on `op & 0xF000`); `draw()`; `tick_timers()`; `run_frame(n)`; `non_blank()`; `rand8()` (LCG).
- `chip8-cli/src/main.rs` — `--frames N --screenshot out.ppm [--quirks test-suite] <rom>`; writes P6 64x32 PPM; exits 0 even on blank frame; prints `sound_max=N blank=true|false`; `--quirks test-suite` sets memory[0x1FF]=1 + test_suite quirks (5-quirks ROM only meaningful with it).
- Tests: core logo.rs (golden FNV-1a 0xc5ca8a7e88b3f661), arith.rs (16), jump.rs (5), load_store.rs (7), skip_key.rs (5), f000_arms.rs (3), unimplemented_arms.rs (2), halt.rs (1), beep.rs (1), draw.rs (4), quirks.rs (5), stack_keypad.rs (5), timer_ops.rs (6); cli beep.rs / blank_frame.rs / quirks.rs (1 each).
- Implemented in lib.rs: 0x0000 halt / 0x00E0 CLS / 0x00EE RET; 0x1000 JP; 0x2000 CALL; 0x3000/0x4000/0x5000/0x9000 skip-if; 0x6000/0x7000 LD; 0x8000 LD Vx,Vy; 0x8001–8007 ALU + shifts (0x8006/0x800E honor shift_v_x_only/shift_reset_vf; 0x8001/2/3 reset VF under vf_reset_on_logic); 0xA000 LD I; 0xB000 Bnnn (jump_with_offset quirk: pc = post-fetch pc + nnn); 0xC000 rand; 0xD000 draw; 0xE000 0x009E/0x00A1 skip-key (mod-16 key index); 0xF000 FX07/FX0A/FX1A (headless no-op)/FX29/FX33/FX15/FX18/FX1E/FX1F/FX55/FX65 (quirk-increments I).
- Not implemented (panic `unimplemented!()`): other 0x0000-family, other 0x8000-family (0x8008+), other 0xE000-family (0xE0A2+), other 0xF000-family (FX0B/FX0D/FX0E/FX0F), top-level.

## Commands that work
- `sh verify.sh` → `verify: OK` (fmt/clippy/build/test) — run before claiming green. `cargo test` → 63 tests (60 core + 3 cli), all pass.
- `cargo run --bin chip8-cli -- --frames 120 --screenshot /tmp/logo.ppm roms/1-chip8-logo.ch8` → exit 0, non-blank (520/2048 px); golden check: `cargo test -p chip8-core --test logo` (never eyeball/non-blank as proof).
- ROMs: `cargo run --bin chip8-cli -- --frames 120 --screenshot /tmp/out.ppm roms/<n>.ch8` — 1/2/3/4/6 exit 0 non-blank; 5-quirks only meaningful with `--quirks test-suite` (954px; default 142px); 7-beep is blank-by-design → assert `sound_max=18 blank=true` (never non-blank). Games br8kout/danm8ku: exit 0, non-blank only (no scripted input yet).
- Red-check pattern: break the arm in a /tmp copy (not the repo), see the test fail for the real reason, restore.

## Conventions
- std-only, no unsafe, no external crates; one focused change per increment.
- 0xANNN = LD I, nnn (not JP Vx+nnn — logo ROM needs Annn as index load).
- Unhandled dispatch arms panic `unimplemented!()`, never silently no-op; a red test must fail for the real reason.
- Golden/reference comparison over "exit 0"/"non-blank"/file-exists; non-blank alone proves nothing.
- Quirks default off except wrap_clip=true; quirks are per-ROM config (`--quirks test-suite`), never hardcoded.
- Evidence rule (GOAL.md): scripts/evidence.sh NOT wired yet (M5); verify.sh does NOT run it — do not claim evidence.

## Mistakes / dead ends (do not repeat)
- Plan wording can be stale (M1 scaffold already existed). Read the code first; never rip out working arms.
- Silent no-op arms hide bugs — fixed with unimplemented!() + panic-catch tests (unimplemented_arms.rs).
- 0x00A1 skip-on-non-key: [redacted] check must live inside the arm body; a match-guard fall-through panicked (fixed).
- Bnnn (0xB000): jump_with_offset quirk means pc = post-fetch pc + nnn (not V0+nnn); test red pre-fix.
- 0x0000 semantics = end-of-test/halt, NOT SYS nnn — quirks ROM JP-s to zeroed memory below the 0x200 load region (memory[0x100]=0) and relies on halt; fixed to `self.halted = true` + halt.rs.
- FX1A headless is a no-op (can't block on key release); never treat FX1A panic as expected. FX1A-panic assertion was removed from unimplemented_arms.rs.
- FX29/FX33 pin exact BCD layout (memory[i..i+3]); FX0A headless picks first pressed key or 0.
- Non-blank/colour count proves nothing — compare against golden hash (logo.rs).

## Current focus (CHECKS.md)
- M2 done except: golden frames + exact-hash tests for all 7 ROMs (roms/, git-ignored); scripts/evidence.sh (M5) — runs logo + beep, writes frame.ppm + evidence.txt to git-dir/openloop-evidence/, ratchets evidence.min; scripts/check-milestones.sh.
- M3 game scripted-input, M4 TUI, M5 evidence, ux/devops parked until goldens + evidence land.
