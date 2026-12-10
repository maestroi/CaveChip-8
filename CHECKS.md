# CHECKS.md — CHIP-8 emulator

- **milestones** (M1–M7, weak): `sh scripts/check_milestones.sh` — prints PASS/FAIL per milestone, exits 0 only if all pass; currently M1 PASS, M2–M7 FAIL (blank frames; no TUI; no evidence.sh). Weak: exit 0 + non-blank, no reference compare.
- **chip8-core skeleton** (M1): `cargo test -p chip8-core` — load ROM, step clear, screen zeroed, key press/release latches (3 tests). Weak: clear path verified by code inspection, not by a distinguishing test.
- **chip8-cli skeleton** (M1): `cargo test -p chip8-cli` — headless run writes a valid 64x32 PPM (header + 6144-byte pixel block), scripted input exits 0, --tui/unknown-flag exit 2.
- **fresh-clone build** (devops): `scripts/fresh-clone-build.sh` — clones the repo to a temp dir and runs `cargo build --workspace` + `cargo test --workspace`; exit 0 = pass (verified failing on a deliberately broken commit: compile error, exit 101).

Weak checks (do not trust as proof): the milestones script (M2/M3/M5/M6 = "exit 0 + non-blank PPM", no reference compare — no reference images exist yet); chip8-core skeleton clear test. Strengthen via the M2/M3/M5/M6 reference-compare increments in PLAN.md before claiming M2–M7.
