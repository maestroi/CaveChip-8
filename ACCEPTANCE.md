# Acceptance: CHIP-8 emulator (GOAL.md)

Target: a cargo workspace (`chip8-core` lib + `chip8-cli` binary) that runs the ROMs in `roms/` in a terminal.

## Programs/ROMs named in GOAL.md
- roms/br8kout.ch8 (199 bytes): Br8kout, a breakout clone (paddle: A and D). CC0 (roms/LICENSES.md) [known].
- roms/danm8ku.ch8 (1319 bytes): Danm8ku, a bullet-hell shooter. CC0 [known].
- roms/2-ibm-logo.ch8 (132 bytes): IBM logo test (Timendus test suite, GPL-3.0) [known].
- roms/3-corax+.ch8 (997 bytes): corax+ opcode test [known].
- roms/4-flags.ch8 (1055 bytes): flags test [known].
- Also in roms/ (not required by GOAL): 1-chip8-logo.ch8, 5-quirks.ch8 (non-goal), 6-keypad.ch8, 7-beep.ch8 — Timendus suite, GPL-3.0 [known].
- No reference images exist anywhere in the repo (verified: no image files under roms/ or the root) [known].

## Milestones (in order)
M1: `cargo build` succeeds and `chip8-cli --help`/usage prints; the workspace exists. [known: workspace does not exist yet — verify.sh fails by design today]
M2: `chip8-cli --frames 60 --screenshot out.ppm roms/2-ibm-logo.ch8` runs headless, exits 0, writes a non-blank 64x32 PPM showing the IBM logo (white/black pixels forming the logo, no text). [unsure exact frame; logo is from memory]
M3: corax+ and flags: same headless command exits 0, frame non-blank, shows the documented pass screen (corax+: "OK"-style pass text over the test background; flags: pass text/flags display). [unsure — pass text is documented upstream, not in repo]
M4: Br8kout: `chip8-cli --tui roms/br8kout.ch8` draws the 64x32 screen as unicode half-blocks; title/attract screen shows the breakout layout (paddle near bottom, ball, brick rows, score). Esc exits cleanly and restores the terminal. [from memory]
M5: Br8kout scripted input: `chip8-cli --frames N --screenshot after.ppm --input keys.txt roms/br8kout.ch8` (keys.txt: frame + key press/release); after pressing A (paddle left) or D (right), the frame after the input differs from the frame before, and the paddle has moved (compare paddle row pixels). [from memory]
M6: Danm8ku: `chip8-cli --tui roms/danm8ku.ch8` shows its title screen; a key press starts the game; the player ship moves and fires bullets; headless screenshot after scripted input differs from before. [from memory]
M7: Evidence ratchet: scripts/evidence.sh exists and runs, saving frame.ppm + evidence.txt into git dir evidence dir; evidence.min ratchets match percentage or pass text; real output pasted in NOTES.md. [known: scripts/evidence.sh does not exist yet]

## Ground truth outside the code
- ROMs: roms/*.ch8 (sizes/headers verified with xxd). Licences: roms/LICENSES.md [known].
- Pass screens (IBM logo, corax+, flags): Timendus chip8-test-suite docs — NOT in this repo; exact pass text is [unsure], compare by eye/screenshot, not by invented text.
- No reference images in the repo; no documented values in the repo beyond roms/LICENSES.md.
- verify.sh runs `cargo check`/`cargo test`/`clippy` once the workspace exists. [known]
