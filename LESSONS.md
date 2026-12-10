# LESSONS.md — cavechip-8 playbook (history in NOTES.md; verify with ./verify.sh)

## Where things live
- Workspace (Cargo.toml): chip8-core (lib) + chip8-cli (bin), std-only, no external crates. `verify.sh` = fmt + clippy(-D warnings) + build + test -> "verify: OK". verify.sh is PROTECTED — never edit it (session aborts).
- chip8-core/src/lib.rs: `Quirks` { shift_reset_vf, shift_v_x_only, vf_reset_on_logic, load_store_increment, jump_with_offset, wrap_clip }; Default = all-off + wrap_clip=true (clip); `Quirks::test_suite()` = all-off + wrap_clip=false (wrap). `Cpu`: memory[4096]@0x200, v[16], i, pc, stack/sp, delay/sound, screen[2048], keys[16], halted. `step()` dispatches on op & 0xF000; unhandled arms = `unimplemented!()`. Also: run_frame, tick_timers (floor 0), draw (clip default; wrap via %64/32 when off), render_half_blocks, handle_tui_byte, load_rom, non_blank.
- chip8-cli/src/main.rs: args `--tui [--frames N] [--screenshot out.ppm] [--quirks test-suite] [--input keys.txt] <rom>`; headless needs frames+screenshot+rom; prints `sound_max=N blank=true|false`; blank frame still exits 0. Auto test-suite quirks + memory[0x1FF]=1 when rom stem starts with 5-quirks/6-keypad (explicit --quirks wins; unknown exit 2). --input lines `<frame> <key> <down|up>` (key 0-f or 1234QWERASDFZXCV; bad line exit 2). TUI: stty raw/sane (unix pty only; pipe stdin prints stty noise, behavior unchanged), ~16ms/frame.
- scripts/evidence.sh: logo+beep headless -> git-dir/openloop-evidence/{frame.ppm,beep.ppm,evidence.txt}; exact FNV-1a hash gate (0xc5ca8a7e88b3f661) BEFORE the evidence.min ratchet (raise only; min=520); beep sound_max=18 + blank. NOT wired into verify.sh (protected); CI runs it (.github/workflows/ci.yml lines 30-31).
- scripts/check-milestones.sh: M1 build; M2 roms 1-6 exact FNV-1a vs git-ignored goldens (3-6 --quirks test-suite; roms 4/5 exact hashes STALE pre-VF-fix — tests use ratchets), rom 7 blank+sound_max=18; M3 gameplay exact hash 0x0df7f0bc36d43136 (STALE — tests use 13px wall floor); M4 real-pty harnesses then pipe-Esc smoke (skip on pty failure).
- scripts/ref_compare.py: block-downsample 12x12->64x32, yellow mask (r,g>200, mean>0.5), pixel-mismatch vs .git/openloop-ref/{flags,quirks}.png. Used by goldens.rs golden_4/5 (<=172/<=492) + auto_test_suite.rs 5-quirks (<=492).
- scripts/generate-goldens.sh: regenerate git-ignored roms/*-golden.ppm from committed ROMs (fresh clone only; never commit goldens).
- scripts/pty_tui_check.py / pty_esc_check.py / pty_full_layout_check.py: python3 pty.fork harnesses — 32 layout keys + lowercase, R/S paddle 30-35->6-11, Esc exit 0 <1s (exit code asserted). 1s paddle deadline (flaky under load; do not loosen).
- Tests: chip8-core/tests/ (logo, arith, jump, load_store, skip_key, f000_arms, halt, draw, timer_ops, stack_keypad, quirks, tui_keys, tui_keys_full, tui, beep, goldens, br8kout_title/gameplay, danm8ku, vf_flag_order, unimplemented_arms); chip8-cli/tests/ (blank_frame, input, quirks, tui, tui_pty, tui_keys_pty, tui_esc_pty, tui_full_layout_pty, auto_test_suite, beep, logo_hash, tui_input).
- Golden FNV-1a (exact, verified vs tests): 1 0xc5ca8a7e88b3f661, 2 0xa48d06336f5310e5, 3 0x1f239a36809cff0a, 6 0x08681fb9fa8be425; danm8ku 0xce9330caa57637b5 (post-VF-fix; no reference image). 4/5 = ratchets (<=172/<=492). br8kout title/gameplay = wall ratchets (floor 13px, differs-from-title). roms/*.ppm goldens git-ignored — never commit. keys.txt: `5 7 down / 40 7 up / 50 9 down / 60 9 up`.

## Commands that work
- `sh verify.sh` -> "verify: OK"; `cargo test` green. Fresh clone: `sh scripts/generate-goldens.sh && sh verify.sh`.
- Headless: `cargo run --bin chip8-cli -- --frames 120 --screenshot /tmp/out.ppm roms/<n>-*.ch8` (5/6 auto test-suite; 7 blank by design — assert sound_max=18 blank=true).
- Gameplay: `cargo run --bin chip8-cli -- --frames 200 --screenshot /tmp/game.ppm --input keys.txt roms/br8kout.ch8` (non-blank, differs from title; wall floor 13px).
- TUI: `--tui --frames 20 roms/1-chip8-logo.ch8`; pipe Esc `printf '\x1b' | --tui --frames 200 roms/br8kout.ch8`; real pty `python3 scripts/pty_tui_check.py target/debug/chip8-cli roms/br8kout.ch8` -> PASS.
- Evidence/milestones: `sh scripts/evidence.sh` (hash gate + min held 520, beep sound_max=18 blank=true); `sh scripts/check-milestones.sh` -> per-milestone PASS/FAIL (M4 pipe smoke is a fallback; 4/5/M3 exact-hash legs stale — trust the ratchet tests).
- Red-check pattern: break the arm in a /tmp copy (never the repo), watch the test fail for the real reason, restore; repo stays clean.

## Conventions
- One focused change per increment; per-increment history goes in NOTES.md, not here.
- 0xANNN = LD I, nnn (NOT JP Vx+nnn); 0x0000 = end-of-test halt (`halted = true`), NOT SYS nnn — quirks ROM JP-s to zeroed memory below the 0x200 load region.
- Quirks default off; per-ROM via `--quirks test-suite`, never hardcoded; shift arms default to CHIP-8 (vX = vY shifted; vF = out bit of vY); Bnnn (0xB000) with jump_with_offset -> pc = post-fetch pc + nnn.
- FX1A headless = no-op; FX0A headless = first pressed key or 0; FX29/FX33 pin exact BCD layout (memory[i..i+3]); FX55/FX65 quirk-increment I; FX07/15/18/1E/1F + tick_timers floor-at-zero; FX1E/FX1F wrapping add; skip-on-non-key (0x00A1) key check lives inside the arm body.
- VF-write-before-result (arms 0x4/0x5/0x7, X=F) fixed: capture the flag, write v[x] first, then VF. Pinned by chip8-core/tests/vf_flag_order.rs (4 tests). Do NOT re-record roms/*.ppm goldens for 4/5; exact-hash asserts stay ratchets until the screen matches the reference.
- TUI keypad (handle_tui_byte, chip8-core): 1-4->0-3, Q-W-E-R->4-7, A-S-D-F->8-11, Z-X-C-V->12-15 (lowercase too); hold-on-press; Esc -> true; R(7)/S(9) paddle, R clears keys[9], S clears keys[7].
- Tests assert the real step() path / CLI exit codes; pty/harness tests are added before the source change they pin (TDD) — a harness-only edit with no test change fails the gate.
- fnv_hash prints %016x (a %018x bug once made string compares fail — do not revert).

## Mistakes / dead ends
- Non-blank/pixel-count proves nothing — compare against golden hash (exact for good ROMs; ref-compare ratchet for weak ones); 7-beep blank frame is expected (assert sound_max).
- 4/5 exact-hash asserts in scripts/check-milestones.sh are stale pre-VF-fix — do NOT trust them; tests use ratchets. Never re-record a golden from self-recorded post-fix output without an outside reference comparison.
- goldens.rs golden_4/golden_5 + auto_test_suite.rs 5-quirks use pixel-mismatch ratchets vs reference PNGs (may not grow) — re-record exact hashes ONLY after the screen matches the reference (4-flags: HAPPY/CARRY/OTHER labels, no ✗; 5-quirks: all-pass at 180f).
- br8kout title/gameplay wall ratchets (floor 13px) are stale — measured 295/2048 after VF fix; raise to 295 only when the wall is confirmed (title/gameplay exact hashes pending; no reference image exists).
- evidence.sh is NOT wired into verify.sh — never edit verify.sh or add a build.rs/test hook to force it (build.rs deadlocks on the target-dir lock; tests' stdout is suppressed; precomputed evidence is fake); M5 literal "runs from verify.sh" leg left unchecked, recorded in PLAN.md; CI runs evidence.sh instead.
- TUI key hold is hold-on-press (no key-up) — paddle games need scripted --input for true hold; don't hack.
- pty harnesses are flaky under parallel load (1s paddle-move deadline vs ~0.77s typical) — PLAN.md pending: generous deadline or retry; keep PASS-line format; do NOT loosen the paddle-column asserts (a reviewer rejected that).
- Plan wording can be stale — read the code first; never rip out working arms.
- Paddle control is R/S (keys[7]/keys[9]) — "A and D" wording is stale (standard layout: A->8/D->10).
- evidence.sh ratchet is gated on the hash match, not the count — never bypass the hash check.
- 5/6 default-mode: CLI auto-applies test-suite quirks (stem 5-quirks/6-keypad) — explicit --quirks wins; 6-keypad exact-hash unchanged, 5-quirks ratchet <=492.
- pty harness asserts Esc exit 0 — harness can pass on a panic otherwise; keep the exit-code assert.
- DANM8KU: re-recorded post-VF-fix (no reference image exists); 4/5/br8kout re-records are forbidden without reference comparison.
- 4-flags result-screen root cause (in flight, not fixed): result rows drawn by CALL 0x276 (hardcoded I=0x565, `DRAW V13 V14 4; V13+=4`) + CALL 0x280/0x290; col1 shows 4 glyphs (x=0,4,8,12) instead of 5 — missing x=16; col3 rows draw via leading-nonzero v[1..12] loop. Do NOT re-record goldens; only lower the flags ratchet (measured 160px, ratchet <=172).

## Current state / stale legs (verify against the tree, not this)
- 4-flags mismatch 160px (measured) vs flags.png but ratchet still <=172 — lowering pending (do NOT re-record the golden).
- check-milestones rom 4/5 + M3 exact-hash legs still stale (scripts/check-milestones.sh untouched); tests use ratchets. Do not trust those PASS/FAIL lines.
- M5 "runs from verify.sh" leg blocked (protected verify.sh); evidence.sh runs in CI only.
- br8kout wall floor 13px (not 295); 4-flags/5-quirks re-records only after screens match references; pty deadline robustness pending.
