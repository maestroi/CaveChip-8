# LESSONS.md — cavechip-8 playbook (per-increment history lives in NOTES.md)

## Where things live
- Workspace `Cargo.toml` (std-only, no external crates) → `chip8-core` lib + `chip8-cli` bin. 99 tests.
- `chip8-core/src/lib.rs`: `Quirks` {shift_reset_vf, shift_v_x_only, vf_reset_on_logic, load_store_increment, jump_with_offset, wrap_clip(true=clip)}; `default()` all-off+clip; `test_suite()` all-off+wrap. `Cpu`: memory[4096]@0x200, v[16], i, pc, stack, delay/sound, screen[2048], keys[16], halted. `step()` dispatches on `op & 0xF000`; unhandled arms `unimplemented!()` (never silent no-op). Also `run_frame`, `tick_timers` (floor 0), `draw` (clip default; wrap via %64/32 when wrap_clip=false), `render_half_blocks()`, `handle_tui_byte()`, `load_rom()`, `non_blank()`.
- `chip8-cli/src/main.rs`: args `--tui [--frames N] [--screenshot out.ppm] [--quirks test-suite] [--input keys.txt] <rom>`; headless needs frames+screenshot+rom. Prints `sound_max=N blank=true|false`; blank frame exits 0. Auto test-suite quirks + memory[0x1FF]=1 when rom stem starts with `5-quirks`/`6-keypad` and no `--quirks` (explicit flag wins; unknown quirks exit 2). `--input` lines `<frame> <key> <down|up>` (key = [redacted] digit 0-f or 1234QWERASDFZXCV; bad line exit 2). TUI: `stty raw -echo` / `stty sane`, ~16ms/frame, ~500 instr/frame.
- `scripts/evidence.sh`: logo+beep headless → `$(git rev-parse --git-dir)/openloop-evidence/{frame.ppm,beep.ppm,evidence.txt,*.log}`; asserts exact logo hash 0xc5ca8a7e88b3f661 BEFORE ratchet (exit 1); ratchets evidence.min (raise only); beep sanity (sound>0 + blank). NOT wired into verify.sh (protected) — CI runs it (`.github/workflows/ci.yml` lines 30-31).
- `scripts/check-milestones.sh`: M1 build; M2 ROMs 1-6 exact FNV-1a hash vs golden (3-6 test-suite), 7 blank+sound_max=18; M3 gameplay hash 0x0df7f0bc36d43136; M4 real-pty harnesses then pipe-Esc smoke (pipe skipped on pty failure).
- `scripts/generate-goldens.sh`: regenerates git-ignored roms/*-golden.ppm from committed ROMs (needed on fresh clone).
- Pty harnesses (python3 pty.fork): `scripts/pty_tui_check.py` (32 layout keys + lowercase, then R/S paddle + Esc, asserts alive + exit 0), `scripts/pty_esc_check.py` (Esc-only exit 0), `scripts/pty_full_layout_check.py` (32 keys + Esc).
- Tests: `chip8-core/tests/` (goldens, logo, arith, jump, load_store, skip_key, f000_arms, halt, draw, timer_ops, stack_keypad, quirks, tui_keys, tui_keys_full, tui, beep, br8kout_title/gameplay, danm8ku, unimplemented_arms) + `chip8-cli/tests/` (blank_frame, input, quirks, tui, tui_pty, tui_keys_pty, tui_esc_pty, tui_full_layout_pty, auto_test_suite, beep, logo_hash). `verify.sh` = fmt+clippy+build+test → "verify: OK". PROTECTED — never edit (aborts session).
- Golden FNV-1a: 1 0xc5ca8a7e88b3f661, 2 0xa48d06336f5310e5, 3 0x1f239a36809cff0a, 4 0xb78c513fd659cd44, 5 0x441378324f3d7925, 6 0x08681fb9fa8be425; br8kout title 0xf5a53a95f3431e66, gameplay 0x0df7f0bc36d43136; danm8ku 0x1b1d9864d950c6e5. roms/*.ppm goldens git-ignored — never commit. roms/*.ch8 committed despite GOAL git-ignore rule (TOOLS.md flags; leave). keys.txt: `5 7 down / 40 7 up / 50 9 down / 60 9 up` (7=R/left, 9=S/right).

## Commands that work
- `sh verify.sh` → "verify: OK"; `cargo test` → 99 pass.
- Headless: `cargo run --bin chip8-cli -- --frames 120 --screenshot /tmp/out.ppm roms/<n>-*.ch8` (5/6 auto test-suite; 7 blank by design — assert `sound_max=18 blank=true`).
- Scripted gameplay: `cargo run --bin chip8-cli -- --frames 200 --screenshot /tmp/game.ppm --input keys.txt roms/br8kout.ch8` → exit 0, hash 0x0df7f0bc36d43136 (title 0xf5a53a95f3431e66).
- TUI: `cargo run --bin chip8-cli -- --tui --frames 20 roms/1-chip8-logo.ch8` → exit 0; pipe Esc `printf '\x1b' | --tui --frames 200 roms/br8kout.ch8` → exit 0; real pty: `python3 scripts/pty_tui_check.py target/debug/chip8-cli roms/br8kout.ch8` → PASS.
- Evidence: `sh scripts/evidence.sh` → min held 520, logo nonblank=520 hash=0xc5ca8a7e88b3f661, beep sound_max=18 blank=true. Milestones: `sh scripts/check-milestones.sh` → all PASS. Fresh clone: `sh scripts/generate-goldens.sh` then `sh verify.sh`.
- Red-check pattern: break the arm in a /tmp copy (never the repo), watch the test fail for the real reason, restore; repo stays clean.

## Conventions
- One focused change per increment; per-increment history goes in NOTES.md, not here.
- 0xANNN = LD I, nnn (NOT JP Vx+nnn — logo ROM uses Annn for index load).
- Quirks default off (wrap_clip=true); per-ROM config via `--quirks test-suite`, never hardcoded; shift arms default to CHIP-8 (vX = vY shifted; vF = out bit of vY); Bnnn (0xB000) with jump_with_offset → pc = post-fetch pc + nnn.
- 0x0000 = end-of-test/halt (`self.halted = true`), NOT SYS nnn — quirks ROM JP-s to zeroed memory below the 0x200 load region.
- FX1A headless = no-op; FX0A headless picks first pressed key or 0; FX29/FX33 pin exact BCD layout (memory[i..i+3]); FX55/FX65 quirk-increment I; FX07/15/18/1E/1F + tick_timers floor-at-zero; FX1E/FX1F wrapping add; skip-on-non-key (0x00A1): key check lives inside the arm body.
- TUI keypad (handle_tui_byte): 1-4→0-3, Q-W-E-R→4-7, A-S-D-F→8-11, Z-X-C-V→12-15 (lowercase too); R=7/S=9 paddle semantics (R clears keys[9], S clears keys[7]); hold-on-press; Esc → true.
- TUI raw mode via `stty raw -echo` on unix pty; pipe stdin prints "stty: Inappropriate ioctl" noise but behaves unchanged.
- Tests assert the real step() path / CLI exit codes; pty harness tests are added before the source change they pin (TDD) — a harness-only edit with no test fails the gate.
- fnv_hash must print %016x (a %018x bug once made string compares fail — do not revert).

## Mistakes / dead ends (do not repeat)
- Non-blank/pixel-count proves nothing — compare against golden hash (goldens.rs); 7-beep blank frame is expected (assert sound_max).
- evidence.sh is NOT wired into verify.sh — do not "fix" it by editing verify.sh (protected); M5 wiring gap recorded in PLAN.md/NOTES.md (CI runs evidence.sh instead).
- TUI key hold is hold-on-press (no key-up) — paddle games need the scripted --input path for true hold; don't hack.
- check-milestones M4 pipe smoke is only a fallback — the pty harnesses are the real check.
- Plan wording can be stale — read the code first; never rip out working arms.
- 0x0000 hits in roms/5-quirks.ch8 are zero-padding, not opcodes — the executed 0x0000 comes from memory[0x100], below the 0x200 load region.
- "A and D" paddle keys in docs are stale — paddle control is R/S (keys[7]/keys[9]); the standard layout maps A→8/D→10.
- evidence.sh ratchet is gated on the hash match, not the count — never bypass the hash check.
- Do NOT add a build.rs or test-side hook to make evidence.sh run from verify.sh — it deadlocks (target-dir lock) or can't surface lines; no legal path exists.

## Current focus (PLAN.md)
- M5 literal "runs from verify.sh" leg blocked (verify.sh protected); CI runs evidence.sh instead; everything else green (M1-M4 done). Leave the M5 residual leg unchecked, never edit verify.sh.
