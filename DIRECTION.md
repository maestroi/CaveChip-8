**Focus:** Group 0 skeleton → Group 1 real core: `cargo build` succeeds and `chip8-cli --frames 20 --screenshot /tmp/ibm.ppm roms/2-ibm-logo.ch8` exits 0 with a non-blank IBM-logo frame (proves the opcode set works end to end).
**Parked:** TUI, evidence ratchet, conformance polish — nothing in Groups 2/3 until the core runs headless.
**Watch:** verify.sh fails by design today; the first failing headless check (IBM logo) is the canary.
