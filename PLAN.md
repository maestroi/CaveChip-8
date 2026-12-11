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

- [x] M1 Workspace builds and runs headless (check: `cargo build --workspace && target/debug/chip8-cli --frames 1 --screenshot /tmp/f.ppm roms/2-ibm-logo.ch8 && test -s /tmp/f.ppm`) — create root `Cargo.toml` (workspace: chip8-core lib + chip8-cli bin, no external deps, no unsafe), `chip8-core/src/lib.rs`, `chip8-cli/src/main.rs`; this is the root dependency of everything else
- [ ] M6 Evidence ratchet (check: `scripts/evidence.sh` exits 0; `frame.ppm` + `evidence.txt` saved under `$(git rev-parse --git-dir)/openloop-evidence/`; `verify.sh` exits 0) — `scripts/evidence.sh` does not exist yet: create it (runs the headless CLI, writes frame.ppm + evidence.txt, fails when worse than `evidence.min`, ratchet only rises) and wire it into `verify.sh`; must run before any feature work counts as done
- [ ] M4 Br8kout plays (check: `target/debug/chip8-cli --frames 400 --screenshot /tmp/br8.ppm --input /tmp/keys_br8.txt roms/br8kout.ch8` exits 0 AND the frame after a scripted key press differs from the no-input frame in the paddle position) — FAILING: paddle frozen at x30, only 7 lit px, frame identical across frames/keys (`--frames 2000` also shows 7 lit px); game never starts or never moves — fix the game/boot path before anything else
- [ ] strengthen M2 IBM logo (non-blank is a weak check): assert exact lit-pixel count / compare against a checked-in reference frame, not just non-blank (check: same command + pixel-count assert)
- [ ] strengthen M3 corax+ and flags (non-blank is a weak check): assert the documented pass-screen marker / exact frame for both ROMs, not just non-blank (check: same commands + exact-frame assert)
- [ ] M5 Danm8ku plays (check: `target/debug/chip8-cli --frames 400 --screenshot /tmp/danm8ku.ppm --input /tmp/keys_danm.txt roms/danm8ku.ch8` exits 0; frame differs from frame before the scripted key press) — weak: start frame at 50 is blank and the check is non-blank/diff-only; strengthen to a paddle/player-move assertion (check: same command, assert lit-pixel/player-position change vs no-input frame)
- [ ] [ux] M4 real frontend: tester runs `target/debug/chip8-cli --tui roms/br8kout.ch8` over SSH and reports (paddle moves, bricks disappear, score changes, Esc exits cleanly)
- [ ] [ux] M5 real frontend: tester runs `target/debug/chip8-cli --tui roms/danm8ku.ch8` over SSH and reports (title screen, keypress starts, player moves and shoots)
- [ ] [ux] M1–M3 real product: tester runs `target/debug/chip8-cli --frames 120 --screenshot /tmp/ibm.ppm roms/2-ibm-logo.ch8` and `--tui roms/2-ibm-logo.ch8` (headless + TUI) and reports
- [ ] [devops] CI pipeline: `.github/workflows/ci.yml` (or equivalent) runs `cargo build --workspace`, `cargo test --workspace`, `cargo clippy`, `cargo fmt --check` from a fresh clone; version pinned in `Cargo.toml` (e.g. 0.1.0); `verify.sh` green on a fresh clone
