**Focus:** Wire the games headless — fix the chip8-cli headless loop (per-frame `chip.tick_timers(dt)` + ~10 steps/frame so the delay timer decrements and 500–700 instr/s is reached) so Danm8ku and Br8kout draw: `./target/debug/chip8-cli --frames 2000 --screenshot /tmp/danm8ku.ppm roms/danm8ku.ch8` exits 0 with a non-blank PPM (not just a border). Do NOT add new opcodes — control-flow-aware disassembly of danm8ku confirms it only uses F0xx/E0xx opcodes the core already handles (F00A/F01E/F055/F065/F155/F165/F31E/F755/F765/FA1E/FB1E/FF07/FF15, E29E/E4A1; br8kout only 5AC0/E0A1/FE07/FE15 — no 5XY2/5XY3, no Fx8D/FxFD/FxCD/Fx9D/FxCD/Fx22/Fx40/Fx4A/Fx4F/Fx68).
**Parked:** TUI (M4), evidence.sh ratchet (M7), verify.sh wiring (off-limits), conformance polish — nothing ahead of the games drawing.
**Watch:** the blank frame at 20 frames is a step-count/timer problem, not missing opcodes; 20-frame check stays weak by design; the 2000-frame check is the real gate. Paddle/keys: Br8kout moves only for 7/9 (not A/D) — scripted input must use 7/9.
**Rulings:**
- Blank-frame root cause is the CLI loop (no tick_timers, 1 instr/frame), not chip8-core missing opcodes — confirmed by flow-aware disassembly of danm8ku (only F00A/F01E/F055/F065/F155/F165/F31E/F755/F765/FA1E/FB1E/FF07/FF15, E29E/E4A1, no 5xxx).
- No new 0x5xxx/0xE0xx/0xF0xx opcodes to add — do not add Fx8D/FxFD/FxCD/Fx9D/Fx22/Fx40/Fx68/Fx4A/Fx4F/Fx4F/5XY2/5XY3 or any other missing-opcode increment; the stale list in the old increment was wrong.
- evidence.sh (M7) is a real increment (Group 2) — create the script, not just the ratchet; the old checklist increment that "wire it into verify.sh" stays [!].
- Paddle input: 7 = left, 9 = right (GOAL's A/D is aspirational; scripted keys.txt uses 7/9).
- Weak checks are marked in CHECKS.md and never treated as proof; M5's real gate is the paddle-row diff, not the non-blank milestone line.
- TUI, evidence.sh, conformance polish remain parked; nothing ahead of the games drawing.
