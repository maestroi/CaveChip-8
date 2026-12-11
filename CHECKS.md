# CHECKS

Nothing passes yet — the workspace (chip8-core/chip8-cli) is not built; every ground-truth command fails at `cargo build --workspace`. No checks are recorded as green until real output is pasted.

Pending ground-truth checks (none green):
- M1: `cargo build --workspace && target/debug/chip8-cli --frames 1 --screenshot /tmp/f.ppm roms/2-ibm-logo.ch8 && test -s /tmp/f.ppm`
- M2: `target/debug/chip8-cli --frames 120 --screenshot /tmp/ibm.ppm roms/2-ibm-logo.ch8`
- M3: `target/debug/chip8-cli --frames 120 --screenshot /tmp/corax.ppm roms/3-corax+.ch8` and `... /tmp/flags.ppm roms/4-flags.ch8`
- M4: `target/debug/chip8-cli --frames 400 --screenshot /tmp/br8.ppm --input keys.txt roms/br8kout.ch8`
- M5: `target/debug/chip8-cli --frames 400 --screenshot /tmp/danm8ku.ppm --input keys.txt roms/danm8ku.ch8`
- M6: `scripts/evidence.sh` (missing)
