# ACCEPTANCE — cavechip-8 CHIP-8 emulator

## 1. Targets (what exists in this repo)
- Test ROMs (Timendus chip8-test-suite, GPL-3.0, in roms/, git-tracked despite GOAL.md saying git-ignored — flagged, not fixed): 1-chip8-logo.ch8 (CHIP-8 logo), 2-ibm-logo.ch8 (IBM logo), 3-corax+.ch8 (corax+ opcode coverage), 4-flags.ch8 (flags/quirks), 5-quirks.ch8 (quirk tests), 6-keypad.ch8 (keypad), 7-beep.ch8 (beep).
- Games (CHIP-8 Archive, CC0, in roms/): br8kout.ch8 (breakout clone; paddle A/D), danm8ku.ch8 (bullet-hell shooter).
- Input: --input keys.txt (frame number + key press/release); no input files exist yet.
- No emulator code exists yet (no Cargo.toml). No reference images, no golden frames, no evidence script — none recorded.

## 2. Milestones (in order)
M1 Build: `cargo build` → succeeds, `cargo test` passes. [from memory of Rust workspace]
M2 Test ROMs pass: `cargo run --bin chip8-cli -- --frames N --screenshot out.ppm roms/<n>-*.ch8` → exits 0, non-blank 64x32 frame; 1/2 render a logo (CHIP-8 / IBM logo), 3/4/5/6 render their pass text ("All pass" / checkmark style) or known screens. 7-beep: the Timendus beep ROM exercises the sound timer and legitimately renders nothing — do not assert non-blank for it; assert exit 0 + sound-timer state / golden frame instead. [from memory] Check: frame differs from blank; reference comparison once goldens are recorded.
M3 Game runs: `chip8-cli --input keys.txt --frames 200 --screenshot out.ppm roms/br8kout.ch8` → title screen non-blank, then after scripted moves + a shot the frame differs (non-blank, not identical). [from memory: breakout title screen with a paddle and ball; shot = paddle/ball move]
M4 Terminal play: `chip8-cli --tui roms/br8kout.ch8` → 64x32 half-block screen renders, keyboard 1234/QWER/ASDF/ZXCV works, exits on Esc. [from memory]
M5 Evidence: scripts/evidence.sh exists, runs from verify.sh, writes frame.ppm + evidence.txt to git-dir/openloop-evidence/, ratchet in evidence.min raised — real output pasted in NOTES.md.

## 3. Ground truth
- roms/LICENSES.md: source/licences for all ROMs (GPL-3.0 suite; CC0 games) [known — read].
- ROM headers: all start with 0x00/0x12-0x14 prefix bytes (e.g. 1-logo: 00e0; 3-corax+: 120a; br8kout: 129f) [known — xxd -l 16]. No CHIP-8 logo reference images, no golden frames, no pass/fail text files, no test-input files in repo.
- roms/ is git-tracked though GOAL.md says git-ignored — known mismatch.
- Known-bad: no emulator, no reference images, no evidence artifacts — everything above is [from memory] until verified.
