# Architecture: CHIP-8 emulator

Cargo workspace, two crates. No code exists yet; this is the target layout.

- `chip8-core` (lib): CHIP-8 machine. One job: load a ROM, run it deterministically, expose screen/keys/timers.
- `chip8-cli` (bin): CLI. One job: parse args, drive the machine headless (frames/screenshot/input) or in a terminal UI (`--tui`), write PPM frames.

Interfaces (chip8-core):

```rust
pub struct Chip8 { /* state */ }
pub struct Config { /* quirks: shift, load_store_incr, jump_offset, v_reset, wrap/clip; defaults per GOAL */ }
pub enum Key { /* 16 keys */ }
impl Chip8 {
    pub fn new(rom: &[u8], cfg: Config) -> Result<Self, Error>;
    pub fn step(&mut self);                                  // one instruction
    pub fn tick_timers(&mut self, dt: Duration);             // 60 Hz timers
    pub fn screen(&self) -> &[u8; 64 * 32];                  // 0/1 pixels (or 2-color)
    pub fn key_press(&mut self, key: Key);                   // latch key down
    pub fn key_release(&mut self, key: Key);
}
```

Interfaces (chip8-cli):

```rust
fn main();  // args: --tui ROM | --frames N --screenshot out.ppm [--input keys.txt] ROM | --help
// keys.txt: "frame key press|release" lines; --frames: run N frames then write ppm
// PPM writer: 64x32 -> 1-bit PPM (2 colors), non-blank = at least one pixel set
```

Dependencies: `chip8-cli` depends on `chip8-core`; `chip8-core` depends on nothing outside std (no external emulation crates). Core never depends on the CLI.

Tests/checks: unit tests in `chip8-core/src/` (opcodes, timers, quirks); integration tests in `chip8-cli/tests/` (headless screenshot + input). Reference data: `roms/*.ch8` + `roms/LICENSES.md`; `roms/` holds no images. Evidence: `scripts/evidence.sh` (not created yet) runs headless commands, saves frame.ppm + evidence.txt to `git rev-parse --git-dir`/openloop-evidence/, ratchets `evidence.min`. `verify.sh` runs cargo check/test/clippy once the workspace exists.
