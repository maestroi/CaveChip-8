# Plan: CHIP-8 terminal emulator

Target: `chip8-cli` — a Rust CHIP-8 emulator played in a terminal, over SSH: list ROMs, pick one, play with keyboard; headless mode proves every outcome. Workspace: `chip8-core` (no I/O) + `chip8-cli`. Octo quirks off, 64x32, Timendus keypad map, timers 60 Hz.

## Walking skeleton (thinnest path, product runs end to end)

- [ ] Skeleton: `chip8-core` exposes `Emulator` (load, step_frame, screen, sound_on, status_line) with the minimal opcode set needed to boot the ROMs (skip/halt, display/skip), `chip8-cli` parses args, lists ROMs, renders a PPM/half-block screen headless and full-screen in the TUI; `--headless --frames N --screenshot out.ppm` writes a 64x32 grid with a status line. One ROM runs end to end. (Check: `cargo run -- --headless --frames 60 --screenshot /tmp/s.ppm roms/br8kout.ch8` exits 0 and writes a PPM.)
- [ ] [devops] CI + release + versioning near the start: GitHub Actions on push/PR (fmt/clippy/test/build), release workflow building linux x86_64 binary and publishing a GitHub Release with CHANGELOG notes on a `v*` tag (tag matches Cargo.toml version), and a fresh-clone build check (`git clone` into a temp dir, `cargo build --release`, run headless). (Check: `.github/workflows/` exists and `cargo test --workspace` passes from a fresh clone.)
- [ ] [check] Build a measurable check for every ACCEPTANCE.md milestone up front: the `--headless`/screenshot/PPM command for each milestone (M1–M6) and the verify.sh gate, so progress is measured, not claimed. (Check: each `--headless` command below runs against all 9 ROMs without panic.)

## MVP (user can really use it)

- [ ] MVP: the real emulator — all opcodes (Octo quirks off), timers 60 Hz, keypad map, `chip8-cli` lists ROMs and plays one in the terminal (half-block render, status line, Esc/q quit), and `--headless` writes a screenshot; real programs (br8kout, danm8ku, test ROMs) run. (Check: `cargo run -- roms/br8kout.ch8` plays; `chip8-cli --headless --frames 300 --screenshot /tmp/br.ppm roms/br8kout.ch8` exits 0.)
- [ ] [ux] MVP user pass: a tester runs `chip8-cli` like a person, blind to the author's notes — list ROMs, arrows+Enter, play Br8kout in the terminal, Esc back, Esc/q quits clean — and reports the experience (not only the checklist). (Check: tester reports playable; `--headless` screenshot of br8kout shows paddle/ball/bricks.)

## Milestones (one item per ACCEPTANCE.md milestone, in order)

- [ ] M1: list UI — `chip8-cli` (no args) opens full-screen list of ROMs in roms/ with title + one-line how-to; arrows+Enter start one; Esc/q quits, terminal left clean. (Check: `chip8-cli --headless --frames 1 --screenshot /tmp/list.ppm roms/br8kout.ch8` runs; TUI list verified by a human/tester.)
- [ ] M2: Br8kout plays — `chip8-cli roms/br8kout.ch8` starts: paddle near bottom, ball in play, bricks at top in rows, score at top; A/D slide paddle; ball bounces; bricks disappear; score increments. (Check: `chip8-cli --headless --frames 600 --screenshot /tmp/br.ppm roms/br8kout.ch8` then eyeball /tmp/br.ppm.)
- [ ] [ux] ux pass after M1–M2: tester plays Br8kout in the real terminal, blind to the author's notes, judges speed/responsiveness and the list experience; reports. (Check: tester plays br8kout in-terminal, reports.)
- [ ] M3: Danm8ku — title screen first (game name, "press a key"); key starts; ship moves with W A S D (hex 5/7/8/9); bullet waves come; on hit, waits for a key. (Check: `chip8-cli --headless --frames 300 --screenshot /tmp/dan.ppm --keys /tmp/keys.txt roms/danm8ku.ch8`; verify keypress file works.)
- [ ] M4: Test ROMs pass screens — 2-ibm-logo → IBM logo; 3-corax+ → all checkmarks; 4-flags → all checkmarks; 6-keypad → each key lights when pressed (same key map). (Check: `chip8-cli --headless --frames 300 --screenshot /tmp/out.ppm roms/<rom>`; compare /tmp/out.ppm to the suite pictures in REFERENCES.md.)
- [ ] [ux] ux pass after M3–M4: tester plays Danm8ku and the test ROMs in the real terminal, reports (blind to author's notes). (Check: tester plays danm8ku + 6-keypad in-terminal, reports.)
- [ ] M5: Headless mode works for all above: `chip8-cli --headless --frames N --screenshot out.ppm [--keys keys.txt] <ROM>` writes out.ppm (64x32 half-block grid, status line), no terminal, exit 0; bad file → one-line error, exit 1, no panic. (Check: run it on all 9 ROMs.)
- [ ] M6: Sound timer tracked — 7-beep.ch8 shows a beep marker in the status line (no audio). (Check: `chip8-cli --headless --frames 300 --screenshot /tmp/beep.ppm roms/7-beep.ch8`; status line shows beep marker.)
- [ ] [ux] ux pass after M5–M6: tester runs the headless checks and the real frontend over SSH, judges the experience; reports. (Check: tester reports headless + TUI experience.)
- [ ] M7: Done — CI (fmt/clippy/test/build) + release workflow for v* tags + README (install, how to play, key map). (Check: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test` pass; `.github/workflows/` exists.)

## Polish and exact conformance (last)

- [ ] Polish: README (install, how to play, key map, headless usage), CHANGELOG + version match, `cargo fmt`/`clippy` clean, `verify.sh` green; 1-chip8-logo and 5-quirks only need to run (5-quirks not required to pass); screenshots match references. (Check: `./verify.sh` passes.)
- [ ] [ux] Final polish pass: tester runs the full product as a person end to end (list → play both games → test ROMs → headless) and reports the experience and any rough edges; fix the small items found (`fix:` items only). (Check: tester report + `verify.sh` green.)
