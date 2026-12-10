# CHECKS — cavechip-8 (updated 2026-12-10)

- **verify.sh**: `sh verify.sh` — exit 0 (fmt/clippy/build/test all pass).
- **logo golden hash**: `cargo test -p chip8-core --test logo` — exit 0; logo ROM frame matches recorded FNV-1a hash (0xc5ca8a7e88b3f661).
- **arith/logic tests**: `cargo test -p chip8-core --test arith` — exit 0 (16 tests, exact v[x]/VF/skip-PC).
- **jump tests**: `cargo test -p chip8-core --test jump` — exit 0 (5 tests, JP/Bnnn incl. jump-with-offset quirk).
- **skip-key tests**: `cargo test -p chip8-core --test skip_key` — exit 0 (5 tests, 0xE09E/0xE0A1).
- **ROM 1-chip8-logo**: `cargo run --bin chip8-cli -- --frames 120 --screenshot /tmp/out.ppm roms/1-chip8-logo.ch8` — exit 0, P6 64x32, 520/2048 px non-blank. NOW STRONG: exact FNV-1a hash 0xc5ca8a7e88b3f661 asserted in `cargo test --test goldens`.
- **ROM 2-ibm-logo**: same pattern — exit 0, 230/2048 px non-blank. NOW STRONG: exact hash 0xa48d06336f5310e5 in goldens.
- **ROM 4-flags**: same pattern — exit 0, 457/2048 px non-blank. NOW STRONG: exact hash 0xb78c513fd659cd44 in goldens (--quirks test-suite).
- **ROM 6-keypad**: same pattern — exit 0, 46/2048 px non-blank. NOW STRONG: exact hash 0x08681fb9fa8be425 in goldens (--quirks test-suite).
- **ROM 7-beep**: exit 0, all-black frame (blank by design). NOW STRONG: sound_max=18 asserted in goldens + `cargo test -p chip8-core --test beep` + `cargo test -p chip8-cli --test beep`.
- **Games (headless, no input)**: `cargo run --bin chip8-cli -- --frames 60 --screenshot /tmp/out.ppm roms/br8kout.ch8` and `... roms/danm8ku.ch8` — exit 0; br8kout 13/2048 px, danm8ku 540/2048 px. WEAK for danm8ku (no golden). br8kout title now exact-hash 0xf5a53a95f3431e66 in `cargo test -p chip8-core --test br8kout_title`. Scripted gameplay frame not yet covered.

- **halt (0x0000)**: `cargo test -p chip8-core --test halt` — exit 0 (1 test, halts on 0x0000; red before fix: panicked on unimplemented arm).
- **ROM 5-quirks**: `cargo run --bin chip8-cli -- --frames 120 --screenshot /tmp/out.ppm roms/5-quirks.ch8` — exit 0, non-blank (46/2048 px).
- **evidence.sh (M5a)**: `sh scripts/evidence.sh` — exit 0; "evidence: min held at 520", logo nonblank=520, beep sound_max=18 blank=true; evidence.txt written to git-dir/openloop-evidence/. verify.sh wiring BLOCKED (protected file).
- **F000 arms (FX29/FX33/FX1A)**: `cargo test -p chip8-core --test f000_arms` — exit 0 (3 tests; exact BCD values for FX29/FX33, FX1A no-panic). Red before fix: all 3 failed on unimplemented arm.
- **ROM 7-beep (sound state, not non-blank)**: `cargo run --bin chip8-cli -- --frames 120 --screenshot /tmp/beep.ppm roms/7-beep.ch8` — exit 0, prints `sound_max=18 blank=true`; all-black frame; `cargo test -p chip8-core --test beep` and `cargo test -p chip8-cli --test beep` pass. Red verified: breaking the 0x0018 (FX18 sound=) arm makes the core test fail (max_sound=0).
- **draw (0xD000)**: `cargo test -p chip8-core --test draw` — exit 0 (4 tests: clip default, wrap quirk, XOR VF on overlap, no-overlap VF=0). Red verified: disabling clip arm makes draw_clips_at_right_edge_default fail.
- **timer ops (FX07/FX15/FX18/FX1E/FX1F + tick_timers)**: `cargo test -p chip8-core --test timer_ops` — exit 0 (6 tests; exact values, wrapping add, floor-at-zero). Red verified: breaking the 0x0015 arm makes fx15_writes_delay_from_vx fail (5 passed).
- **quirks config (shift/vf-reset/wrap-clip) + quirks ROM path**: `cargo test -p chip8-cli --test quirks` — exit 0 (5 core quirk tests + CLI quirks ROM: exit 0, P6 64x32, >100 px non-blank with --quirks test-suite; red pre-fix: CLI exited 2 usage).

- **Weak checks (2026-12-10, refreshed)**: ROM 1/2/4/5/6 now exact-hash via goldens (not weak); 7-beep sound-state (not weak). STILL WEAK: danm8ku (non-blank only, no golden); br8kout scripted-gameplay frame (title golden exists, no golden for post-input frame); M3/M4 milestones SKIP in check-milestones.sh (M3 --input exists, scripted gameplay not recorded; M4 TUI absent). evidence.sh not wired into verify.sh (protected).

- **evidence.sh (M5a)**: `sh scripts/evidence.sh` — exit 0; writes frame.ppm + evidence.txt (logo nonblank=520, beep sound_max=18 blank=true) to git-dir/openloop-evidence/; ratchets evidence.min (never lowers); red-checked (min=999 → exit 1). verify.sh does NOT run it (protected file, not wired — see NOTES.md).
- **7-ROM goldens (hash + sound-state)**: `cargo test --test goldens` — exit 0 (7 tests: logo 1/2 exact FNV-1a screen hashes 0xc5ca8a7e88b3f661 / 0xa48d06336f5310e5; pass-style 3/4/5/6 exact hashes 0x1f239a36809cff0a / 0xb78c513fd659cd44 / 0x441378324f3d7925 / 0x08681fb9fa8be425 via `--quirks test-suite`-equivalent (test_suite quirks + memory[0x1FF]=1), beep 7 asserts sound_max=18 + blank final frame; each also asserts the frame hash equals the recorded golden PPM in roms/N-golden.ppm). Red verified: corrupting the logo hash makes golden_logo_1 fail; restored.
- **check-milestones (M1/M2)**: `sh scripts/check-milestones.sh` — exit 0; M1 build PASS; roms 1-6 exit 0, 64x32 PPM, non-blank, FNV-1a hash == recorded golden (1: 0xc5ca8a7e88b3f661, 2: 0xa48d06336f5310e5, 3: 0x1f239a36809cff0a, 4: 0xb78c513fd659cd44, 5: 0x441378324f3d7925, 6: 0x08681fb9fa8be425); rom 7 blank-by-design + sound_max=18; M3/M4 SKIP. Red verified: corrupting rom 1 golden -> "FAIL rom 1 — hash ... != golden ..." exit 1.
- **scripted key input (M3)**: `cargo test -p chip8-cli --test input` — exit 0 (2 tests: scripted key press changes br8kout frame vs baseline; bad key in keys.txt exits 2 with "bad key" on stderr; red pre-fix: both fail on unrecognized --input).
- **br8kout title frame (M3)**: `cargo test -p chip8-core --test br8kout_title` — exit 0 (title screen non-blank + exact FNV-1a 0xf5a53a95f3431e66 vs roms/br8kout-golden.ppm; red verified: wrong hash fails).
- **br8kout gameplay frame (M3)**: `cargo test -p chip8-core --test br8kout_gameplay` — exit 0 (non-blank, differs from title 0xf5a53a95f3431e66, exact FNV-1a 0xdf7f0bc36d43136 vs roms/br8kout-gameplay.ppm recorded via `cargo run --bin chip8-cli -- --frames 200 --screenshot /tmp/game.ppm --input keys.txt roms/br8kout.ch8`; red verified: wrong hash fails).

- **check-milestones M3 (scripted gameplay)**: `sh scripts/check-milestones.sh` — exit 0; M3 PASS (exit 0, 64x32 PPM, 13/2048 px non-blank, FNV-1a 0x0df7f0bc36d43136 == roms/br8kout-gameplay.ppm golden, differs from title 0xf5a53a95f3431e66); M4 SKIP (no --tui). Red verified: corrupted golden -> FAIL M3, exit 1.
