# LESSONS.md — playbook (small model, keep concrete)

## Where things live
- chip8-core/src/lib.rs — `Emulator` (load, step_frame, screen, status_line), 64x32, Octo quirks off, DEFAULT_SPEED=15; `0x0A` wait stalls the frame; timers tick once per frame.
- chip8-cli/src/main.rs — arg parse (--headless/--frames/--screenshot/--keys/--speed/--help), exit codes (1 = bad ROM, 2 = bad args).
- chip8-cli/src/lib.rs — `key_to_hex` (COSMAC VIP map), `default_speed_for` (br8kout=7, danm8ku=1000, else 15), `list_roms`, `howto_for`.
- chip8-cli/src/headless.rs — runner (frame loop, --keys file: "frame hexkey press|release") + P6 PPM writer (3 bytes/pixel).
- chip8-cli/src/tui.rs / render.rs — full-screen picker + half-block game screen (currently broken; see defects).
- chip8-cli/tests/cli.rs + tui.rs, chip8-core/tests/emulator.rs. roms/ (do not add ROMs; provenance in roms/LICENSES.md).

## Commands (repo root)
- `./verify.sh` — fmt+clippy+test+build; a weak build gate only.
- `cargo test --workspace` (cli PPM test: `cargo test --test cli`).
- `cargo run -- --headless --frames 600 --screenshot /tmp/br.ppm roms/br8kout.ch8` — exit 0 + valid non-blank P6.
- `cargo run -- roms/br8kout.ch8` — TUI (broken; see defects).

## Conventions / facts
- Workspace; core is I/O-free, cli depends on core only; no unsafe, no emulation crates, std only.
- Keypad: [redacted] `1 2 3 4 / Q W E R / A S D F / Z X C V` = hex `1 2 3 C / 4 5 6 D / 7 8 9 E / A 0 B F`, case-insensitive. br8kout: keys 7/9 (A/D). danm8ku: keys 5/7/8/9 (W/A/S/D).
- Timers (delay, sound) tick at 60 Hz, once per frame; speed = instr/frame (br8kout=7, danm8ku=1000, default 15, --speed overrides).
- Headless exit 0 without a written non-blank PPM is NOT a pass — judge by the file.

## Checks and evidence
- Parse the PPM (P6 header, 3 bytes/pixel, 64x32, nonzero bytes), never eyeball or byte-count alone — a 1-byte/pixel P6 writer passed exit 0 while being unreadable.
- "Non-blank"/"exit 0"/"file exists" are weak checks; compare to a reference or parser output. A red test must fail for a real reason.
- Evidence: `$(git rev-parse --git-dir)/openloop-evidence/<check>.ppm` (or .txt), overwritten, never numbered copies.
- Tests run with cwd=crate root → roms/ paths relative to the crate (use manifest-dir).
- verify.sh does not prove the product; check headless output directly.

## Dead ends / mistakes
- Opcode fetch: read big-endian (little-endian drew 0 pixels).
- Never commit target/, binaries, or evidence files.
- Known open defects (do NOT mark M1/M2 done while open): TUI rows drift/no CR/no clear, status line shows hex codes not keyboard keys, --help prints bare usage exit 2 (not a help screen), quit leaves old screen text, headless frame not a clear paddle/ball/bricks layout, game not advancing across frames.
