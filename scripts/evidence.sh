#!/bin/sh
# evidence.sh — headless frame capture + ratchet check (M6).
# Runs the headless CLI, saves frame.ppm + evidence.txt under
# $(git rev-parse --git-dir)/openloop-evidence/, and fails when the
# frame is worse than evidence.min (ratchet only rises).
set -e
cd "$(dirname "$0")/.."

GITDIR=$(git rev-parse --git-dir)
EVDIR="$GITDIR/openloop-evidence"
FRAME="$EVDIR/frame.ppm"
EVTXT="$EVDIR/evidence.txt"
MIN=evidence.min
ROM=roms/2-ibm-logo.ch8
FRAMES=120

mkdir -p "$EVDIR"

cargo build --workspace

target/debug/chip8-cli --frames "$FRAMES" --screenshot "$FRAME" "$ROM"

METRIC=$(python3 - "$FRAME" <<'PY'
import sys
data = open(sys.argv[1], 'rb').read()
parts = data.split(b'\n', 3)
# parts: [b'P6', b'64 32', b'255', <pixel data>]
w, h = map(int, parts[1].split())
pix = parts[3]
lit = 0
for i in range(0, len(pix) - 2, 3):
    if pix[i] or pix[i+1] or pix[i+2]:
        lit += 1
print(lit)
PY
)

OLD=$(cat "$MIN" 2>/dev/null || echo 0)

cat > "$EVTXT" <<TXT
check: evidence ratchet (M6)
rom: $ROM
frames: $FRAMES
frame: $FRAME
lit_pixels: $METRIC
evidence.min: $OLD
verdict: $( [ "$METRIC" -ge "$OLD" ] && echo PASS || echo FAIL)
TXT

if [ "$METRIC" -lt "$OLD" ]; then
    echo "evidence.sh: FAIL - lit pixels $METRIC < evidence.min $OLD ($ROM, ${FRAMES} frames)" >&2
    exit 1
fi

if [ "$METRIC" -gt "$OLD" ]; then
    echo "$METRIC" > "$MIN"
    echo "evidence.sh: ratchet rose $OLD -> $METRIC"
fi

echo "evidence.sh: PASS (lit_pixels=$METRIC, evidence.min=$(cat $MIN))"
