# CHECKS — cavechip-8 (as of 2026-12-09, bootstrap state)

No ground-truth check passes yet — no emulator code exists (no Cargo.toml, no CLI).

- **verify.sh**: `sh verify.sh` — currently FAILS fast ("no Cargo.toml").
- **Evidence script**: `scripts/evidence.sh` — missing, not runnable.
- **Test ROMs (1–7)**: `chip8-cli --frames N --screenshot out.ppm roms/<n>-*.ch8` — CLI missing, not runnable.
- **Games (br8kout, danm8ku)**: headless screenshot + input-script differ-check — CLI missing, not runnable.

When a check passes, replace its line with `- **name**: `command`` (exit 0).
