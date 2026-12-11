# PLAN — CHIP-8 emulator

Goal (GOAL.md): a CHIP-8 emulator in Rust (`chip8-core` lib + `chip8-cli` bin) that plays the games in `roms/` in a terminal, over SSH, well enough that a person can sit down and play Br8kout. Non-goals: cycle accuracy, quirks ROM, sound output (track the beep flag only), SUPER-CHIP/XO-CHIP, GUI window, debugger UI.

## Order of work

1. Walking skeleton — thinnest path through every module in ARCHITECTURE.md (input → what the user sees) so the product runs end to end early.
2. An early increment that builds a check for each milestone in ACCEPTANCE.md (M1–M6), so progress is measured, not claimed.
3. MVP — real programs run and are playable in the intended frontend (headless + TUI).
4. Deepen correctness and completeness milestone by milestone (M1 → M6).
5. Polish and exact conformance last (evidence ratchet, verify.sh, fmt/clippy/tests green, docs).

---

## 1. Walking skeleton (thinnest path, end to end)

- `cargo new` workspace: root `Cargo.toml` (workspace, members `chip8-core` + `chip8-cli`), no external deps, no unsafe. `.gitignore` already covers `target/`.
- `chip8-core`: ROM load (`Cpu::load`, error type), register/memory/display state (64x32), a minimal but correct instruction stepper for the opcodes the games and test ROMs need (`00E0` clear, `00EE` return, `1nnn` jump, `2nnn` call, `3xkk`/`4xkk` skip, `5xy0`/`9xy0` skip, `6xkk`/`7xkk`, `8xy0`/`8xy1`/`8xy2`/`8xy3`/`8xy4`/`8xy5`/`8xy6`/`8xy7`/`8xyE`, `9xy0`, `Annn`/`Bnnn` jump-with-offset, `Cxkk` rand, `Dxyn` draw, `Ex9E`/`ExA1` key, `Fx07`/`Fx15`/`Fx18`/`Fx29` timers/delays/sound/sprite font, plus `0nnn`/`0fff`-style halt), ~60 Hz timers via `tick`, `display()`, `keys()`, PPM capture via `screenshot_ppm`.
- `chip8-cli`: arg parse (`--tui`, `--frames N`, `--screenshot out.ppm`, `--input keys.txt`, ROM path), headless loop (step N frames, apply `keys.txt` events, write PPM), minimal TUI (raw terminal, 64x32 half-blocks, Esc quits).
- Done when: `cargo build --workspace` exits 0 and `chip8-cli --frames 1 --screenshot /tmp/f.ppm roms/2-ibm-logo.ch8` exits 0 and writes a non-blank frame.

## 2. Checks for each milestone (early, before feature work)

Build a check for every ACCEPTANCE.md milestone (script or command, recorded here as the `(check: ...)` below) so each milestone is measured. These checks are what the milestone checkboxes run; nothing counts as done without its check passing and real output pasted into NOTES.md.

## 3. MVP (user can really use it)

- Headless mode works for all test ROMs + both games: exit 0, real frame written.
- TUI mode: 64x32 screen with unicode half-blocks, keys held by the player move the paddle in Br8kout, Esc exits cleanly and restores the terminal; works over SSH.
- Both games reach their title screen and start on a key press.
- Done when: M1–M3 pass headless; Br8kout and Danm8ku show their title screens headless and in the TUI, and a scripted key changes the frame.

## 4. Deepen correctness / completeness (milestone by milestone)

- M4 Br8kout: paddle moves with A/D; ball bounces; bricks disappear and score changes as ball hits them.
- M5 Danm8ku: title screen, keypress starts, player moves and shoots.
- M6 evidence ratchet: `scripts/evidence.sh` + `evidence.min`, wired into `verify.sh`.

## 5. Polish / exact conformance (last)

- Quirks defaults documented (shift, load/store increment, jump-with-offset, vF reset, wrap/clip) that make both games play; `verify.sh` exits 0 (fmt/clippy/tests); no build output committed; evidence.min ratchet only rises.

---

## Milestone checkboxes (one item per ACCEPTANCE.md milestone, in order)

- [ ] Build a check for each ACCEPTANCE.md milestone (M1–M6): one command/script per milestone recorded as the `(check: ...)` below, run before any feature work, so progress is measured not claimed
- [ ] [devops] CI pipeline: `.github/workflows/ci.yml` (or equivalent) runs `cargo build --workspace`, `cargo test --workspace`, `cargo clippy`, `cargo fmt --check` from a fresh clone; version pinned in `Cargo.toml` (e.g. 0.1.0); `verify.sh` green on a fresh clone
- [ ] M1 Workspace builds and runs headless (check: `cargo build --workspace && target/debug/chip8-cli --frames 1 --screenshot /tmp/f.ppm roms/2-ibm-logo.ch8 && test -s /tmp/f.ppm`)
- [ ] M2 IBM logo passes (check: `target/debug/chip8-cli --frames 120 --screenshot /tmp/ibm.ppm roms/2-ibm-logo.ch8 && test -s /tmp/ibm.ppm` — non-blank frame, recognisable IBM logo)
- [ ] M3 corax+ and flags pass (check: `target/debug/chip8-cli --frames 120 --screenshot /tmp/corax.ppm roms/3-corax+.ch8 && target/debug/chip8-cli --frames 120 --screenshot /tmp/flags.ppm roms/4-flags.ch8 && test -s /tmp/corax.ppm && test -s /tmp/flags.ppm` — each writes a non-blank pass-screen frame)
- [ ] [ux] M1–M3 real product: tester runs `target/debug/chip8-cli --frames 120 --screenshot /tmp/ibm.ppm roms/2-ibm-logo.ch8` and `--tui roms/2-ibm-logo.ch8` (headless + TUI) and reports
- [ ] M4 Br8kout plays (headless proxy: `target/debug/chip8-cli --frames 400 --screenshot /tmp/br8.ppm --input keys.txt roms/br8kout.ch8` exits 0; frame differs from frame before the scripted key press in the paddle position)
- [ ] M5 Danm8ku plays (headless proxy: `target/debug/chip8-cli --frames 400 --screenshot /tmp/danm8ku.ppm --input keys.txt roms/danm8ku.ch8` exits 0; frame differs from frame before the scripted key press)
- [ ] M6 Evidence ratchet (check: `scripts/evidence.sh` exits 0, `frame.ppm` + `evidence.txt` saved under `$(git rev-parse --git-dir)/openloop-evidence/`, `verify.sh` exits 0)
- [ ] [ux] M4 real frontend: tester runs `target/debug/chip8-cli --tui roms/br8kout.ch8` over SSH and reports (paddle moves, bricks disappear, score changes, Esc exits cleanly)
- [ ] [ux] M5 real frontend: tester runs `target/debug/chip8-cli --tui roms/danm8ku.ch8` over SSH and reports (title screen, keypress starts, player moves and shoots)
- [ ] [fix] only if a check above fails: one failing/weak check, fixed

Note: M4/M5 items use the headless proxy check because their only in-repo check is "a game plays in the terminal"; the `[ux]` items after them send a tester to the real frontend. The check-build and `[devops]` items come first so the milestones are measured and a broken build/CI is caught early.
