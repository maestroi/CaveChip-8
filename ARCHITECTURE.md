# ARCHITECTURE — cavechip-8

Cargo workspace, two crates. No external emulation deps, no unsafe.

- `chip8-core` (lib): emulator core. `Quirks` (6 bools: shift_reset_vf, shift_v_x_only, vf_reset_on_logic, load_store_increment, jump_with_offset, wrap_clip) + `Quirks::test_suite()`; `Cpu` (memory[4096], v[16], i, pc, stack, sp, delay/sound, screen[2048], keys[16], quirks, halted) — all pub fields; `new()`, `load_rom(&[u8])`, `step()` (one opcode), `draw`/`tick_timers`/`run_frame(instructions)`, `handle_tui_byte(b)->bool`, `render_half_blocks()->String`, `non_blank()`.
- `chip8-cli` (bin): CLI front-end. Parses `--frames N --screenshot out.ppm [--quirks test-suite] [--input keys.txt] [--tui] <rom>`, drives `Cpu`, prints P6 64x32 PPM or TUI; exits 0 on clean run, 2 on usage error.
- Dependency rule: chip8-cli → chip8-core only; chip8-core never depends on the CLI.

```
Cpu::load_rom(&[u8]); Cpu::step(); Cpu::run_frame(instructions);
Cpu::render_half_blocks() -> String; Cpu::handle_tui_byte(b) -> bool;
Cpu::non_blank() -> bool; Quirks::test_suite() -> Quirks;
```

Tests: `chip8-core/tests/*.rs` (unit + ROM golden/hash checks), `chip8-cli/tests/*.rs` (process-level: headless run, scripted input, TUI pty). Reference data: `roms/*.ch8` + `roms/*-golden.ppm` (tracked); evidence: `scripts/evidence.sh` writes frame.ppm + evidence.txt to `git-dir/openloop-evidence/` with a ratchet in `evidence.min`; `scripts/check-milestones.sh`, `verify.sh`.

Exists (mark what changes):
- core is implemented and passing; quirks default to test-suite — keep, do not flip defaults.
- `--quirks` flag exists but is single-value ("test-suite") — fine for the goal; no per-quirk CLI flag needed.
- evidence.sh ratchet exists; keep it raising-only.
- TUI: stdin/pty-driven, ~60Hz timers, Esc exit — keep; no GUI/sound output (non-goal).
