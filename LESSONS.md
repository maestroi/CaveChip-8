# LESSONS.md — cavechip-8 playbook (per-increment history lives in NOTES.md)

## Where things live
- Workspace `Cargo.toml` (chip8-core lib + chip8-cli bin). `verify.sh`: fmt --check, clippy -D warnings, build, test → "verify: OK". Protected: never edit (editing aborts the session).
- `chip8-core/src/lib.rs`: `Quirks` {shift_reset_vf, shift_v_x_only, vf_reset_on_logic, load_store_increment, jump_with_offset, wrap_clip}; `default()` all-off + wrap_clip=true; `test_suite()` all-off + wrap. `Cpu` {memory[4096], v[16], i, pc, stack[16], sp, delay, sound, screen[64*32], keys[16], quirks, halted}; `load_rom` (load at 0x200); `step()` (match op & 0xF000); `draw()`; `tick_timers()`; `run_frame()`; `non_blank()`.
- `chip8-cli/src/main.rs`: `--frames N --screenshot out.ppm [--quirks test-suite] <rom>`; P6 64x32 PPM; exits 0 even on blank frame; prints `sound_max=N blank=true|false`; `--quirks test-suite` sets memory[0x1FF]=1 + test_suite quirks (meaningful only for 5-quirks).
- Tests (71 pass): core — logo 1 (FNV-1a 0xc5ca8a7e88b3f661), arith 16, jump 5, load_store 7, skip_key 5, f000_arms 3, unimplemented_arms 2, halt 1, beep 1, draw 4, quirks 5, stack_keypad 5, timer_ops 6, goldens 7 (logos 1/2 exact hashes 0xc5ca.../0xa48d...; 3/4/5/6 test-suite exact 0x1f23.../0xb78c.../0x4413.../0x0868...; beep 7 sound_max=18 + blank); cli — beep/blank_frame/quirks (1 each).
- `scripts/evidence.sh`: logo + beep headless; writes frame.ppm/beep.ppm/evidence.txt/logs to $(git rev-parse --git-dir)/openloop-evidence/; ratchets evidence.min (raise only); sanity-checks beep (sound>0, blank=true). `scripts/check-milestones.sh`: M1 build PASS; roms 1-6 (exit 0, 64x32, non-blank, FNV-1a == golden, 3-6 via --quirks test-suite) PASS; rom 7 blank+sound_max=18 PASS; M3/M4 SKIP. Neither is wired into verify.sh.

## Commands that work
- `sh verify.sh` → "verify: OK" (fmt/clippy/build/test) — run before claiming green. `cargo test` → 71 pass.
- Golden check: `cargo test -p chip8-core --test goldens` (7/7) — never substitute non-blank/exit-0.
- ROMs: `cargo run --bin chip8-cli -- --frames 120 --screenshot /tmp/out.ppm roms/<n>.ch8` — 1/2/3/4/6 exit 0 non-blank; 5-quirks only meaningful with `--quirks test-suite` (954px; default ~142px); 7-beep is blank-by-design → assert stdout `sound_max=18 blank=true`; games br8kout/danm8ku: exit 0, non-blank only (13/2048 and 540/2048 px), no scripted input yet.
- Evidence: `sh scripts/evidence.sh` → exit 0; "evidence: min held at 520", "logo: sound_max=0 blank=false nonblank=520", "beep: sound_max=18 blank=true". Not wired into verify.sh (protected, see Conventions).
- check-milestones: `sh scripts/check-milestones.sh` → "PASS rom 1..7" + "check-milestones: OK".
- Red-check pattern: break the arm in a /tmp copy (never the repo), see the test fail for the real reason, restore; repo stays clean.

## Conventions
- std-only, no unsafe, no external crates; one focused change per increment.
- 0xANNN = LD I, nnn (NOT JP Vx+nnn — logo ROM needs Annn as index load).
- Unhandled dispatch arms panic `unimplemented!()`, never silently no-op; a red test must fail for the real reason.
- Quirks default off except wrap_clip=true; per-ROM config (`--quirks test-suite`), never hardcoded; arith/shift tests encode CHIP-8 defaults (shift arms: vX = vY shifted; vF = out bit of vY).
- 0x0000 = end-of-test/halt (`self.halted = true`), NOT SYS nnn — quirks ROM JP-s to zeroed memory below the 0x200 load region (memory[0x100]=0) and relies on halt.
- FX1A headless = no-op (cannot block on key release); never treat FX1A panic as expected.
- Unhandled-arm panic is the only failure mode for unimplemented opcodes — check the panic message ("opcode not yet implemented").
- roms/*.ch8 are tracked (git-ignore rule in GOAL.md is stale); roms/*.ppm (goldens) are git-ignored — never commit PPMs.

## Mistakes / dead ends (do not repeat)
- Plan wording can be stale (M1 scaffold already existed) — read the code first; never rip out working arms.
- Silent no-op arms hide bugs — fixed with unimplemented!() + panic-catch tests (unimplemented_arms.rs).
- 0x00A1 skip-on-non-key: [redacted] check must live inside the arm body; a match-guard fall-through panicked (fixed).
- Bnnn (0xB000): jump_with_offset quirk → pc = post-fetch pc + nnn (not V0+nnn); test red pre-fix.
- 0x0000 semantics = end-of-test/halt, not SYS nnn (see Conventions).
- FX1A headless no-op; FX29/FX33 pin exact BCD layout (memory[i..i+3]); FX0A headless picks first pressed key or 0; FX55/FX65 quirk-increments I.
- Non-blank/pixel-count proves nothing — compare against the golden hash (goldens.rs). 7-beep blank frame is expected (assert sound_max).

## Current focus (CHECKS.md / PLAN.md)
- M2 done: 7 ROMs pass (goldens + check-milestones). Evidence M5a done; M5b (evidence.sh runs from verify.sh) BLOCKED — verify.sh is protected, do not edit it (editing aborts the session); wiring remains unmet.
- M3 game scripted-input (--input keys.txt), M4 TUI, M3/M4 goldens + ux/devops parked; evidence.sh/check-milestones.sh not wired into verify.sh.
