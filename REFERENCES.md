# REFERENCES.md — CHIP-8 emulator

- https://raw.githubusercontent.com/Timendus/chip8-test-suite/main/README.md — Timendus CHIP-8 test suite docs (pass screens, quirks, expected behaviour per test ROM; the ROMs in roms/ are this suite)
- https://chip8.gulrak.net/data/opcode-table.json — Gulrak's raw opcode/quirks table as JSON (opcode semantics for F0xx/E0xx/5xxx, e.g. Fx0A get key, Fx15 delay timer, Fx01/Fx03/Fx07/Fx18/Fx1B/Fx1E/Fx29/Fx30/Fx33/Fx3A/Fx4F/Fx55/Fx65/Fx75/Fx85/FxE3/FxE7/FxF8/FxFB) — the most useful opcode reference
- https://chip8.gulrak.net/ — Gulrak's CHIP-8 opcode/quirks table (human-readable index)
- https://tobiasvl.github.io/blog/write-a-chip-8-emulator/ — Tobias Langhoff's guide to making a CHIP-8 emulator (instruction-by-instruction spec, ambiguity notes)
- https://github.com/Timendus/chip8-test-suite — source repo of the test ROMs in roms/ (bin/ holds the .ch8 files; GPL-3.0)
- https://timendus.github.io/chip8-test-suite/2-ibm-logo.html — IBM logo pass-screen reference (eye compare target)
