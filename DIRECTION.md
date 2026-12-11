**Focus:** wire the stubbed `chip8-core`/`chip8-cli` into a runnable emulator so `cargo run -- --headless --frames 60 --screenshot /tmp/s.ppm roms/br8kout.ch8` writes a non-blank PPM and exits 0 (M2/M5). Nothing runs yet — main.rs is a sentinel and no PPM is produced.
**Parked:** CI/release (devops), the M1/M3/M4/M6 milestones and all polish/ux passes — they depend on the emulator existing. Do not start TUI work before the headless path runs.
**Watch:** the repo is a bootstrap stub (stub main, sentinel core): the single top increment is the whole game. Do not add ux/polish items ahead of the emulator; do not re-record golden screenshots or mark milestones done until the headless checks genuinely pass.

**Rulings:**
- Headless exit 0 without a written PPM is NOT a pass: M2/M4/M5/M6 checks require a non-blank PPM and must be judged by the file, not the exit code.
- PLAN.md duplicates were merged: the wiring increment (top, exact file + command) replaces the old skeleton line; devops/check items kept after it.
- verify.sh is a weak build gate only — it proves the stub builds, not the product; CHECKS.md lists only it and labels it weak.
