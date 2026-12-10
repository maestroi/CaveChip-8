**Focus:** Strengthen the M4 pty keyboard check (16-key layout over a real pty), then re-verify all green. Command: `python3 scripts/pty_tui_check.py target/debug/chip8-cli roms/br8kout.ch8` exit 0 + `sh scripts/check-milestones.sh` exit 0.
**Parked:** M5 'runs from verify.sh' — verify.sh is protected; do NOT edit it; CI runs evidence.sh instead. Never edit verify.sh.
**Watch:** No recurring failure pattern — all 7 ROM goldens, M3/M4 pty, evidence.sh min held at 520, verify.sh OK. The only weak check left is the 16-key layout over pty (unit-tested only); everything else exact-hash.
