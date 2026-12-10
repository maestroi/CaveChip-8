# LESSONS.md — playbook (CHIP-8 emulator, cavechip-8)

## Where things live
- Root: Cargo.toml (workspace: chip8-core lib + chip8-cli bin, resolver 2, release lto=true); verify.sh; .github/workflows/ci.yml; .gitignore (target/ ignored); scripts/{check_milestones.sh,fresh-clone-build.sh}; roms/ (Timendus 1-7 GPL-3.0; Br8kout/Danm8ku CC0).
- chip8-core/src/lib.rs: Chip8::new(rom, cfg) loads ROM at 0x200 (Empty/TooLarge errors); step() decodes big-endian opcodes (x=(op>>8)&0xF, y=(op>>4)&0xF); screen() -> &[u8; 64*32]; key_press/release/key_pressed; v()/pc() getters; Config { clip_display: bool } (default false = wrap); xorshift32 PRNG, deterministic seed from ROM bytes (nonzero|1).
- chip8-cli/src/main.rs: parse_args (--tui/--frames N/--screenshot out.ppm/--input keys.txt/--help); headless loop (1 step/frame); write_ppm (P6, 3 bytes/pixel, header "P6 64 32\n255\n"); load_input ("frame key press|release", hex key); --tui and unknown flag exit 2; --help exits 0.
- Tests: chip8-core/tests/*.rs (skeleton, immediate_skip, logic, shift_sub_borrow, set_jump_display, rand_opcode, subroutines_display); chip8-cli/tests/*.rs (help.rs, headless.rs, workflow.rs).

## Commands that work
- ./verify.sh -> "verify: OK" (cargo check/test/clippy)
- cargo test --workspace; cargo test -p chip8-core --test <name>
- sh scripts/check_milestones.sh -> PASS M1/M2/M3, FAIL M4/M5/M6/M7 (exit 1)
- ./target/debug/chip8-cli --frames 20 --screenshot /tmp/out.ppm roms/2-ibm-logo.ch8 -> exit 0, 6157-byte PPM
- scripts/fresh-clone-build.sh -> "fresh-clone-build: OK" (41 tests; exit 101 on a broken commit)

## Conventions / gotchas
- Red-before-impl: a test that passes on pre-change code is not red; it must fail for a real reason (wrong value, not a compile error). Verify red via a temp clone at the parent commit + new test file.
- Match opcodes with `o & 0xF000 == 0xXXXX`, never a literal `0x1200` pattern (only matches the exact opcode — caused the call bug).
- Skip semantics: PC jumps past the next instruction (+4 total). 0x7xxx uses wrapping_add. 0xC000 imm is an 8-bit mask (truncated to u8).
- 0x8007: VX=VY-VX, VF=no-borrow (quirk, differs from 0x8005's VX-VY). 0x8000 leaves VF untouched; 0x8001/2/3 reset VF; 0x8004/5/6/E wrap.
- 0xDxxx: XOR pixels into screen; wrap default (px%64/py%32), clip via Config::clip_display; sprite read at I; I+row can exceed 4095 and panic (untested edge, not claimed).
- rand: xorshift32, deterministic seed from ROM bytes — same ROM always yields the same sequence (fine headless, not a security RNG).
- PPM: 3 bytes/pixel; header + 6144 pixel bytes = 6157 bytes (1-byte/pixel was a real bug caught by QA).
- Skeleton clear test is weak (screen starts zeroed; does not distinguish a no-op clear) — clear path verified by code inspection.
- 0x00EE with empty stack is a no-op; 0x1200 pushes return addr (sp<16).

## Mistakes / dead ends
- Do NOT edit verify.sh — DIRECTION.md parks it (verify.sh wiring blocked). Never work around the park by re-wiring via other files (fresh-clone-build.sh, CHECKS.md). Honest action: report blocked; leave the PLAN box unchecked.
- check_milestones.sh nonblank_ppm needs `od -A n -v -t x1` (-v required — without it od collapses repeated zero lines to `*` and blank frames falsely PASS). Do not regress it.
- check_milestones.sh M7 check runs evidence.sh (exit 0 required), not existence — do not "fix" it to existence-only.
- workflow.rs test only substring-checks 4 needles (fmt/clippy/test/build) — weak, not YAML validation.
- check_milestones.sh is standalone, NOT wired into verify.sh; do not claim otherwise.
- Weak checks to distrust: milestone script (exit 0 + non-blank, no reference compare), skeleton clear test, workflow.rs needle check.
- .gitignore excludes target/; never commit build output, binaries, or downloaded tools.
