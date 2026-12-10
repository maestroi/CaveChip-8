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
