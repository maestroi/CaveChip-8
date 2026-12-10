# LESSONS.md — playbook (CHIP-8 emulator, cavechip-8)

## Where things live
- Root: Cargo.toml (workspace: chip8-core lib + chip8-cli bin); verify.sh (check/test/clippy only — parked, never edit); .github/workflows/ci.yml; .gitignore (target/ ignored); scripts/check_milestones.sh, scripts/fresh-clone-build.sh; roms/; NOTES.md/PLAN.md/CHECKS.md/DIRECTION.md.
- chip8-core/src/lib.rs: Chip8::new(rom, cfg) loads ROM at 0x200 (Empty/TooLarge); step() decodes big-endian opcodes (x=bits 8-11, y=bits 4-7); screen() -> &[u8; 64*32]; key_press/release/key_pressed; v()/pc()/i()/mem()/delay_timer()/sound_timer(); tick_timers(dt); Config { clip_display: bool (default false = wrap), load_store_incr: bool (default false) }; xorshift32 PRNG, deterministic seed from ROM bytes.
- chip8-cli/src/main.rs: parse_args (--tui/--frames N/--screenshot out.ppm/--input keys.txt/--help); headless loop (1 step/frame); write_ppm (P6, 3 bytes/pixel, header "P6 64 32\n255\n"); load_input ("frame key press|release", hex key); --tui and unknown flag exit 2; --help exits 0.
- Tests: chip8-core/tests/*.rs (skeleton, immediate_skip, logic, shift_sub_borrow, set_jump_display, rand_opcode, rand_get, subroutines_display, memory_timers, sound_timer, i_add, key_skip); chip8-cli/tests/*.rs (help.rs, headless.rs, workflow.rs).

## Commands that work
- ./verify.sh -> "verify: OK" (cargo check/test/clippy; NOT milestone checks).
- cargo test --workspace; cargo test -p chip8-core --test <name>; cargo fmt --all -- --check.
- sh scripts/check_milestones.sh -> PASS M1/M2, FAIL M3-M7 (exit 1); M7 checks scripts/evidence.sh exists AND runs (exit 0), not just existence.
- ./target/debug/chip8-cli --frames 20 --screenshot /tmp/out.ppm roms/2-ibm-logo.ch8 -> exit 0, 6157-byte PPM.
- scripts/fresh-clone-build.sh -> "fresh-clone-build: OK" (clones to temp dir, build+test; exit 101 on a deliberately broken commit).

## Conventions / gotchas
- TDD red-before-impl: a test must fail pre-impl (real wrong-value assertion, not a compile error); verify red via a temp clone at the parent commit + new test file.
- Match opcodes with `o & 0xF000 == 0xXXXX`, never a literal `0x1200` pattern (only matches the exact opcode — caused the call bug).
- Register X is bits 8-11 (0xF255 stores V0..V2; 0xE4A1 = key in V4). imm is 8-bit in the low byte; 12-bit immediates are 0x0FFF.
- Skip semantics: pc = addr+2 (addr = pc+2, +4 total). 0x7xxx uses wrapping_add; 0xC000 imm is an 8-bit mask (truncated to u8).
- Quirks: 0x8000 leaves VF untouched; 0x8001/2/3 reset VF; 0x8004/5 wrap; 0x8007 VX=VY-VX, VF=no-borrow (differs from 0x8005's VX-VY); 0x8006/800E shift VF=out bit.
- 0xDxxx: XOR into screen; wrap default (px%64/py%32), clip via Config::clip_display; sprite read at I; I+row can exceed 4095 (panic risk, untested edge).
- 0xF055/0xF065: default no increment; load_store_incr enables I+=X+1 (both arms). 0xF01E = i += V[x] (get-key 0xF00A is NOT implemented). 0x00EE with empty stack = no-op; 0x1200 pushes return addr (sp<16).
- PPM: 3 bytes/pixel; header + 6144 pixel bytes = 6157 bytes (1-byte/pixel was a real bug caught by QA).
- rand: xorshift32, deterministic seed from ROM bytes — same ROM always yields the same sequence (fine headless, not a security RNG).
- Skeleton clear test is weak (screen starts zeroed; does not distinguish a no-op clear) — clear path verified by code inspection.

## Mistakes / dead ends
- Do NOT edit verify.sh — DIRECTION.md parks it (wiring blocked; 7 attempts failed on this). Never re-wire via other files (fresh-clone-build.sh, CHECKS.md). Honest action: report blocked; leave the PLAN box unchecked.
- check_milestones.sh nonblank_ppm needs `od -A n -v -t x1` (-v required — without it od collapses repeated zero lines to `*` and blank frames falsely PASS). Do not regress it.
- Weak checks to distrust: milestone script (exit 0 + non-blank, no reference compare), skeleton clear test, workflow.rs needle check (substring-checks 4 needles, not YAML validity).
- .gitignore excludes target/; never commit build output.
