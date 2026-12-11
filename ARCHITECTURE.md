# Architecture

Cargo workspace, two crates. Core logic never depends on the frontend.

- `chip8-core` — emulator, no I/O: memory, registers, timers, keypad state, opcode execution, frame stepping, screenshot/status snapshot.
- `chip8-cli` — terminal UI + headless runner: arg parsing, ROM discovery/listing, terminal (alternate screen, half-block rendering), headless mode, PPM/status output. Depends only on `chip8-core`.

Interfaces (core → cli):
```rust
// chip8-core
pub struct Emulator { /* memory, vregs, stack, timers, keypad, pc */ }
impl Emulator {
    pub fn load(rom: &[u8]) -> Result<Self, Error>;          // invalid file -> Err
    pub fn step_frame(&mut self, keys: &[bool; 16]) -> FrameInfo; // run N instr, tick timers/screen
    pub fn screen(&self) -> [bool; 64 * 32];                 // 64x32 pixels
    pub fn sound_on(&self) -> bool;                           // beep marker
    pub fn status_line(&self) -> String;                      // keys + P pause + beep marker
}
// chip8-cli
fn main() -> ExitCode;      // parse args: --headless/--frames/--screenshot/--keys/--speed, ROM path
fn run_tui(rom: &Path) -> ExitCode;
fn run_headless(opts: &HeadlessOpts) -> ExitCode;  // exit 1 + one-line error on bad ROM, no panic
```
Dependency rule: `chip8-cli` → `chip8-core` only; `chip8-core` depends on nothing.

Layout: core in `chip8-core/src/` (lib.rs + submodules: cpu/screen/keys/timers), cli in `chip8-cli/src/` (main.rs + tui.rs + headless.rs + render.rs). Tests: core unit tests in `chip8-core/src`, cli integration tests in `chip8-cli/tests/` (incl. `--headless` + screenshot checks). Reference ROMs in `roms/` (+ LICENSES.md, REFERENCES.md); expected-frame references in `roms/`/test fixtures, not committed binaries.

Now: skeleton only — `chip8-core` exposes a `CORE_VERSION` sentinel and `chip8-cli` prints a version line; nothing exists yet.
Changes needed: implement the core (all opcodes, Octo quirks off), rewrite cli (list UI, game UI, headless runner), replace smoke test with real headless/screenshot tests. No structural change.
