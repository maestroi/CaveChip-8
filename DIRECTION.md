**Focus:** Get the MVP running end to end: wire `scripts/evidence.sh` into `verify.sh` (M6) and fix the stuck br8kout game (M4). Proving command: `target/debug/chip8-cli --frames 400 --screenshot /tmp/br8.ppm --input /tmp/keys_br8.txt roms/br8kout.ch8` — frame after scripted key press must differ from the no-input frame in paddle position; plus `scripts/evidence.sh` exits 0.
**Parked:** [ux] TUI tester runs, CI, M2/M3/M5 check-strengthening, and all polish — none of it is verifiable until the game runs and evidence exists. 5-quirks ROM never (non-goal).
**Watch:** br8kout is stuck — paddle frozen at x30, 7 lit px, frame identical across frames and keys (even 2000 frames); the game/boot path is the root cause, not the CLI flags or tests. Do not polish around it.

**Rulings:**
- Quirks (shift, load/store increment, jump-with-offset, vF reset, wrap/clip): defaults chosen to make the two games play; quirks ROM (5-quirks.ch8) is a non-goal, do not chase it.
- No external crates, no unsafe; std-only terminal/image output (GOAL.md constraint).
- Evidence rule: nothing counts as working without real output pasted into NOTES.md; checks must be able to fail; a non-blank frame alone is not proof.
- M6 (scripts/evidence.sh) is the wiring precondition — it must exist and run from verify.sh before any feature work counts as done; it sits at the top of the unchecked items.
- br8kout fix (M4) is the top failing check and goes before M2/M3/M5 strengthening and any [ux]/CI work.
