- **milestones** (M1–M7, weak): `sh scripts/check_milestones.sh` — prints PASS/FAIL per milestone, exits 0 only if all pass; currently M1 PASS, M2–M7 FAIL (no draw opcodes yet; M4 TUI not implemented; M7 evidence.sh missing). Weak: exit 0 + non-blank, no reference compare.
# CHECKS.md — CHIP-8 emulator

No check passes yet: the workspace does not exist, so nothing can run (`verify.sh` fails by design).
When a check passes, add: `- **name** (M#): `command``. Pending checks: IBM logo non-blank frame (M2), corax+/flags pass screens (M3), Br8kout/Danm8ku scripted-input frame diffs (M5/M6).
- **chip8-core skeleton** (M1): `cargo test -p chip8-core` — load ROM, step clear, screen zeroed, key press/release latches (3 tests).
- **chip8-cli skeleton** (M1): `cargo test -p chip8-cli` — headless run writes a valid 64x32 PPM (header + 6144-byte pixel block), scripted input exits 0, --tui/unknown-flag exit 2
- **fresh-clone build** (devops): `scripts/fresh-clone-build.sh` — clones the repo to a temp dir and runs `cargo build --workspace` + `cargo test --workspace`; exit 0 = pass (verified failing on a deliberately broken commit: compile error, exit 101).
