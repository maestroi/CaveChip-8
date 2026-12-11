# ARCHITECTURE — CHIP-8 emulator (Rust workspace)

No code yet (stale `target/` artifacts only; no Cargo.toml/source). Target layout:

- `chip8-core` (lib): CPU, memory, timers, registers, display/key state, quirks config, ROM loading, instruction stepping, PPM/frame capture. No I/O beyond reading a ROM file.
- `chip8-cli` (bin): arg parsing, `--tui` terminal renderer (64x32 half-blocks), `--frames N --screenshot out.ppm [--input keys.txt]` headless mode, input handling. Depends on chip8-core only.
- Tests: unit tests in chip8-core (`src/` + `#[cfg(test)]`) and integration/CLI tests in chip8-cli (`tests/`). Reference data: `roms/*.ch8` only (no reference images yet).
- `scripts/evidence.sh` + `evidence.min`: ratchet evidence, run from verify.sh.

Interfaces (chip8-core -> chip8-cli):
```rust
struct Cpu { /* registers, memory, display 64x32, timers, quirks config */ }
impl Cpu {
    fn load(rom: &[u8]) -> Result<Self, Error>;
    fn step(&mut self);                 // one instruction
    fn tick(&mut self, dt_ms: u64);     // timers at ~60 Hz
    fn display(&self) -> &[u8; 64*32];
    fn keys(&mut self, held: [bool; 16]);
}
fn screenshot_ppm(display: &[u8; 64*32], path: &Path) -> io::Result<()>;
```

Dependency rule: `chip8-cli` -> `chip8-core`; `chip8-core` never depends on chip8-cli or terminal code.

Note: target/ holds stale build output — do not reuse; rebuild from scratch.
