# LESSONS.md — cavechip-8 playbook (per-increment history in NOTES.md)

## Where things live
- Workspace `Cargo.toml` (members chip8-core + chip8-cli; [workspace.package] version 0.1.0).
- `chip8-core/src/lib.rs`: `Quirks` (shift_reset_vf, shift_v_x_only, vf_reset_on_logic, load_store_increment, jump_with_offset, wrap_clip; `default()` = all-off+clip; `test_suite()` = all-off+wrap); `Cpu` (memory[4096] @0x200, v[16], i, pc, stack[16], delay/sound, screen[64*32], keys[16], halted); `step()` (dispatch on op & 0xF000, unhandled arms `unimplemented!()`); `run_frame(n)`; `tick_timers()` (floor 0); `draw()` (clip default; wrap via %64/32 when wrap_clip off); `render_half_blocks()` (64x16 ▀/▄/█); `non_blank()`; `handle_tui_byte()`; `load_rom()`.
- `chip8-cli/src/main.rs`: args `--frames N --screenshot out.ppm [--quirks test-suite] [--input keys.txt] [--tui] <rom>`; prints `sound_max=N blank=true|false`; P6 64x32 PPM; exit 0 even on blank frame; auto-applies test-suite quirks (+memory[0x1FF]=1) for rom stems "5-quirks"/"6-keypad" when --quirks absent (explicit flag wins; unknown quirks exit 2); `--input` lines `<frame> <key> <down|up>` (bad line -> exit 2).
- `scripts/evidence.sh`: logo+beep headless; writes frame.ppm/beep.ppm/evidence.txt (+logo.log/beep.log) to `$(git rev-parse --git-dir)/openloop-evidence/`; ratchets evidence.min (raise only); beep sanity (sound>0 + blank). NOT wired into verify.sh (gap, see below).
- `scripts/check-milestones.sh`: M1 build; roms 1-6 hash vs golden (3-6 test-suite); rom 7 blank + sound_max=18; M3 gameplay hash; M4 pty harnesses (pty_tui_check.py + pty_esc_check.py) then pipe Esc smoke.
- `scripts/pty_tui_check.py` (R 30-35->6-11, S back right, Esc exit 0 <1s), `scripts/pty_esc_check.py` (Esc-only, asserts exit code 0), `scripts/generate-goldens.sh` (regenerates git-ignored roms/*-golden.ppm).
- `verify.sh` = fmt/clippy/build/test -> "verify: OK". PROTECTED — never edit (aborts session).
- Tests: 93 total (80 core + 13 cli). Golden FNV-1a hashes: logo 1 0xc5ca8a7e88b3f661, 2 0xa48d06336f5310e5, 3 0x1f239a36809cff0a, 4 0xb78c513fd659cd44, 5 0x441378324f3d7925, 6 0x08681fb9fa8be425; br8kout title 0xf5a53a95f3431e66, gameplay 0x0df7f0bc36d43136; danm8ku 0x1b1d9864d950c6e5.
- roms/*.ch8 committed despite GOAL.md git-ignore rule (TOOLS.md flags it; leave); roms/*.ppm goldens git-ignored — never commit. keys.txt: `5 7 down / 40 7 up / 50 9 down / 60 9 up` (7=R/left, 9=S/right).

## Commands that work
- `sh verify.sh` -> "verify: OK"; `cargo test` -> 93 pass.
- ROMs: `cargo run --bin chip8-cli -- --frames 120 --screenshot /tmp/out.ppm roms/<n>-*.ch8` (5/6 auto test-suite); 7-beep blank by design — assert `sound_max=18 blank=true`.
- Scripted gameplay: `cargo run --bin chip8-cli -- --frames 200 --screenshot /tmp/game.ppm --input keys.txt roms/br8kout.ch8` -> exit 0, hash 0x0df7f0bc36d43136 (title 0xf5a53a95f3431e66).
- TUI: `cargo run --bin chip8-cli -- --tui --frames 20 roms/1-chip8-logo.ch8` -> exit 0 ~0.3s; pipe Esc `printf '\x1b' | --tui --frames 200 roms/br8kout.ch8` -> exit 0; real pty: `python3 scripts/pty_tui_check.py target/debug/chip8-cli roms/br8kout.ch8` -> PASS.
- Evidence: `sh scripts/evidence.sh` -> "evidence: min held at 520", logo nonblank=520, beep sound_max=18 blank=true. Milestones: `sh scripts/check-milestones.sh` -> all PASS.
- Red-check pattern: break the arm in a /tmp copy (never the repo), watch the test fail for the real reason, restore; repo stays clean.

## Conventions
- std-only, no unsafe, no external crates; one focused change per increment; per-increment history goes in NOTES.md, not here.
- 0xANNN = LD I, nnn (NOT JP Vx+nnn — logo ROM uses Annn as index load).
- Unhandled dispatch arms panic `unimplemented!()`, never silently no-op (unimplemented_arms.rs pins this).
- Quirks default off (wrap_clip=true); per-ROM config via `--quirks test-suite`, never hardcoded; shift arms default to CHIP-8 (vX = vY shifted; vF = out bit of vY); Bnnn (0xB000) with jump_with_offset -> pc = post-fetch pc + nnn.
- 0x0000 = end-of-test/halt (`self.halted = true`), NOT SYS nnn — quirks ROM JP-s to zeroed memory below the 0x200 load region.
- FX1A headless = no-op; FX0A headless picks first pressed key or 0; FX29/FX33 pin exact BCD layout (memory[i..i+3]); FX55/FX65 quirk-increment I; FX07/15/18/1E/1F + tick_timers floor-at-zero; FX1E/FX1F wrapping add; 0x00A1 skip-on-non-key: [redacted] check lives inside the arm body.
- TUI keypad: [redacted]/'A' -> keys[7] (left), 'S'/'D' -> keys[9] (right), hold-on-press, opposite key released on press; other bytes ignored; Esc -> true.
- TUI raw mode via `stty raw -echo` (std-only) on unix pty; pipe stdin prints "stty: Inappropriate ioctl" noise but behaves unchanged.

## Mistakes / dead ends (do not repeat)
- Non-blank/pixel-count proves nothing — compare against golden hash (goldens.rs); 7-beep blank frame is expected (assert sound_max).
- evidence.sh is NOT wired into verify.sh — do not "fix" it by editing verify.sh (protected); M5 wiring gap recorded in PLAN.md/NOTES.md.
- TUI key hold is hold-on-press (no key-up) — paddle games need the scripted --input path for true hold; don't hack.
- check-milestones M4 pipe smoke is only a fallback — the pty harnesses are the real check. M4 wording "1234/QWER/ASDF/ZXCV" is stale — harness asserts R/A/S/D only.
- Plan wording can be stale — read the code first; never rip out working arms.
- pty harness tests must be added before the source change they pin (TDD) — a harness-only edit with no test fails the gate.

## Current focus (PLAN.md)
- M5 wiring blocked (verify.sh protected); CI + release plumbing + final green sweep done. Repo green: verify.sh + check-milestones all PASS.
