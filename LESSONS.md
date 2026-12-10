# LESSONS.md — cavechip-8 playbook (history lives in NOTES.md; verify with ./verify.sh)

## Where things live
- Workspace Cargo.toml: chip8-core (lib) + chip8-cli (bin), std-only, no external crates. `verify.sh` = fmt + clippy(-D warnings) + build + test → "verify: OK". verify.sh is PROTECTED — never edit it (session aborts); no hook can wire evidence.sh in.
- chip8-core/src/lib.rs: `Quirks` { shift_reset_vf, shift_v_x_only, vf_reset_on_logic, load_store_increment, jump_with_offset, wrap_clip }; Default = all-off + wrap_clip=true (clip); `Quirks::test_suite()` = all-off + wrap_clip=false (wrap). `Cpu`: memory[4096]@0x200, v[16], i, pc, stack[16]/sp, delay/sound, screen[2048], keys[16], halted. `step()` dispatches on op & 0xF000; unhandled arms = `unimplemented!()` (never silent no-op). Other methods: run_frame, tick_timers (floor 0), draw (clip default; wrap via %64/32 when wrap_clip=false), render_half_blocks(), handle_tui_byte(), load_rom(), non_blank().
- chip8-cli/src/main.rs: args `--tui [--frames N] [--screenshot out.ppm] [--quirks test-suite] [--input keys.txt] <rom>`; headless needs frames+screenshot+rom; prints `sound_max=N blank=true|false`; blank frame still exits 0. Auto test-suite quirks + memory[0x1FF]=1 when rom stem starts with 5-quirks/6-keypad and --quirks absent (explicit flag wins; unknown quirks exit 2). --input lines `<frame> <key> <down|up>` (key digit 0-f or 1234QWERASDFZXCV; bad line exit 2). TUI: `stty raw -echo` / `stty sane` via std::process (unix pty; pipe stdin prints "stty: Inappropriate ioctl" noise, behavior unchanged), ~16ms/frame, ~500 instr/frame.
- scripts/evidence.sh: logo+beep headless → git-dir/openloop-evidence/{frame.ppm,beep.ppm,evidence.txt}; asserts logo FNV-1a == 0xc5ca8a7e88b3f661 BEFORE the evidence.min ratchet (raise only; min=520); beep sanity (sound_max=18 + blank). NOT wired into verify.sh — CI runs it (.github/workflows/ci.yml Evidence step).
- scripts/check-milestones.sh: M1 build; M2 ROMs 1-6 exact FNV-1a vs git-ignored goldens (3-6 test-suite; roms 4/5 still exact-hash here — stale after the VF fix, will need the same ratchet), 7 blank+sound_max=18; M3 exact gameplay hash 0x0df7f0bc36d43136 (tests use the 13px wall floor); M4 real-pty harnesses then pipe-Esc smoke (skipped on pty failure).
- scripts/generate-goldens.sh: regenerate git-ignored roms/*-golden.ppm from committed ROMs (needed after fresh clone; never commit goldens).
- scripts/ref_compare.py: pixel-mismatch vs .git/openloop-ref/{flags,quirks,corax+}.png (block-downsample 12x12→64x32, yellow mask >200). Used by goldens.rs golden_4/golden_5 (<=172/<=488) + auto_test_suite.rs 5-quirks (<=488).
- scripts/pty_tui_check.py / pty_esc_check.py / pty_full_layout_check.py: python3 pty.fork harnesses — 32 layout keys (16 + lowercase), R/S paddle 30-35→6-11, Esc exit 0 <1s (exit code asserted).
- Tests: chip8-core/tests/ (logo, arith, jump, load_store, skip_key, f000_arms, halt, draw, timer_ops, stack_keypad, quirks, tui_keys, tui_keys_full, tui, beep, goldens, br8kout_title/gameplay, danm8ku, unimplemented_arms) + chip8-cli/tests/ (blank_frame, input, quirks, tui, tui_pty, tui_keys_pty, tui_esc_pty, tui_full_layout_pty, auto_test_suite, beep, logo_hash, tui_input).
- Golden FNV-1a: 1 0xc5ca8a7e88b3f661, 2 0xa48d06336f5310e5, 3 0x1f239a36809cff0a, 6 0x08681fb9fa8be425; danm8ku 0x1b1d9864d950c6e5; 4-flags/5-quirks are ratchets (<=172/<=488), not exact hashes. br8kout title/gameplay are wall ratchets (floor 13px, differs-from-title), not exact hashes. roms/*.ppm goldens git-ignored — never commit. keys.txt: `5 7 down / 40 7 up / 50 9 down / 60 9 up`.

## Commands that work
- `sh verify.sh` → "verify: OK"; `cargo test` green. Fresh clone: `sh scripts/generate-goldens.sh && sh verify.sh`.
- Headless: `cargo run --bin chip8-cli -- --frames 120 --screenshot /tmp/out.ppm roms/<n>-*.ch8` (5/6 auto test-suite; 7 blank by design — assert sound_max=18 blank=true).
- Gameplay: `cargo run --bin chip8-cli -- --frames 200 --screenshot /tmp/game.ppm --input keys.txt roms/br8kout.ch8` (non-blank, differs from title; wall floor 13px).
- TUI: `--tui --frames 20 roms/1-chip8-logo.ch8`; pipe Esc `printf '\x1b' | --tui --frames 200 roms/br8kout.ch8`; real pty `python3 scripts/pty_tui_check.py target/debug/chip8-cli roms/br8kout.ch8` → PASS.
- Evidence/milestones: `sh scripts/evidence.sh` (hash gate + min held 520, beep sound_max=18 blank=true); `sh scripts/check-milestones.sh` → all PASS.
- Red-check pattern: break the arm in a /tmp copy (never the repo), watch the test fail for the real reason, restore; repo stays clean.

## Conventions
- One focused change per increment; per-increment history goes in NOTES.md, not here.
- 0xANNN = LD I, nnn (NOT JP Vx+nnn); 0x0000 = end-of-test halt (`halted = true`), NOT SYS nnn — quirks ROM JP-s to zeroed memory below the 0x200 load region (0x0000 hits in the file are zero-padding).
- Quirks default off; per-ROM via `--quirks test-suite`, never hardcoded; shift arms default to CHIP-8 (vX = vY shifted; vF = out bit of vY); Bnnn (0xB000) with jump_with_offset → pc = post-fetch pc + nnn.
- FX1A headless = no-op; FX0A headless = first pressed key or 0; FX29/FX33 pin exact BCD layout (memory[i..i+3]); FX55/FX65 quirk-increment I; FX07/15/18/1E/1F + tick_timers floor-at-zero; FX1E/FX1F wrapping add; skip-on-non-key (0x00A1) key check lives inside the arm body.
- TUI keypad (handle_tui_byte): 1-4→0-3, Q-W-E-R→4-7, A-S-D-F→8-11, Z-X-C-V→12-15 (lowercase too); R=7/S=9 paddle semantics (R clears keys[9], S clears keys[7]); hold-on-press; Esc → true. stty raw only on unix pty.
- Tests assert the real step() path / CLI exit codes; pty/harness tests are added before the source change they pin (TDD) — a harness-only edit with no test change fails the gate.
- fnv_hash prints %016x (a %018x bug once made string compares fail — do not revert).

## Mistakes / dead ends
- Non-blank/pixel-count proves nothing — compare against golden hash (exact for good ROMs; ref-compare ratchet for weak ones); 7-beep blank frame is expected (assert sound_max).
- VF-write-before-result bug (arms 0x4/0x5/0x7 in chip8-core/src/lib.rs, still present): with X=F, v[0xF] is overwritten by the result. Fix = write VF AFTER the result (0x4: flag from sum, write after v[x]; 0x5/0x7: capture borrow first). Pending: chip8-core/tests/vf_flag_order.rs (4 tests, X=F) red-first, then fix, then lower the flags ratchet (flags.png <= 172px today; measured 160px post-fix in a stopped session — do not trust that number until the fix lands). Do NOT re-record roms/*.ppm goldens for 4/5; exact-hash asserts there stay replaced by ratchets until the screen matches the reference. Scratch zz_trace_tmp.rs/zz_mem_tmp.rs must not linger (deleted; keep it that way).
- goldens.rs golden_4/golden_5 + auto_test_suite.rs 5-quirks use pixel-mismatch ratchets vs reference PNGs (flags <=172, quirks <=488), not exact hashes — they record FAILING screens; may not grow; re-record exact hashes ONLY after the screen matches the reference (4-flags HAPPY/CARRY/OTHER labels, no ✗; 5-quirks all-pass at 180f).
- br8kout title/gameplay wall ratchets (floor 13px) are weak — 13/2048 px, no full brick wall (GOAL.md). Wall-fix increment pending (ratchets replaced the exact asserts); re-record only after the wall renders.
- evidence.sh is NOT wired into verify.sh — never edit verify.sh or add a build.rs/test hook to force it (build.rs deadlocks on the target-dir lock; tests' stdout is suppressed; precomputed evidence is fake); M5 literal "runs from verify.sh" leg left unchecked, recorded in PLAN.md; CI runs evidence.sh instead.
- TUI key hold is hold-on-press (no key-up) — paddle games need scripted --input for true hold; don't hack.
- check-milestones M4 pipe smoke is a fallback — pty harnesses are the real check.
- Plan wording can be stale — read the code first; never rip out working arms.
- Paddle control is R/S (keys[7]/keys[9]) — "A and D" wording is stale (standard layout has A->8/D->10).
- evidence.sh ratchet is gated on the hash match, not the count — never bypass the hash check.
- 5/6 default-mode: CLI auto-applies test-suite quirks (stem 5-quirks/6-keypad) — explicit --quirks wins; 6-keypad exact-hash unchanged, 5-quirks ratchet <=488.
- Do NOT re-record a golden from self-recorded post-fix output without an outside reference comparison, and never loosen a ratchet — both are rejected (danm8ku/5-quirks 488→492 rejected).

## Current focus (PLAN.md)
- Pending: VF-flag-order fix (0x4/0x5/0x7, X=F) + vf_flag_order.rs test + lower flags ratchet; br8kout wall-fix + re-record; 4-flags/5-quirks re-records only after screens match references; M5 literal "runs from verify.sh" leg blocked (protected) — leave unchecked; M1-M4 green.
