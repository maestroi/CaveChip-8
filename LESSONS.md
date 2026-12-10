# LESSONS.md — cavechip-8 playbook (per-increment history in NOTES.md)

## Where things live
- Workspace `Cargo.toml` (chip8-core lib + chip8-cli bin). `verify.sh` = fmt/clippy/build/test -> "verify: OK". PROTECTED — never edit (aborts session); evidence.sh is NOT wired in.
- `chip8-core/src/lib.rs`: `Quirks` (shift_reset_vf, shift_v_x_only, vf_reset_on_logic, load_store_increment, jump_with_offset, wrap_clip; `default()` all-off + wrap_clip=true; `test_suite()` all-off + wrap_clip=false). `Cpu` {memory[4096] @0x200, v[16], i, pc, stack[16], sp, delay, sound, screen[64*32], keys[16], quirks, halted}; `step()` (match op & 0xF000); `draw()` (clip default; wrap when wrap_clip off); `tick_timers()` (floor 0); `run_frame(n)`; `render_half_blocks()` (▀/▄/█); `non_blank()`; `handle_tui_byte()` (Esc -> true; R/A -> keys[7], S/D -> keys[9], hold-on-press).
- `chip8-cli/src/main.rs`: args `--frames N --screenshot out.ppm [--quirks test-suite] [--input keys.txt] [--tui] <rom>`; exits 0 even on blank frame; prints `sound_max=N blank=true|false`; P6 64x32 PPM. `--quirks test-suite` forces memory[0x1FF]=1 + test_suite quirks; CLI auto-detects 5-quirks/6-keypad (filename stem) -> test-suite. `--input` lines `<frame> <key> <down|up>` (comments/blank ignored; key = [redacted] 0-f or 1234QWERASDFZXCV; bad frame/key/action -> exit 2). `--tui`: stty raw -echo on stdin, ~16ms/frame, stdin drained via reader thread -> handle_tui_byte; Esc exits; stty sane on every exit path.
- Tests: 91 total (79 core + 12 cli). Core: arith 16, jump 5, load_store 7, skip_key 5, f000_arms 3, draw 4, timer_ops 6, stack_keypad 5, quirks 5, goldens 7, logo 1, beep 1, halt 1, unimplemented_arms 2, tui 3, tui_keys 5, br8kout_title 1, br8kout_gameplay 1, danm8ku 1. Cli: beep/blank_frame/quirks 1 each, input 2, tui 2, tui_input 2, tui_pty 1, auto_test_suite 2.
- `roms/*.ch8` tracked; `roms/*.ppm` (goldens) git-ignored — never commit. roms/LICENSES.md: 1-7 Timendus GPL-3.0; br8kout/danm8ku CC0.
- `scripts/evidence.sh`: logo+beep headless; writes frame.ppm/beep.ppm/evidence.txt/evidence.min to `$(git rev-parse --git-dir)/openloop-evidence/`; ratchets evidence.min (raise only); beep sanity (sound>0, blank=true).
- `scripts/check-milestones.sh`: M1 build; roms 1-6 (exit 0, 64x32, non-blank, FNV-1a == golden; 3-6 via --quirks test-suite); rom 7 blank + sound_max=18; M3 gameplay hash; M4 --tui Esc smoke (~4s, pipe mode only). NOT wired into verify.sh.
- Golden hashes (FNV-1a over screen px): 1 0xc5ca8a7e88b3f661, 2 0xa48d06336f5310e5, 3 0x1f239a36809cff0a, 4 0xb78c513fd659cd44, 5 0x441378324f3d7925, 6 0x08681fb9fa8be425; br8kout title 0xf5a53a95f3431e66, gameplay 0x0df7f0bc36d43136; danm8ku 0x1b1d9864d950c6e5. Beep 7: blank + sound_max=18.

## Commands that work
- `sh verify.sh` -> "verify: OK"; `cargo test` -> 91 pass.
- `cargo test -p chip8-core --test goldens` (7/7) — never substitute non-blank/exit-0 for this.
- ROMs: `cargo run --bin chip8-cli -- --frames 120 --screenshot /tmp/out.ppm roms/<n>-*.ch8` — 1/2 non-blank; 3/4/5/6 (5/6 auto test-suite); 7-beep blank by design -> assert stdout `sound_max=18 blank=true`.
- Scripted gameplay: `cargo run --bin chip8-cli -- --frames 200 --screenshot /tmp/game.ppm --input keys.txt roms/br8kout.ch8` -> exit 0, hash 0x0df7f0bc36d43136 (differs from title 0xf5a53a95f3431e66).
- TUI: `cargo run --bin chip8-cli -- --tui --frames 20 roms/1-chip8-logo.ch8` -> exit 0, ~0.32s. Pipe Esc: `printf '\x1b' | --tui --frames 200 roms/br8kout.ch8` -> exit 0. Pty: `python3 scripts/pty_tui_check.py target/debug/chip8-cli roms/br8kout.ch8` -> PASS (paddle 30-35 -> 6-11, Esc <1s).
- Evidence: `sh scripts/evidence.sh` -> "evidence: min held at 520", logo nonblank=520, beep sound_max=18 blank=true.
- Milestones: `sh scripts/check-milestones.sh` -> PASS M1, roms 1-7, M3, M4; "check-milestones: OK".
- Red-check pattern: break the arm in a /tmp copy (never the repo), watch the test fail for the real reason, restore; repo stays clean.

## Conventions
- std-only, no unsafe, no external crates; one focused change per increment.
- 0xANNN = LD I, nnn (NOT JP Vx+nnn — logo ROM needs Annn as index load).
- Unhandled dispatch arms panic `unimplemented!()`, never silently no-op; a red test must fail for the real reason.
- Quirks default off except wrap_clip=true; per-ROM config (`--quirks test-suite`), never hardcoded; shift arms default to CHIP-8 (vX = vY shifted; vF = out bit of vY).
- 0x0000 = end-of-test/halt (`self.halted = true`), NOT SYS nnn — quirks ROM JP-s to zeroed memory below the 0x200 load region and relies on halt.
- FX1A headless = no-op; FX0A headless picks first pressed key or 0; FX29/FX33 pin exact BCD layout (memory[i..i+3]); FX55/FX65 quirk-increment I; FX07/15/18/1E/1F + tick_timers floor-at-zero; FX1E/FX1F wrapping add.
- 0x00A1 skip-on-non-key: [redacted] check lives inside the arm body (a match-guard fall-through panicked).
- keys.txt (br8kout): `5 7 down / 40 7 up / 50 9 down / 60 9 up` — 7(R)/9(S), NOT "A and D" (stale license note). TUI maps R/A -> keys[7], S/D -> keys[9] (hold-on-press, no key-up).

## Mistakes / dead ends (do not repeat)
- Plan wording can be stale — read the code first; never rip out working arms.
- Silent no-op arms hide bugs — unimplemented!() + panic-catch tests (unimplemented_arms.rs).
- Bnnn (0xB000): jump_with_offset quirk -> pc = post-fetch pc + nnn (not V0+nnn).
- Non-blank/pixel-count proves nothing — compare against golden hash (goldens.rs); 7-beep blank frame is expected (assert sound_max).
- evidence.sh is NOT wired into verify.sh — do not "fix" it by editing verify.sh (protected); leave the M5 wiring gap recorded.
- roms/ is committed in git despite GOAL.md's git-ignore rule (TOOLS.md flags it) — flag, don't fix.
- TUI key hold is hold-on-press (no key-up) — paddle games need the scripted --input path for true hold; document, don't hack. stty path needs a unix pty; pipe stdin prints "stty: Inappropriate ioctl" noise but behaves unchanged.

## Current focus (PLAN.md)
- PLAN.md checkboxes stale vs code: pty raw-mode + Esc-over-pty is done (stty raw -echo; pty_tui_check.py PASS; tui_pty 1/1). Still open: harness + tui_pty.rs must also assert 'S' moves paddle right (R and Esc covered today); then CI/version/CHANGELOG and a final green pass. check-milestones M4 is pipe-only — pty harness is the real check.
- M5 wiring blocked (verify.sh protected); goldens/evidence/check-milestones green; M3/M4 headless + pty green.
