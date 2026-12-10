# LESSONS.md — cavechip-8 playbook (history lives in NOTES.md; verify with ./verify.sh)

## Where things live
- Workspace Cargo.toml: chip8-core (lib) + chip8-cli (bin), std-only, no external crates. `verify.sh` = fmt + clippy(-D warnings) + build + test -> "verify: OK". verify.sh is PROTECTED: never edit it (session aborts).
- chip8-core/src/lib.rs: `Quirks { shift_reset_vf, shift_v_x_only, vf_reset_on_logic, load_store_increment, jump_with_offset, wrap_clip }`; default = all-off + wrap_clip=true; `test_suite()` = all-off + wrap. `Cpu`: memory[4096]@0x200, v[16], i, pc, stack, delay/sound, screen[2048], keys[16], halted. `step()` dispatches on op & 0xF000; unhandled arms = `unimplemented!()` (never silent no-op). Other methods: run_frame, tick_timers (floor 0), draw (clip default; wrap via %64/32 when wrap_clip=false), render_half_blocks(), handle_tui_byte(), load_rom(), non_blank().
- chip8-cli/src/main.rs: args `--tui [--frames N] [--screenshot out.ppm] [--quirks test-suite] [--input keys.txt] <rom>`; headless needs frames+screenshot+rom; prints `sound_max=N blank=true|false`; blank frame still exits 0. Auto test-suite quirks + memory[0x1FF]=1 when rom stem starts with 5-quirks/6-keypad and no explicit --quirks (explicit flag wins; unknown quirks exit 2). --input lines `<frame> <key> <down|up>` (key digit 0-f or 1234QWERASDFZXCV; bad line exit 2). TUI: `stty raw -echo` / `stty sane`, ~16ms/frame (~60Hz), ~500 instr/frame.
- scripts/evidence.sh: logo+beep headless -> git-dir/openloop-evidence/{frame.ppm,beep.ppm,evidence.txt}; asserts logo FNV-1a hash == 0xc5ca8a7e88b3f661 BEFORE the evidence.min ratchet (raise only); beep sanity (sound>0 + blank). NOT wired into verify.sh (protected); runs in CI (.github/workflows/ci.yml).
- scripts/check-milestones.sh: M1 build; M2 ROMs 1-6 exact FNV-1a hash vs git-ignored goldens (3-6 test-suite), 7 blank+sound_max=18; M3 gameplay hash 0x0df7f0bc36d43136; M4 real-pty harnesses then pipe-Esc smoke (pipe skipped on pty failure).
- scripts/generate-goldens.sh: regenerate git-ignored roms/*-golden.ppm from committed ROMs (needed after fresh clone; never commit goldens).
- scripts/pty_tui_check.py / pty_esc_check.py / pty_full_layout_check.py: python3 pty.fork harnesses — 32 layout keys + lowercase, R/S paddle (30-35 -> 6-11), Esc exit 0 <1s.
- Tests: chip8-core/tests/ (logo, arith, jump, load_store, skip_key, f000_arms, halt, draw, timer_ops, stack_keypad, quirks, tui_keys, tui_keys_full, tui, beep, goldens, br8kout_title/gameplay, danm8ku, unimplemented_arms) + chip8-cli/tests/ (blank_frame, input, quirks, tui, tui_pty, tui_keys_pty, tui_esc_pty, tui_full_layout_pty, auto_test_suite, beep, logo_hash).
- Golden FNV-1a: 1 0xc5ca8a7e88b3f661, 2 0xa48d06336f5310e5, 3 0x1f239a36809cff0a, 4 0xb78c513fd659cd44, 5 0x441378324f3d7925, 6 0x08681fb9fa8be425; br8kout title 0xf5a53a95f3431e66, gameplay 0x0df7f0bc36d43136; danm8ku 0x1b1d9864d950c6e5. roms/*.ppm goldens git-ignored — never commit. keys.txt: `5 7 down / 40 7 up / 50 9 down / 60 9 up`.

## Commands that work
- `sh verify.sh` -> "verify: OK"; `cargo test` green.
- Headless: `cargo run --bin chip8-cli -- --frames 120 --screenshot /tmp/out.ppm roms/<n>-*.ch8` (5/6 auto test-suite; 7 blank by design — assert `sound_max=18 blank=true`).
- Gameplay: `cargo run --bin chip8-cli -- --frames 200 --screenshot /tmp/game.ppm --input keys.txt roms/br8kout.ch8` -> hash 0x0df7f0bc36d43136.
- TUI: `--tui --frames 20 roms/1-chip8-logo.ch8`; pipe Esc `printf '\x1b' | --tui --frames 200 roms/br8kout.ch8`; real pty `python3 scripts/pty_tui_check.py target/debug/chip8-cli roms/br8kout.ch8` -> PASS.
- Evidence/milestones: `sh scripts/evidence.sh` (min held 520, logo nonblank=520 hash=0xc5ca8a7e88b3f661, beep sound_max=18 blank=true); `sh scripts/check-milestones.sh` -> all PASS. Fresh clone: `sh scripts/generate-goldens.sh && sh verify.sh`.
- Red-check pattern: break the arm in a /tmp copy (never the repo), watch the test fail for the real reason, restore; repo stays clean.

## Conventions
- One focused change per increment; per-increment history goes in NOTES.md, not here.
- 0xANNN = LD I, nnn (NOT JP Vx+nnn); 0x0000 = end-of-test halt (`halted = true`), NOT SYS nnn — quirks ROM JP-s to zeroed memory below the 0x200 load region (0x0000 hits in the file are zero-padding).
- Quirks default off; per-ROM via `--quirks test-suite`, never hardcoded; shift arms default to CHIP-8 (vX = vY shifted; vF = out bit of vY); Bnnn (0xB000) with jump_with_offset -> pc = post-fetch pc + nnn.
- FX1A headless = no-op; FX0A headless = first pressed key or 0; FX29/FX33 pin exact BCD layout (memory[i..i+3]); FX55/FX65 quirk-increment I; FX07/15/18/1E/1F + tick_timers floor-at-zero; FX1E/FX1F wrapping add; skip-on-non-key (0x00A1) key check lives inside the arm body.
- TUI keypad (handle_tui_byte): 1-4->0-3, Q-W-E-R->4-7, A-S-D-F->8-11, Z-X-C-V->12-15 (lowercase too); R=7/S=9 paddle semantics (R clears keys[9], S clears keys[7]); hold-on-press; Esc -> true. stty raw only on unix pty (pipe stdin prints "stty: Inappropriate ioctl" noise, behavior unchanged).
- Tests assert the real step() path / CLI exit codes; pty/harness tests are added before the source change they pin (TDD) — a harness-only edit with no test change fails the gate.
- fnv_hash prints %016x (a %018x bug once made string compares fail — do not revert).

## Mistakes / dead ends
- Non-blank/pixel-count proves nothing — compare against golden hash; 7-beep blank frame is expected (assert sound_max).
- Pending VF-write-before-result fix (arms 0x4/0x7 in chip8-core/src/lib.rs): with X=F, v[0xF] is overwritten by the result (4-flags golden 0xb78c513fd659cd44 is a recording of a FAILING screen; pixel-compare vs reference flags.png still ~160px mismatch even after the fix). Do NOT re-record goldens 4/5 before the fix lands; after fixing, regenerate goldens, expect arith + goldens.rs + auto_test_suite to go red until re-recorded, then re-record and verify. Scratch zz_trace_tmp.rs/zz_mem_tmp.rs must not linger in the tree.
- evidence.sh is NOT wired into verify.sh — never edit verify.sh or add a build.rs/test hook to force it (deadlock / suppressed output); M5 residual leg left unchecked, recorded in PLAN.md; CI runs evidence.sh instead.
- TUI key hold is hold-on-press (no key-up) — paddle games need scripted --input for true hold; don't hack.
- check-milestones M4 pipe smoke is a fallback — pty harnesses are the real check.
- Plan wording can be stale — read the code first; never rip out working arms.
- Paddle control is R/S (keys[7]/keys[9]) — "A and D" wording is stale (A->8/D->10 in the standard layout).
- evidence.sh ratchet is gated on the hash match, not the count — never bypass the hash check.

## Current focus (PLAN.md)
- VF-flag-order fix pending (4-flags/5-quirks goldens stale, verify.sh red after fix until goldens re-recorded); M5 literal "runs from verify.sh" leg blocked (protected) — leave unchecked; M1-M4 green.
