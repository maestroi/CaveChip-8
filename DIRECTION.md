**Focus:** Build the workspace and get M1 green — `cargo build --workspace && target/debug/chip8-cli --frames 1 --screenshot /tmp/f.ppm roms/2-ibm-logo.ch8 && test -s /tmp/f.ppm`. Everything else is parked behind it.
**Parked:** M2–M6 and both games — no milestone can be verified until chip8-core + chip8-cli exist; M6 evidence ratchet last; 5-quirks ROM never (non-goal).
**Watch:** The workspace does not exist at all (no Cargo.toml, no source, stale `target/` leftover from a died-mid-run attempt). Do not build on stale target/; do not add features before M1/M2/M3 pass.

**Rulings:**
- Quirks (shift, load/store increment, jump-with-offset, vF reset, wrap/clip): defaults chosen to make the two games play; quirks ROM (5-quirks.ch8) is a non-goal, do not chase it.
- No external crates, no unsafe; std-only terminal/image output (GOAL.md constraint).
- Evidence rule: nothing counts as working without real output pasted into NOTES.md; checks must be able to fail; a non-blank frame alone is not proof.
- M1 (workspace build) is first; check-build meta item merged into each milestone's `(check: ...)`; CI parked after MVP.
