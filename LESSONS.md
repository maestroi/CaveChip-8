# LESSONS.md — cavechip-8 playbook (curator: only what held up; per-increment history lives in NOTES.md)

## Where things live
- Workspace root: Cargo.toml (workspace), verify.sh, PLAN.md, GOAL.md, ACCEPTANCE.md, NOTES.md, LESSONS.md, .gitignore
- chip8-core/src/lib.rs — emulator: `Quirks` (shift_reset_vf, load_store_increment, jump_with_offset, wrap_clip; default = clip), `Cpu` (memory/v/i/pc/stack/sp/delay/sound/screen/keys/quirks/halted), `load_rom` (0x200), `step` (opcode match; unhandled arms `unimplemented!()`), `draw` (wrap/clip quirk), `tick_timers`, `run_frame(n)`, `non_blank`, `rand8` (deterministic LCG)
- chip8-core/tests/logo.rs — golden FNV-1a hash of 1-chip8-logo.ch8 frame (0xc5ca8a7e88b3f661); fails on old buggy code
- chip8-core/tests/unimplemented_arms.rs — FX1A + unknown opcode must panic via `unimplemented!()`
- chip8-core/tests/arith.rs — 16 tests (OR/AND/XOR/ADD/SUB/shifts/equality skips)
- chip8-core/tests/jump.rs — 5 tests (JP, Bnnn, jump-with-offset quirk)
- chip8-cli/src/main.rs — args: `--frames N --screenshot out.ppm <rom>`; writes P6 64x32 PPM; exits 0 even on a blank frame (blank_frame.rs)
- chip8-cli/tests/blank_frame.rs — blank ROM still exits 0 + writes 64x32 PPM header
- roms/ — git-ignored ROMs (1–7 Timendus suite + br8kout/danm8ku games); LICENSES.md records source/licence
- target/ — build output, never committed

## Commands that work
- `cargo build` / `cargo test` / `cargo run --bin chip8-cli -- --frames 120 --screenshot /tmp/logo.ppm roms/1-chip8-logo.ch8` (exit 0, non-blank PPM)
- `sh verify.sh` → `verify: OK` (fmt --check, clippy -D warnings, build, test)
- Screenshot check: PPM must be P6 64x32; compare golden hash (logo.rs), never eyeball/blank-count

## Conventions
- One focused change per increment; if it touches 2+ subsystems, split it
- std-only, no external crates, no unsafe
- 0xANNN = LD I, nnn (not JP Vx+nnn) — Timendus logo ROM uses Annn for index load
- Unhandled dispatch arms panic (`unimplemented!()`), never silently no-op — red tests must fail for a real reason
- Golden/reference comparisons over "exit 0"/"non-blank"/"file exists" checks
- ROMs and build output never committed; keep .gitignore current

## Dead ends / mistakes (do not repeat)
- Plan wording can be wrong (M1 assumed no emulator existed — repo already had one). Read the code first; don't rip out working arms.
- Silent no-op dispatch arms hide bugs; dispatch-skeleton increment added unimplemented!() arms + red tests instead.
- A test passing before the fix is not red: FX1A/unknown-opcode tests fail for the right reason (panic), then pass once the arm is wired.
- "Non-blank" / colour count alone proves nothing; compare against golden hash (logo.rs) or a recorded reference.
- Timendus semantics: Annn = LD I, not JP Vx+nnn (logo ROM breaks otherwise).
- verify.sh/cargo clippy must pass with `-D warnings`; run fmt before verify.

## Process
- Run the real command, paste real output into NOTES.md; claim nothing unrun.
- Evidence rule (GOAL.md): before feature work, scripts/evidence.sh must write frame.ppm + evidence.txt to git-dir/openloop-evidence/ and ratchet evidence.min — never lower it. Not wired yet (M5); verify.sh does not run it.
