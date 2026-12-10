# HINTS.md — investigator findings (do NOT treat as completed work)

## [check]

Increment: `[check]` scripts/check_milestones.sh: runs each M1–M7 headless command (workspace build, `--help`, IBM logo non-blank frame, corax+/flags pass text, Br8kout/Danm8ku frames) and prints PASS/FAIL per milestone; wire it into `verify.sh`.

### Root cause
`verify.sh` (repo root, lines 18–27) runs only `cargo check` / `cargo test` / `cargo clippy` and never invokes `scripts/check_milestones.sh` — the wiring goal is unmet (grep for `check_milestones` in `verify.sh` finds nothing; `./verify.sh` prints `verify: OK` having run zero milestone checks). Separately, the wiring is **parked by design**: `DIRECTION.md` line 2 says "verify.sh is off-limits to the loop". The standalone script itself is honest and working: `sh scripts/check_milestones.sh` → `PASS M1, PASS M2, FAIL M3, FAIL M4, FAIL M5, FAIL M6, FAIL M7`, exit 1. The failing milestones are NOT check-script bugs: M3/M5/M6 are blank frames because `chip8-core/src/lib.rs` `step()` still lacks rand (0xC000), logic (0x8000–0x8007/0x800E), memory/timers/key/sound opcodes (0xF0xx/0xE0xx), so corax+/flags/br8kout/danm8ku cannot draw (M2 passes because the IBM logo only needs 3xxx/6xxx/7xxx/A000/B000/Dxxx/00E0, which exist). M4 is FAIL by design (TUI not implemented — `main.rs` exits 2 on `--tui`). M7 is FAIL because `scripts/evidence.sh` does not exist.

### Exact edit (only once verify.sh is unparked)
Add between line 27 (end of clippy block) and line 29 (`echo "verify: OK"`) in `verify.sh`:

```diff
--- a/verify.sh
+++ b/verify.sh
@@
 if command -v cargo-clippy >/dev/null 2>&1 || cargo clippy --version >/dev/null 2>&1; then
     echo "verify: cargo clippy"
     cargo clippy --workspace --all-targets
 fi
+
+echo "verify: milestone checks"
+sh scripts/check_milestones.sh
 
 echo "verify: OK"
```

With `set -e` (line 5) and no `if` around it, a failing milestone aborts verify.sh non-zero with the PASS/FAIL lines visible — that is the intended honest behavior, not a bug. Do NOT wrap it in `if`, redirect its stdout, or `|| true` it.

### Verify command and expected output
- `sh scripts/check_milestones.sh` → `PASS M1`, `PASS M2`, `FAIL M3`, `FAIL M4`, `FAIL M5`, `FAIL M6`, `FAIL M7`; exit 1.
- `./verify.sh` after the edit → runs check/test/clippy, prints `verify: milestone checks` followed by the same PASS/FAIL lines, exits 1 (M3/M5/M6/M7 fail). It goes green only after the missing opcodes + TUI + evidence.sh land (M2 already passes).
- Do NOT expect `verify: OK` from this increment alone — M3/M4/M5/M6/M7 will fail by design (M2 already passes).

### Pitfalls / dead ends (from NOTES.md / openloop.log — do not repeat)
- **Do NOT edit verify.sh in the loop.** All seven attempts on this increment (NOTES.md + openloop.log) failed exactly on this: one attempt was rejected outright for modifying verify.sh (attempt 2); the others failed because the wiring goal was unmet while the park stood. The legitimate completion path is a **lead unpark of verify.sh** (DIRECTION.md line 2) — the honest loop-side action is to report the increment as blocked by the park, not to edit around it. Do not work around the park by editing other files (e.g. re-wiring `scripts/fresh-clone-build.sh` or CHECKS.md to claim "wired in").
- Do NOT weaken the check to make it green: no removing the `fail M4` line, no loosening `nonblank_ppm`, no marking the PLAN.md box done while M2/M3/M5/M6/M7 fail. The ratchet is: never lower a check.
- The M7 check in `scripts/check_milestones.sh` (lines 68–69) already runs evidence.sh (`sh scripts/evidence.sh >/dev/null 2>&1`) — do NOT "fix" it by checking file existence only (the earlier NOTES claim that it only tested existence is stale).
- `nonblank_ppm` relies on `od -A n -v -t x1` (the `-v` is required — without it, `od` collapses repeated zero lines to `*` and blank frames falsely PASS; the bug was caught and fixed). Do not regress it.
- Do not add evidence.sh or weaken/strengthen M2–M7 as a side effect of this increment — that is the M7/M2/M3/M5/M6 work, not the wiring.
- Do not commit `verify.sh` changes while the park stands; if unparked, the wiring edit is the only change.
- If you cannot unpark: stop with HINTS.md + a NOTES.md line saying "wiring blocked by DIRECTION.md park" — do not mark the PLAN box done.
