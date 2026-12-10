# LESSONS.md — cavechip-8 playbook (per-increment history lives in NOTES.md)

## Where things live
- Workspace: Cargo.toml (members chip8-core + chip8-cli); verify.sh; roms/ (Timendus 1–7 GPL-3.0 + games br8kout/danm8ku CC0, git-tracked despite GOAL.md saying git-ignored — known mismatch, not fixed).
- chip8-core/src/lib.rs — `Quirks` {shift_reset_vf, load_store_increment, jump_with_offset, wrap_clip(default true)}; `Cpu` {memory[4096], v[16], i, pc, stack, sp, delay, sound, screen[64*32], keys[16], quirks, halted}; `load_rom` (0x200); `step()` opcode match — unimplemented arms hit `unimplemented!()`; `draw()` (wrap/clip quirk); `tick_timers`; `run_frame(n)`; `non_blank()`; `rand8()` (LCG).
- chip8-core/tests/ — logo.rs (golden FNV-1a hash 0xc5ca8a7e88b3f661), arith.rs (16), jump.rs (5), load_store.rs (7), skip_key.rs (5), unimplemented_arms.rs (3).
- chip8-cli/src/main.rs — args `--frames N --screenshot out.ppm <rom>`; writes P6 64x32 PPM; exits 0 even on a blank frame.
- chip8-cli/tests/blank_frame.rs — blank ROM (JP 0x200) exits 0 + P6 64x32 header.
- .gitignore covers /target and roms/*.ppm only.

## Commands that work
- `sh verify.sh` → `verify: OK` (fmt --check, clippy -D warnings, build, test) — run it before claiming green.
- `cargo test` — 38 tests (logo 1 + arith 16 + jump 5 + load_store 7 + skip_key 5 + unimplemented 3 + blank_frame 1).
- `cargo run --bin chip8-cli -- --frames 120 --screenshot /tmp/logo.ppm roms/1-chip8-logo.ch8` → exit 0, P6 64x32, non-blank.
- Golden check: `cargo test -p chip8-core --test logo` (hash compare), never eyeball/non-blank.

## Conventions
- std-only, no unsafe, no external crates; one focused change per increment.
- 0xANNN = LD I, nnn (not JP Vx+nnn — the Timendus logo ROM needs Annn as index load).
- Unhandled dispatch arms panic (`unimplemented!()`), never silently no-op; a red test must fail for the real reason.
- Golden/reference comparison over "exit 0"/"non-blank"/file-exists checks.
- verify.sh/clippy must pass with -D warnings; run `cargo fmt` before verify.
- Evidence rule (GOAL.md): no feature work counts without scripts/evidence.sh output in NOTES.md — not wired yet (M5); verify.sh does NOT run it.

## Mistakes / dead ends (do not repeat)
- Plan wording can be stale (M1 scaffold already existed — the repo already had a working core). Read the code first; never rip out working arms.
- Silent no-op dispatch arms hide bugs — fixed with unimplemented!() + panic-catch tests (FX1A/unknown-opcode must panic pre-fix).
- 0xE0A1 skip-on-non-key: [redacted] key check must live inside the arm body; a match-guard fall-through panicked (fixed).
- Bnnn (0xB000): jump_with_offset quirk means pc = post-fetch pc + nnn (not V0+nnn); test red pre-fix.
- "Non-blank"/colour count proves nothing; compare against the golden hash (logo.rs).
- roms/ is tracked in git despite GOAL.md's git-ignored rule — flag, don't silently fix. Never commit build output.

## Current focus (from CHECKS.md)
- ROM 3-corax+ fails: exit 101, panics chip8-core/src/lib.rs:200 (0xF000-family) — implement missing FX-arms; ROM 5-quirks: exit 101, panics lib.rs:82 (0x0000-family). 1/2/4/6 pass (weak non-blank); 7-beep is all-black by design (assert sound timer, not non-blank).
- Evidence script, goldens, M3 game scripted-input, M4 TUI: parked until ROMs 3/5 exit 0.
