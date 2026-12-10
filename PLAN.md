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

## Group 1 — MVP: real core, headless screenshots (M2, M3)
- [x] `chip8-core`: set-I / jump / rand opcodes — 0xA000 (set I), 0xB000 (jump to I+V[x], jump-with-offset quirk), 0xC000 (rand & imm); unit tests.
- [x] `chip8-core`: logic opcodes 0x8000–0x8005 — 0x8000 (set), 0x8001 (or), 0x8002 (and), 0x8003 (xor), 0x8004 (add, vF reset + wrap quirk), 0x8005 (sub, vF reset + wrap quirk); unit tests.
- [x] `chip8-core`: shift/sub-borrow opcodes 0x8xxx — 0x8006 (shr, vF reset + wrap/clip quirk), 0x8007 (sub, vF reset + borrow quirk), 0x800E (shl, vF reset + wrap/clip quirk); unit tests.
- [x] `chip8-core`: subroutines + display — 0x00EE (return), 0xDxxx (display, wrap/clip quirk); unit tests.
- [x] `chip8-core`: memory + timers — 0xF055/0xF065 (store/load, load/store-increment quirk), 0xF007/0xF015 (delay timer), `tick_timers` at 60 Hz; unit tests.
- [x] `chip8-core`: 0xE0xx skip-if-key-pressed in `step()` (chip8-core/src/lib.rs) — `0xEx9E` skip if V[x]'s key pressed, `0xExA1` skip if not pressed, key = V[x] & 0x0F (x = bits 8-11), skip pc = addr+2; unit tests in chip8-core/tests/.
- [x] `chip8-core`: 0xF018 in the 0xF0xx arm of `step()` (chip8-core/src/lib.rs) — sound_timer = V[x]; unit test.
- [x] `chip8-core`: 0xF01E in the 0xF0xx arm of `step()` (chip8-core/src/lib.rs) — i += V[x] (reference + repo ROMs, e.g. 6-keypad.ch8 `f01e`/`f51e`, use this; the prior plan text "key press -> V[x]" was wrong — get-key is 0xF00A); unit test.
- [x] `chip8-core`: 0xF01F in the 0xF0xx arm of `step()` (chip8-core/src/lib.rs) — V[x] = next_rand(); unit test.
- [x] `chip8-cli` headless runner: render + eyeball the IBM frame — run the acceptance command, render the PPM via python to PNG, view it, compare against the known-good `1-chip8-logo.ch8` render; confirm the IBM logo is visible; record what looks right/wrong in NOTES.md.
- [x] `chip8-core`/`chip8-cli`: resolve the stray right-edge column — verify sprites 4/5 (0x266/0x275 at x=41/x=49) are the ROM's intended output (the ROM draws 6 sprites; same draw path as the known-good logo); fix `chip8-core/src/lib.rs` 0xDxxx draw ONLY if a bug is found; record the verdict in NOTES.md and mark this increment done.
- [x] chip8-core/src/lib.rs: split jump/call opcodes — 0x1nnn -> pc=imm12, 0x2nnn -> push pc+2 & pc=imm12 (0x1000 currently does CALL); add unit tests (jump lands, call pushes return addr) in chip8-core/tests/jump_call.rs; verify.sh green.
- [ ] chip8-core/src/lib.rs: add 0xF00A get key (wait for latched key, store in V[x]), 0xF029 font glyph (I=0x050+(V[x]&0xF)*5), 0xF033 BCD (I,I+1,I+2 = digits), load 5x7 FONT at 0x050 in Chip8::new; unit tests in chip8-core/tests/font_bcd_key.rs; verify.sh green.
- [ ] Headless corax+ and flags: `./target/debug/chip8-cli --frames N --screenshot /tmp/out.ppm roms/3-corax+.ch8` and 4-flags.ch8 exit 0, PPM non-blank, eyeball pass screen (corax+: OK-style text; flags: pass display); fix any remaining core bug in chip8-core/src/lib.rs; record verdict in NOTES.md.
- [ ] `[ux]` UX pass (tester runs like a user): run IBM logo/corax+/flags headless, eyeball the frames, report in NOTES.md (what looks right/wrong).

## Group 2 — Games play in the terminal (M4, M5, M6)
- [ ] `chip8-cli` TUI: terminal raw mode, 64x32 screen rendered as unicode half-blocks, ~60 Hz tick, Esc exits cleanly and restores the terminal; no GUI window.
- [ ] `chip8-cli` TUI: key input (A/D and Danm8ku keys) mapped to chip8-core key latches.
- [ ] Br8kout title/attract screen: `chip8-cli --tui roms/br8kout.ch8` draws the breakout layout (paddle near bottom, ball, brick rows, score).
- [ ] Br8kout scripted input: `--frames N --screenshot after.ppm --input keys.txt roms/br8kout.ch8` (keys.txt: "frame key press|release"); frame after A/D press differs from before and the paddle row pixels moved (compare paddle row).
- [ ] Danm8ku: `--tui` shows its title; a key press starts the game; player ship moves and fires.
- [ ] Danm8ku: headless screenshot after scripted input differs from before.
- [ ] `[ux]` UX pass: tester plays Br8kout and Danm8ku in the TUI like a user, reports in NOTES.md (does it play? what breaks?).

## Group 3 — Evidence ratchet and conformance (M7)
- [ ] `scripts/evidence.sh`: runs headless commands, saves `<check>.ppm` + `<check>.ref.ppm` + `<check>.txt` into `$(git rev-parse --git-dir)/openloop-evidence/` (one set per check; overwrite, never keep numbered copies), ratchets `evidence.min` (raise, never lower); paste real output in NOTES.md.
- [ ] `evidence.min` + evidence ratchet per GOAL: Br8kout/Danm8ku frames non-blank and differ after scripted input; IBM logo/corax+/flags pass text confirmed; ratchet values set.
- [ ] Strengthen weak checks — M2/M3: IBM logo after 20 cycles, screen non-blank AND differs from blank; corax+/flags: pass text/checkmarks visible (compare against Timendus documented pass screens); add a `CHECKS.md` note marking which checks remain weak.
- [ ] Strengthen weak checks — M5/M6: Br8kout/Danm8ku frames after scripted input differ from before AND paddle/ship pixels moved; add a `CHECKS.md` note marking which checks remain weak.
- [ ] Final conformance pass: `verify.sh` green (check/test/clippy), `cargo fmt --check`, fresh-clone build, `.gitignore` keeps build output out, no unsafe, no external emulation crates; quirks defaults documented in NOTES.md; `evidence.sh` green.

## Notes
- Quirks ROM (5-quirks.ch8) is a non-goal; do not chase it.
- Pass screens are Timendus docs, not in repo — compare by screenshot/eye, never invent text.
- No reference images exist; evidence compares by eye + scripted-input diffs, not by invented pixels.
- Sound is just the beep flag; no audio output.
