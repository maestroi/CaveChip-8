#!/bin/sh
# Evidence: run logo + beep ROMs headless, write frame.ppm + evidence.txt to
# git-dir/openloop-evidence/, ratchet evidence.min (raise, never lower).
set -eu

cd "$(dirname "$0")/.."

EVDIR="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EVDIR"

TMP="$(mktemp -d /tmp/ev.XXXXXX)"
trap 'rm -rf "$TMP"' EXIT

logo_out="$TMP/logo.ppm"
beep_out="$TMP/beep.ppm"

logo_stdout="$(cargo run --quiet --bin chip8-cli -- --frames 120 --screenshot "$logo_out" roms/1-chip8-logo.ch8)"
logo_sound="$(echo "$logo_stdout" | sed -n 's/.*sound_max=\([0-9]*\).*/\1/p')"
logo_blank="$(echo "$logo_stdout" | sed -n 's/.*blank=\(true\|false\).*/\1/p')"
beep_stdout="$(cargo run --quiet --bin chip8-cli -- --frames 120 --screenshot "$beep_out" roms/7-beep.ch8)"

logo_nonblank="$(python3 - "$logo_out" <<'PY'
import sys
data = open(sys.argv[1], 'rb').read()
# P6 64 32 header: "P6\n64 32\n255\n"
hdr_end = data.index(b'\n', data.index(b'\n', data.index(b'\n') + 1) + 1) + 1
count = 0
for i in range(hdr_end, len(data), 3):
    if data[i] or data[i+1] or data[i+2]:
        count += 1
print(count)
PY
)"

beep_sound="$(echo "$beep_stdout" | sed -n 's/.*sound_max=\([0-9]*\).*/\1/p')"
beep_blank="$(echo "$beep_stdout" | sed -n 's/.*blank=\(true\|false\).*/\1/p')"

logo_hash="$(python3 - "$logo_out" <<'PYH'
import sys
data = open(sys.argv[1], 'rb').read()
hdr_end = data.index(b'\n', data.index(b'\n', data.index(b'\n') + 1) + 1) + 1
pix = data[hdr_end:]
h = 0xcbf29ce484222325
for i in range(0, 64 * 32 * 3, 3):
    b = 1 if (pix[i] or pix[i+1] or pix[i+2]) else 0
    h ^= b
    h = (h * 0x100000001b3) & 0xFFFFFFFFFFFFFFFF
print("0x%016x" % h)
PYH
)"
EXPECTED_HASH="0xc5ca8a7e88b3f661"
if [ "$logo_hash" != "$EXPECTED_HASH" ]; then
  echo "evidence: FAIL - logo hash $logo_hash != expected $EXPECTED_HASH (vs roms/1-golden.ppm)" >&2
  exit 1
fi

cat > "$EVDIR/evidence.txt" <<TXT
logo: sound_max=$logo_sound blank=$logo_blank nonblank=$logo_nonblank hash=$logo_hash
beep: sound_max=$beep_sound blank=$beep_blank
TXT
cp "$logo_out" "$EVDIR/frame.ppm"
cp "$beep_out" "$EVDIR/beep.ppm"
echo "$logo_stdout" > "$EVDIR/logo.log"
echo "$beep_stdout" > "$EVDIR/beep.log"

min="$(cat "$EVDIR/evidence.min" 2>/dev/null || echo 0)"
if [ "$logo_nonblank" -lt "$min" ]; then
  echo "evidence: FAIL — logo nonblank $logo_nonblank < evidence.min $min" >&2
  exit 1
fi
if [ "$logo_nonblank" -gt "$min" ]; then
  echo "$logo_nonblank" > "$EVDIR/evidence.min"
  echo "evidence: min raised $min -> $logo_nonblank"
else
  echo "evidence: min held at $min"
fi

# beep sanity: sound must be observed, final frame blank by design
if [ "$beep_sound" = "0" ] || [ "$beep_blank" != "true" ]; then
  echo "evidence: FAIL — beep sound_max=$beep_sound blank=$beep_blank" >&2
  exit 1
fi

cat "$EVDIR/evidence.txt"
