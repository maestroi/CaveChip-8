# CHECKS

Ground-truth checks run 2026-12-11 (exit 0 = pass):

- **M1** (M1): `cargo build --workspace && target/debug/chip8-cli --frames 1 --screenshot /tmp/f.ppm roms/2-ibm-logo.ch8 && test -s /tmp/f.ppm` — exit 0, valid non-blank 64x32 P6 frame. **Weak** (non-blank only).
- **M2** (M2): `target/debug/chip8-cli --frames 120 --screenshot /tmp/ibm.ppm roms/2-ibm-logo.ch8` — exit 0, non-blank frame showing the IBM logo emblem (~230 lit px). **Weak** (non-blank only, no reference compare).
- **M3** (M3): `target/debug/chip8-cli --frames 120 --screenshot /tmp/corax.ppm roms/3-corax+.ch8` and `... /tmp/flags.ppm roms/4-flags.ch8` — exit 0, non-blank frames (~563 / ~495 lit px). **Weak** (pass screen not verified against the suite's documented pass marker).
- **M4** (M4): `target/debug/chip8-cli --frames 400 --screenshot /tmp/br8.ppm --input /tmp/keys_br8.txt roms/br8kout.ch8` — exit 0 but **FAILING**: game stuck, paddle frozen at x30, 7 lit px, identical across frames/keys.
- **M5** (M5): `target/debug/chip8-cli --frames 400 --screenshot /tmp/danm8ku.ppm --input /tmp/keys_danm.txt roms/danm8ku.ch8` — exit 0, title screen renders (~294 lit px), 294 diff px after the scripted key press. **Weak** (start frame blank; non-blank/diff only).
- **M6** (M6): `scripts/evidence.sh` — exit 0; frame.ppm + evidence.txt saved under `.git/openloop-evidence/`; ratchet in evidence.min (230 lit px); verified it fails on an inflated evidence.min (exit 1).
- **verify.sh**: `./verify.sh` — exit 0 (fmt/clippy/test green, 1 smoke test passes).

Weak checks: M1, M2, M3, M5 are non-blank/exit-0 only — none compare against a reference; strengthening increments are in PLAN.md.
