#!/bin/sh
# check_milestones.sh — headless milestone checks for the CHIP-8 emulator.
# Prints one PASS <M> / FAIL <M> line per milestone; exits 0 only if all pass.
# M4 (TUI) is not checkable headless; it reports FAIL until the TUI exists.
set -u
cd "$(dirname "$0")/.."

BIN=target/debug/chip8-cli
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

fails=0
pass() { echo "PASS $1"; }
fail() { echo "FAIL $1"; fails=$((fails + 1)); }

nonblank_ppm() {
    # $1 = ppm file; pass if file exists and its pixel block has a nonzero byte
    [ -f "$1" ] || return 1
    [ "$(tail -n +3 "$1" | wc -c)" -eq 6144 ] || return 1
    tail -n +3 "$1" | od -A n -v -t x1 | tr -d ' \n' | tr -d '0' | grep -q .
}

# M1: workspace builds and chip8-cli --help exits 0
if cargo build --workspace >/dev/null 2>&1 && "$BIN" --help >/dev/null 2>&1; then
    pass M1
else
    fail M1
fi

# M2: IBM logo frame non-blank
if "$BIN" --frames 20 --screenshot "$WORK/ibm.ppm" roms/2-ibm-logo.ch8 >/dev/null 2>&1 \
   && nonblank_ppm "$WORK/ibm.ppm"; then
    pass M2
else
    fail M2
fi

# M3: corax+/flags headless runs exit 0 + non-blank
ok=1
for rom in 3-corax+ 4-flags; do
    if ! "$BIN" --frames 20 --screenshot "$WORK/$rom.ppm" "roms/$rom.ch8" >/dev/null 2>&1 \
       || ! nonblank_ppm "$WORK/$rom.ppm"; then
        ok=0
        break
    fi
done
if [ "$ok" -eq 1 ]; then pass M3; else fail M3; fi

# M4: TUI — not implemented yet (headless check impossible)
fail M4

# M5: Br8kout headless run exit 0 + non-blank
if "$BIN" --frames 20 --screenshot "$WORK/br8kout.ppm" roms/br8kout.ch8 >/dev/null 2>&1 \
   && nonblank_ppm "$WORK/br8kout.ppm"; then
    pass M5
else
    fail M5
fi

# M6: Danm8ku headless run exit 0 + non-blank
if "$BIN" --frames 20 --screenshot "$WORK/danm8ku.ppm" roms/danm8ku.ch8 >/dev/null 2>&1 \
   && nonblank_ppm "$WORK/danm8ku.ppm"; then
    pass M6
else
    fail M6
fi

# M7: evidence.sh exists and runs (exit 0)
if [ -f scripts/evidence.sh ] && sh scripts/evidence.sh >/dev/null 2>&1; then
    pass M7
else
    fail M7
fi

exit $((fails > 0))
