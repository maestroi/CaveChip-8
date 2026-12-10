# CHECKS.md — CHIP-8 emulator

- **milestones** (M1–M7, weak): `sh scripts/check_milestones.sh` — prints PASS/FAIL per milestone, exits 0 only if all pass. Latest real run: M1 PASS, M2 PASS, M3 PASS, M4 FAIL (TUI not implemented; headless check impossible), M5 PASS (weak), M6 FAIL (danm8ku blank: 0 nonzero pixels at 20 frames, 108 at 2000), M7 FAIL (scripts/evidence.sh missing). Weak: exit 0 + non-blank, no reference compare, no scripted-input diff.
- **chip8-core skeleton** (M1): `cargo test -p chip8-core` — load ROM, step clear, screen zeroed, key press/release latches (3 tests). Weak: clear path verified by code inspection, not by a distinguishing test.
- **chip8-cli skeleton** (M1): `cargo test -p chip8-cli` — headless run writes a valid 64x32 PPM (header + 6144-byte pixel block), scripted input exits 0, --tui/unknown-flag exit 2.
- **fresh-clone build** (devops): `scripts/fresh-clone-build.sh` — clones the repo to a temp dir and runs `cargo build --workspace` + `cargo test --workspace`; exit 0 = pass (verified failing on a deliberately broken commit: compile error, exit 101).

Weak checks (do not trust as proof): the milestones script — M2/M3 = "exit 0 + non-blank PPM", M5 = "exit 0 + non-blank" (weak: scripted A/D input does nothing — diff 0 at frame 60; the paddle only moves for 7/9 keys, diff 36 vs no-input at frame 3000, paddle row y=30 x 30-35 -> 22-27 (7) / 38-43 (9)); no reference images exist. M6 = blank frame. Strengthen via the M2/M3/M5/M6 reference-compare increments in PLAN.md before claiming M2–M7.
