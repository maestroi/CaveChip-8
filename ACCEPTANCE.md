# ACCEPTANCE — CHIP-8 emulator (target: playable Br8kout + Danm8ku, headless-verifiable)

## What the goal targets (GOAL.md)
- Repo: Rust workspace `chip8-core` (lib) + `chip8-cli` (bin); no external crates; no unsafe. Not set up yet — no Cargo.toml/source ([known], TOOLS.md).
- ROM fixtures in `roms/` (all binary, GPL-3.0 test suite + CC0 games; sources/licences in `roms/LICENSES.md`):
  - `1-chip8-logo.ch8`, `2-ibm-logo.ch8`, `3-corax+.ch8`, `4-flags.ch8`, `5-quirks.ch8`, `6-keypad.ch8`, `7-beep.ch8` — Timendus chip8-test-suite, GPL-3.0 [known from LICENSES.md].
  - `5-quirks.ch8` is an explicitly non-goal ([known], GOAL.md).
  - `br8kout.ch8` — breakout clone by SharpenedSpoon (CC0), paddle keys A and D [known from LICENSES.md].
  - `danm8ku.ch8` — bullet-hell shooter by buffi (CC0) [known from LICENSES.md].
  - No reference images, no pass-text files in-repo yet ([known]: no image files in roms/).
- Headless CLI contract: `chip8-cli --frames N --screenshot out.ppm [--input keys.txt] ROM` (exit 0, writes frame); keys.txt = frame number + key press/release [known from GOAL.md].

## Milestones
M1: Workspace builds and runs headless. `cargo build --workspace` exits 0; `target/debug/chip8-cli --frames 1 --screenshot /tmp/f.ppm roms/2-ibm-logo.ch8` exits 0 and writes a non-blank frame [known contract; expected output from GOAL.md].
M2: IBM logo passes. `chip8-cli --frames 120 --screenshot /tmp/ibm.ppm roms/2-ibm-logo.ch8` writes a frame showing the IBM logo (recognisable emblem, dark background, light pixels) [from memory — compare visually with reference IBM logo]; non-blank and pixel count > 0.
M3: corax+ and flags pass. `roms/3-corax+.ch8` and `roms/4-flags.ch8` each run to a pass screen — from memory, a "OK"/pass glyph pattern and no crash [from memory]; frame differs from blank and from a before-input frame [from memory].
M4: Br8kout plays. TUI: `chip8-cli --tui roms/br8kout.ch8` draws 64x32 screen with unicode half-blocks; title screen shows the game title/score and paddle at the bottom [from memory]; after a key press the game starts; after scripted input (paddle key), frame N differs from frame N-1 in the paddle position [from memory]; bricks disappear and score changes as the ball is hit [from memory].
M5: Danm8ku plays. `chip8-cli --tui roms/danm8ku.ch8` shows title screen; a key press starts the game; player moves and shoots [from memory]; scripted input changes the frame [from memory].
M6: Evidence ratchet. `scripts/evidence.sh` exists, run from verify.sh, saves frame.ppm + evidence.txt under `$(git rev-parse --git-dir)/openloop-evidence/`, and fails if worse than `evidence.min` (ratchet only rises) [known from GOAL.md]; verify.sh exits 0 with real output pasted into NOTES.md.

## Ground truth outside the code
- ROMs: `roms/*.ch8` (headers verified with `xxd -l 16`: 1/2/4/5/6/7 start with `00e0`/`00e0`/`12a0`/`130c`/`130c`/`a254`, corax+ starts `120a`, br8kout `129f`, danm8ku `14e2`) [known].
- Licences/sources: `roms/LICENSES.md` [known].
- No reference images or pass-text fixtures exist in the repo ([known]); pass screens are from memory — must be confirmed against real frames, not trusted.
- verify.sh + TOOLS.md: fmt/clippy/test gate; no Cargo.toml yet ([known]).
