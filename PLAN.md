# PLAN.md — CHIP-8 emulator

Ordered increments. Walking skeleton first (thinnest path through every module,
end to end), then an MVP a person can use, then deepen correctness/completeness
milestone by milestone, then polish/conformance. Each `- [ ]` is one focused
change (one file or one failing test) verifiable in ~10 minutes.

Goal: `chip8-core` lib + `chip8-cli` bin that plays Br8kout and Danm8ku in a
terminal, with headless screenshot/input checks. Quirks configurable; defaults
chosen so the games play. Evidence rule: real command output pasted in NOTES.md.

## Group 0 — Walking skeleton (M1: workspace builds, --help prints)
- [!] `[check]` scripts/check_milestones.sh: runs each M1–M7 headless command (workspace build, `--help`, IBM logo non-blank frame, corax+/flags pass text, Br8kout/Danm8ku frames) and prints PASS/FAIL per milestone; wire it into `verify.sh`.
- [x] `chip8-core`: 0xF01F in the 0xF0xx arm of `step()` (chip8-core/src/lib.rs) — V[x] = next_rand(); unit test.
- [x] `chip8-cli` headless runner: render + eyeball the IBM frame — run the acceptance command, render the PPM via python to PNG, view it, compare against the known-good `1-chip8-logo.ch8` render; confirm the IBM logo is visible; record what looks right/wrong in NOTES.md.
- [x] `chip8-core`/`chip8-cli`: resolve the stray right-edge column — verify sprites 4/5 (0x266/0x275 at x=41/x=49) are the ROM's intended output (the ROM draws 6 sprites; same draw path as the known-good logo); fix `chip8-core/src/lib.rs` 0xDxxx draw ONLY if a bug is found; record the verdict in NOTES.md and mark this increment done.
- [x] chip8-core/src/lib.rs: split jump/call opcodes — 0x1nnn -> pc=imm12, 0x2nnn -> push pc+2 & pc=imm12 (0x1000 currently does CALL); add unit tests (jump lands, call pushes return addr) in chip8-core/tests/jump_call.rs; verify.sh green.
- [x] chip8-core/src/lib.rs: add 0xF00A get key (wait for latched key, store in V[x]), 0xF029 font glyph (I=0x050+(V[x]&0xF)*5), 0xF033 BCD (I,I+1,I+2 = digits), load 5x7 FONT at 0x050 in Chip8::new; unit tests in chip8-core/tests/font_bcd_key.rs; verify.sh green.

## Group 1 — Games draw headless (M6 root cause; blocks MVP)
- [ ] Games headless fix: `chip8-cli/src/main.rs` headless loop never calls `chip.tick_timers()` and steps only 1 instruction per frame (1 instr/frame at ~60fps = ~60 instr/s, below the 500–700/s target; the delay timer never decrements, so Danm8ku parks in its F15/F07 wait loop and renders only a border). Add per-frame `chip.tick_timers(dt)` + N steps/frame (~10), then verify: `./target/debug/chip8-cli --frames 2000 --screenshot /tmp/danm8ku.ppm roms/danm8ku.ch8` exits 0 and writes a non-blank PPM showing the title/game (not just a border), and `./target/debug/chip8-cli --frames 2000 --screenshot /tmp/danm8ku.ppm --input <keypress.txt> roms/danm8ku.ch8` draws the game after a key press. NOTE: the 0x5xxx/0xE0xx/0xF0xx opcode list in the old increment is stale — control-flow-aware disassembly shows danm8ku uses only F0xx/E0xx/5xxx opcodes that already exist (F00A/F01E/F055/F065/F155/F165/F31E/F755/F765/FA1E/FB1E/FF07/FF15, E29E/E4A1; 5AC0 in br8kout) — no new opcodes needed, do NOT add them.
- [ ] `[check]` Danm8ku draws (M6): `./target/debug/chip8-cli --frames 2000 --screenshot /tmp/danm8ku.ppm roms/danm8ku.ch8` exits 0, PPM non-blank with title/game pixels (not just border); plus scripted-input run shows the frame differs after a key press. Fix in chip8-cli/src/main.rs if it fails. (20-frame check stays weak — too few instructions; do not weaken the 2000-frame command.)

## Group 2 — Evidence ratchet (M7; must exist before feature work per GOAL)
- [ ] `scripts/evidence.sh`: runs the headless checks (IBM logo non-blank; Br8kout/Danm8ku frames non-blank + differ after scripted input; corax+/flags non-blank), saves `<check>.ppm` + `<check>.txt` into `$(git rev-parse --git-dir)/openloop-evidence/` (overwrite), ratchets `evidence.min` (raise, never lower); paste real output in NOTES.md.
- [ ] `evidence.min` + ratchet values set per GOAL (Br8kout/Danm8ku frames non-blank and differ after scripted input; IBM logo non-blank; corax+/flags non-blank).

## Group 3 — MVP: real core, games play in the terminal (M4, M5, M6)
- [ ] `chip8-cli` TUI: terminal raw mode, 64x32 screen rendered as unicode half-blocks, ~60 Hz tick, Esc exits cleanly and restores the terminal; no GUI window.
- [ ] `chip8-cli` TUI: key input (A/D and Danm8ku keys) mapped to chip8-core key latches.
- [ ] Br8kout title/attract screen: `chip8-cli --tui roms/br8kout.ch8` draws the breakout layout (paddle near bottom, ball, brick rows, score).
- [ ] Br8kout scripted input: `--frames N --screenshot after.ppm --input keys.txt roms/br8kout.ch8` (keys.txt: "frame key press|release"); frame after A/D press differs from before and the paddle row pixels moved (compare paddle row). NOTE: paddle only moves for 7/9 keys, not A/D — keys.txt must use 7/9.
- [ ] Danm8ku: `--tui` shows its title; a key press starts the game; player ship moves and fires.
- [ ] Danm8ku: headless screenshot after scripted input differs from before.
- [ ] `[ux]` UX pass: tester plays Br8kout and Danm8ku in the TUI like a user, reports in NOTES.md (does it play? what breaks?).
- [ ] `[ux]` UX pass (headless): run IBM logo/corax+/flags headless, eyeball the frames, report in NOTES.md (what looks right/wrong).


## Group 4 — Correctness/conformance after MVP
- [ ] Headless corax+ and flags: `./target/debug/chip8-cli --frames N --screenshot /tmp/out.ppm roms/3-corax+.ch8` and 4-flags.ch8 exit 0, PPM non-blank, eyeball pass screen (corax+: OK-style text; flags: pass display); fix any remaining core bug in chip8-core/src/lib.rs; record verdict in NOTES.md.
- [ ] Strengthen weak checks — M2/M3: IBM logo after 20 cycles, screen non-blank AND differs from blank; corax+/flags: pass text/checkmarks visible (compare against Timendus documented pass screens); add a `CHECKS.md` note marking which checks remain weak.
- [ ] Strengthen weak checks — M5/M6: Br8kout/Danm8ku frames after scripted input differ from before AND paddle/ship pixels moved; add a `CHECKS.md` note marking which checks remain weak.
- [ ] Final conformance pass: `verify.sh` green (check/test/clippy), `cargo fmt --check`, fresh-clone build, `.gitignore` keeps build output out, no unsafe, no external emulation crates; quirks defaults documented in NOTES.md; `evidence.sh` green.

## Notes
- Quirks ROM (5-quirks.ch8) is a non-goal; do not chase it.
- Pass screens are Timendus docs, not in repo — compare by screenshot/eye, never invent text.
- No reference images exist; evidence compares by eye + scripted-input diffs, not by invented pixels.
- Sound is just the beep flag; no audio output.
