# CHECKS — cavechip-8 (as of 2026-12-09, bootstrap state)

No ground-truth check passes yet — no emulator code exists (no Cargo.toml, no CLI).

- **verify.sh**: `sh verify.sh` — currently FAILS fast ("no Cargo.toml").
- **Evidence script**: `scripts/evidence.sh` — missing, not runnable.
- **Test ROMs (1–7)**: `chip8-cli --frames N --screenshot out.ppm roms/<n>-*.ch8` — CLI missing, not runnable.
- **Games (br8kout, danm8ku)**: headless screenshot + input-script differ-check — CLI missing, not runnable.

When a check passes, replace its line with `- **name**: `command`` (exit 0).
- **logo frame golden**: `cargo test -p chip8-core --test logo` (exit 0 = pass) — logo ROM renders a non-blank 64x32 frame whose hash matches the recorded golden (fails on blank/broken frame).
- **arith/logic unit tests**: `cargo test -p chip8-core --test arith` (exit 0 = pass; 16 tests assert exact v[x]/VF/skip-PC behavior for OR/AND/XOR/ADD/SUB/shifts/equality-skip; fails on a deliberately wrong OR arm).
- **jump unit tests**: `cargo test -p chip8-core --test jump` (exit 0 = pass; 5 tests assert exact PC behavior for JP and Bnnn incl. jump-with-offset quirk; fails on the un-quirked B000 arm).
- **skip-key unit tests**: `cargo test -p chip8-core --test skip_key` (exit 0 = pass; 5 tests assert exact PC skip behavior for 0xE09E/0xE0A1 incl. modulo-16 key index; fails on the guard-fall-through bug where a pressed key hit unimplemented!()).
