# Acceptance: CHIP-8 emulator
Target: a Rust terminal CHIP-8 emulator (`chip8-cli`, cargo workspace: `chip8-core` + `chip8-cli`). Not yet built — this file is the checklist, not a claim of success.

## Files (verified in this repo)
- roms/1-chip8-logo.ch8, 2-ibm-logo.ch8, 3-corax+.ch8, 4-flags.ch8, 5-quirks.ch8, 6-keypad.ch8, 7-beep.ch8 — Timendus chip8-test-suite, GPL-3.0 (roms/LICENSES.md).
- roms/br8kout.ch8 — SharpenedSpoon "Br8kout" (brick-breaker), CC0 (roms/LICENSES.md).
- roms/danm8ku.ch8 — buffi "Danm8ku" (space ship vs bullet waves), CC0 (roms/LICENSES.md).
- roms/LICENSES.md — provenance/licences (verified).
- REFERENCES.md — source URLs: chip8Archive programs.json + danm8ku.8o, Timendus test-suite README + pictures, chip8-doc (verified).
- ROMs are 64x32 CHIP-8 (headers verified via xxd, no ROM claims beyond that).

## Milestones
M1: `chip8-cli` (no args) opens full-screen list of ROMs in roms/ with title + one-line how-to; arrows+Enter start one; Esc/q quits leaving terminal clean. [from memory] Expect 9 rows, e.g. "br8kout.ch8 — keys A/D slide paddle". Check: run `chip8-cli` (or `--headless` for the game), see the list.
M2: `chip8-cli roms/br8kout.ch8` starts brick-breaker: paddle near bottom, ball in play, bricks at top in rows, score at top. [from memory] A/D slide paddle; ball bounces; bricks disappear on hit; score increments. Check: `chip8-cli --headless --frames 600 --screenshot br.ppm roms/br8kout.ch8` then eyeball br.ppm / compare with a reference frame.
M3: `chip8-cli roms/danm8ku.ch8`: title screen first (game name, "press a key"); key starts; ship moves with W A S D (hex 5/7/8/9); bullet waves come; on hit, waits for a key. [from memory] Check: `--headless --frames N --screenshot dan.ppm --keys keys.txt roms/danm8ku.ch8`; verify keypress file works.
M4: Test ROMs pass screens (compare vs Timendus suite pictures in REFERENCES.md): 2-ibm-logo.ch8 → IBM logo [from memory]; 3-corax+.ch8 → all checkmarks [from memory]; 4-flags.ch8 → all checkmarks [from memory]; 6-keypad.ch8 → each key lights when pressed (same key map) [from memory]. Check: `chip8-cli --headless --frames 300 --screenshot out.ppm roms/<rom>`; compare out.ppm to suite pictures.
M5: Headless mode works for all of the above: `chip8-cli --headless --frames N --screenshot out.ppm [--keys keys.txt] <ROM>` writes out.ppm (64x32 half-block grid, status line), no terminal, exit 0; bad file → one-line error, exit 1, no panic. Check: run it on all 9 ROMs.
M6: Sound timer tracked: 7-beep.ch8 shows a beep marker in the status line (no audio). [from memory] 1-chip8-logo, 5-quirks, 7-beep are not required to pass (5-quirks explicitly non-goal); 1-logo only needs to run.
M7: Done: CI (fmt/clippy/test/build) + release workflow for v* tags + README (install, how to play, key map). Check: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test` pass; `.github/workflows/` exists.

## Ground truth outside the code
- Timendus chip8-test-suite README + pictures: pass-screen appearance per test ROM (urls in REFERENCES.md). [known]
- chip8Archive programs.json: br8kout keys A/D (hex 7/9), 7 instr/frame; danm8ku WASD (hex 5/7/8/9), 1000 instr/frame, Octo quirks off. [known]
- Keypad: keyboard `1 2 3 4/Q W E R/A S D F/Z X C V` = hex `1 2 3 C/4 5 6 D/7 8 9 E/A 0 B F`, lower+upper case. [known]
- verify.sh: fmt+clippy+test+build — run it for the green check.
