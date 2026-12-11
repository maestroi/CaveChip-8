# Plan: CHIP-8 terminal emulator

Target: `chip8-cli` — a Rust CHIP-8 emulator played in a terminal, over SSH: list ROMs, pick one, play with keyboard; headless mode proves every outcome. Workspace: `chip8-core` (no I/O) + `chip8-cli`. Octo quirks off, 64x32, Timendus keypad map, timers 60 Hz.

## Walking skeleton (thinnest path, product runs end to end)

- [x] Wire the stubbed CLI/core into a runnable emulator: implement `chip8-core/src/lib.rs` (Emulator: load, step_frame, screen, status line) and `chip8-cli/src/main.rs` (arg parse, headless PPM screenshot) so `cargo run -- --headless --frames 60 --screenshot /tmp/s.ppm roms/br8kout.ch8` writes a non-blank PPM and exits 0. (Check: that command exits 0 and /tmp/s.ppm is non-blank.)

## MVP (user can really use it)

- [x] MVP: the real emulator — all opcodes (Octo quirks off), timers 60 Hz, keypad map, `chip8-cli` lists ROMs and plays one in the terminal (half-block render, status line, Esc/q quit), and `--headless` writes a screenshot; real programs (br8kout, danm8ku, test ROMs) run. (Check: `cargo run -- roms/br8kout.ch8` plays; `chip8-cli --headless --frames 300 --screenshot /tmp/br.ppm roms/br8kout.ch8` exits 0.)
- [x] [ux] MVP user pass: a tester runs `chip8-cli` like a person, blind to the author's notes — list ROMs, arrows+Enter, play Br8kout in the terminal, Esc back, Esc/q quits clean — and reports the experience (not only the checklist). (Check: tester reports playable; `--headless` screenshot of br8kout shows paddle/ball/bricks.)
- [ ] fix: headless br8kout screenshot shows a clear paddle/ball/bricks layout (frame at ~600 frames). (Check: `chip8-cli --headless --frames 600 --screenshot /tmp/br.ppm roms/br8kout.ch8` then eyeball /tmp/br.ppm: paddle near bottom, ball in play, brick rows at top.)
- [ ] fix: repair TUI/game terminal rendering — full-screen list and half-block game screen drawn in the right place (no row drift, no wrapped lines), arrows visibly move the selection. (Check: tmux session, capture-pane shows the picker with all 9 ROMs in a column and the game screen as a centred 64x32 grid; rows start at the same column.)
- [ ] fix: status line shows keyboard keys (A/D for br8kout, WASD for danm8ku) and --help prints a real help screen and exits 0. (Check: tmux capture of a running br8kout shows A/D in the status line; `chip8-cli --help` exits 0.)
- [ ] fix: quit leaves the terminal clean (clear screen, cursor visible, prompt back on a clean line). (Check: tmux: after Esc/q, capture shows the prompt with no picker/game text and `echo ok` prints ok.)
- [ ] [ux] re-check: tester runs chip8-cli in tmux — no-args picker (arrows+Enter), play br8kout, Esc back, Esc/q quits clean; confirm headless screenshot still shows paddle/ball/bricks.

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
