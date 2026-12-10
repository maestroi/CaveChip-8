# Plan archive (finished increments moved out of PLAN.md)

## Group 0 — Walking skeleton (M1: workspace builds, --help prints)

- [x] `[devops]` Workspace skeleton: root `Cargo.toml`, `chip8-core` (lib) and `chip8-cli` (bin) crates; `cargo build` succeeds; `chip8-cli --help` prints usage. (M1)

## Group 0 — Walking skeleton (M1: workspace builds, --help prints)

- [x] `chip8-core` skeleton: `Chip8::new(rom, cfg)` loads ROM, `step()` executes a minimal opcode set (e.g. 0x00E0 clear, 0x00EE return), `screen()` returns 64x32 buffer, key press/release latches; unit test: load ROM, step, screen clears.
- [x] `chip8-cli` skeleton: arg parser (`--tui`, `--frames N --screenshot out.ppm [--input keys.txt]`, `--help`), headless frame loop, 1-bit PPM writer; headless run of any ROM exits 0 and writes a 64x32 PPM (possibly blank).
- [x] `[devops]` crate versions 0.1.0 in both crates + GitHub Actions workflow (fmt/clippy/test/build).
- [x] `[devops]` fresh-clone build check: build the workspace from a fresh clone in a temp dir (`cargo package`-style).
- [x] `[check]` Create `scripts/check_milestones.sh`: a standalone POSIX sh script that runs each M1–M7 headless command (`cargo build --workspace`, `chip8-cli --help` exit 0, `--frames N --screenshot` of roms/2-ibm-logo.ch8 non-blank, corax+/flags headless runs exit 0 + non-blank, Br8kout/Danm8ku headless runs), prints one `PASS <M>` / `FAIL <M>` line per milestone and exits 0 only if all pass; do not touch verify.sh (wiring is the next increment).
- [x] `chip8-core`: `step()` in chip8-core/src/lib.rs — add the immediate/skip opcodes (0x3xxx skip if V==imm, 0x4xxx skip if V!=imm, 0x5xxx skip if V==V, 0x6xxx set imm, 0x7xxx add imm, 0x9xxx skip if V!=V); unit test in chip8-core/tests/ (red before impl).
- [x] `chip8-core`: `step()` in chip8-core/src/lib.rs — add set-I (0xA000), jump-with-offset (0xB000), and display (0xDxxx, wrap/clip) opcodes; unit tests in chip8-core/tests/ (red before impl).

## Group 1 — MVP: real core, headless screenshots (M2, M3)

- [x] `chip8-core`: immediate/skip opcodes — 0x3xxx (skip if V==imm), 0x4xxx (skip if V!=imm), 0x5xxx (skip if V==V), 0x6xxx (set imm), 0x7xxx (add imm), 0x9xxx (skip if V!=V); unit tests for the core opcodes.

## Group 1 — MVP: real core, headless screenshots (M2, M3)

- [x] `chip8-core`: set-I / jump / rand opcodes — 0xA000 (set I), 0xB000 (jump to I+V[x], jump-with-offset quirk), 0xC000 (rand & imm); unit tests.
- [x] `chip8-core`: logic opcodes 0x8000–0x8005 — 0x8000 (set), 0x8001 (or), 0x8002 (and), 0x8003 (xor), 0x8004 (add, vF reset + wrap quirk), 0x8005 (sub, vF reset + wrap quirk); unit tests.
- [x] `chip8-core`: shift/sub-borrow opcodes 0x8xxx — 0x8006 (shr, vF reset + wrap/clip quirk), 0x8007 (sub, vF reset + borrow quirk), 0x800E (shl, vF reset + wrap/clip quirk); unit tests.
- [x] `chip8-core`: subroutines + display — 0x00EE (return), 0xDxxx (display, wrap/clip quirk); unit tests.
- [x] `chip8-core`: memory + timers — 0xF055/0xF065 (store/load, load/store-increment quirk), 0xF007/0xF015 (delay timer), `tick_timers` at 60 Hz; unit tests.
- [x] `chip8-core`: 0xE0xx skip-if-key-pressed in `step()` (chip8-core/src/lib.rs) — `0xEx9E` skip if V[x]'s key pressed, `0xExA1` skip if not pressed, key = V[x] & 0x0F (x = bits 8-11), skip pc = addr+2; unit tests in chip8-core/tests/.
- [x] `chip8-core`: 0xF018 in the 0xF0xx arm of `step()` (chip8-core/src/lib.rs) — sound_timer = V[x]; unit test.
- [x] `chip8-core`: 0xF01E in the 0xF0xx arm of `step()` (chip8-core/src/lib.rs) — i += V[x] (reference + repo ROMs, e.g. 6-keypad.ch8 `f01e`/`f51e`, use this; the prior plan text "key press -> V[x]" was wrong — get-key is 0xF00A); unit test.
