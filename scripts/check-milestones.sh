#!/bin/sh
# check-milestones — per-milestone headless checks for cavechip-8.
# M1: workspace builds. M2: Timendus ROMs 1-7 (exit 0, 64x32 PPM, differ-from-blank
# for 1-6, sound-state for 7; exact FNV-1a hash vs recorded golden where present).
# M3/M4: not implemented yet (skip). Exit 0 iff all implemented milestones pass.
set -u

cd "$(dirname "$0")/.."

TMP="$(mktemp -d /tmp/checkms.XXXXXX)"
trap 'rm -rf "$TMP"' EXIT

fail=0

report() { # name status detail
  if [ "$2" = PASS ]; then echo "PASS $1 — $3"
  elif [ "$2" = SKIP ]; then echo "SKIP $1 — $3"
  else echo "FAIL $1 — $3"; fail=1; fi
}

# --- M1: build ---
if cargo build --quiet 2>/dev/null; then
  report M1 PASS "cargo build exit 0"
else
  report M1 FAIL "cargo build failed"
fi

# --- M2: test ROMs ---
fnv_hash() { # ppm -> fnv1a over 2048 px bools (matches goldens.rs)
  python3 - "$1" <<'PY'
import sys
data = open(sys.argv[1], 'rb').read()
hdr_end = data.index(b'\n255\n') + 5
pix = data[hdr_end:]
assert len(pix) == 64*32*3, f"expected 64x32 payload, got {len(pix)}"
h = 0xcbf29ce484222325
for i in range(2048):
    h ^= 1 if pix[i*3] > 0 else 0
    h = (h * 0x100000001b3) & 0xFFFFFFFFFFFFFFFF
print(f"0x{h:016x}")
PY
}

check_rom() { # n frames quirks_arg golden_hash_or_empty expect_blank ref_png ref_max
  n="$1"; frames="$2"; quirks_arg="$3"; golden="$4"; expect_blank="$5"; ref_png="${6:-}"; ref_max="${7:-}"
  rom="$(ls roms/${n}-*.ch8 | head -1)"
  out="$TMP/${n}.ppm"
  stdout="$(cargo run --quiet --bin chip8-cli -- --frames "$frames" --screenshot "$out" $quirks_arg "$rom" 2>&1)"
  rc=$?
  if [ $rc -ne 0 ]; then report "rom $n" FAIL "CLI exit $rc"; return; fi
  if [ ! -f "$out" ]; then report "rom $n" FAIL "no screenshot written"; return; fi
  if ! head -2 "$out" | grep -q 'P6' || ! head -2 "$out" | tail -1 | grep -q '64 32'; then
    report "rom $n" FAIL "not a 64x32 P6 PPM"; return
  fi
  hash="$(fnv_hash "$out")"
  nonblank="$(python3 - "$out" <<'PY'
import sys
data = open(sys.argv[1],'rb').read()
hdr_end = data.index(b'\n255\n')+5
print(sum(1 for i in range(0,len(data[hdr_end:]),3) if data[hdr_end+i] > 0))
PY
)"
  sound="$(echo "$stdout" | sed -n 's/.*sound_max=\([0-9]*\).*/\1/p')"
  if [ -n "$expect_blank" ]; then
    # beep: blank by design, sound must be observed
    if [ "$nonblank" != "0" ]; then report "rom $n" FAIL "expected blank frame, got $nonblank px"; return; fi
    if [ "$sound" != "18" ]; then report "rom $n" FAIL "expected sound_max=18, got $sound"; return; fi
    report "rom $n" PASS "exit 0, blank frame, sound_max=$sound"
    return
  fi
  if [ "$nonblank" -eq 0 ]; then report "rom $n" FAIL "frame blank (0/2048 px)"; return; fi
  if [ -n "$ref_png" ]; then
    mismatch="$(python3 scripts/ref_compare.py "$out" ".git/openloop-ref/$ref_png" 2>&1)"
    if [ -z "$mismatch" ] || ! [ "$mismatch" -eq "$mismatch" ] 2>/dev/null || [ "$mismatch" -gt "$ref_max" ]; then
      report "rom $n" FAIL "mismatch $mismatch vs $ref_png > $ref_max"; return
    fi
    report "rom $n" PASS "exit 0, 64x32, $nonblank/2048 px, mismatch $mismatch vs $ref_png (<= $ref_max)"
    return
  fi
  if [ -n "$golden" ] && [ "$hash" != "$golden" ]; then
    report "rom $n" FAIL "hash $hash != golden $golden"; return
  fi
  if [ -n "$golden" ]; then
    report "rom $n" PASS "exit 0, 64x32, $nonblank/2048 px, hash $hash"
  else
    report "rom $n" PASS "exit 0, 64x32, $nonblank/2048 px, sound_max=$sound"
  fi
}

check_rom 1 120 "" "0xc5ca8a7e88b3f661" ""
check_rom 2 120 "" "0xa48d06336f5310e5" ""
check_rom 3 120 "--quirks test-suite" "0x1f239a36809cff0a" ""
check_rom 4 120 "--quirks test-suite" "" "" flags.png 160
check_rom 5 120 "--quirks test-suite" "" "" quirks.png 492
check_rom 6 120 "--quirks test-suite" "0x08681fb9fa8be425" ""
check_rom 7 120 "" "" "blank"

# --- M3: scripted gameplay ---
nonblank_px() { # ppm -> nonblank px count
  python3 - "$1" <<'PY'
import sys
data = open(sys.argv[1],'rb').read()
hdr_end = data.index(b'\n255\n')+5
print(sum(1 for i in range(0,len(data[hdr_end:]),3) if data[hdr_end+i] > 0))
PY
}

title_out="$TMP/br8kout-title.ppm"
title_stdout="$(cargo run --quiet --bin chip8-cli -- --frames 100 --screenshot "$title_out" roms/br8kout.ch8 2>&1)"
title_rc=$?
game_out="$TMP/br8kout-gameplay.ppm"
game_stdout="$(cargo run --quiet --bin chip8-cli -- --frames 200 --screenshot "$game_out" --input keys.txt roms/br8kout.ch8 2>&1)"
game_rc=$?
if [ $title_rc -ne 0 ]; then
  report M3 FAIL "title CLI exit $title_rc"
elif [ $game_rc -ne 0 ]; then
  report M3 FAIL "gameplay CLI exit $game_rc"
elif [ ! -f "$title_out" ] || [ ! -f "$game_out" ]; then
  report M3 FAIL "no screenshot written"
elif ! head -2 "$title_out" | grep -q 'P6' || ! head -2 "$title_out" | tail -1 | grep -q '64 32' || ! head -2 "$game_out" | grep -q 'P6' || ! head -2 "$game_out" | tail -1 | grep -q '64 32'; then
  report M3 FAIL "not a 64x32 P6 PPM"
else
  tnonblank="$(nonblank_px "$title_out")"
  gnonblank="$(nonblank_px "$game_out")"
  if [ "$tnonblank" -eq 0 ] || [ "$gnonblank" -eq 0 ]; then
    report M3 FAIL "frame blank (title=$tnonblank gameplay=$gnonblank)"
  elif [ "$tnonblank" -lt 295 ] || [ "$gnonblank" -lt 295 ]; then
    report M3 FAIL "wall floor not met (title=$tnonblank gameplay=$gnonblank, need >=295)"
  elif [ "$(fnv_hash "$title_out")" = "$(fnv_hash "$game_out")" ]; then
    report M3 FAIL "title and gameplay hashes identical ($(fnv_hash "$title_out"))"
  else
    report M3 PASS "exit 0, 64x32, title=$tnonblank gameplay=$gnonblank px, hashes differ ($(fnv_hash "$title_out") vs $(fnv_hash "$game_out"))"
  fi
fi

# --- M4: real-pty harness (paddle moves + Esc exit code) ---
pty_rc=0
pty_out1="$(python3 scripts/pty_tui_check.py target/debug/chip8-cli roms/br8kout.ch8 2>&1)"
[ $? -ne 0 ] && pty_rc=1
pty_out2="$(python3 scripts/pty_esc_check.py target/debug/chip8-cli roms/br8kout.ch8 2>&1)"
[ $? -ne 0 ] && pty_rc=1
pty_fail=0
if [ "$pty_rc" -ne 0 ] || ! echo "$pty_out1" | grep -q 'PASS' || ! echo "$pty_out2" | grep -q 'PASS'; then
  report M4 FAIL "pty harness failed: $pty_out1 | $pty_out2"
  pty_fail=1
else
  echo "PASS M4-pty — $pty_out1 | $pty_out2"
fi

# --- M4: --tui smoke ---
if [ "$pty_fail" = 0 ]; then
m4_start=$(date +%s)
m4_out="$TMP/m4.out"
printf '\x1b' | cargo run --quiet --bin chip8-cli -- --tui --frames 200 roms/br8kout.ch8 >"$m4_out" 2>&1
m4_rc=$?
m4_elapsed=$(( $(date +%s) - m4_start ))
if [ $m4_rc -ne 0 ]; then
  report M4 FAIL "--tui exit $m4_rc"
elif ! grep -q '[▀▄█]' "$m4_out"; then
  report M4 FAIL "no half-block screen in output"
elif [ "$m4_elapsed" -gt 20 ]; then
  report M4 FAIL "Esc exit took ${m4_elapsed}s (>20s)"
else
  report M4 PASS "exit 0, half-block screen, Esc exit (${m4_elapsed}s)"
fi
fi

if [ "$fail" -ne 0 ]; then
  echo "check-milestones: FAIL" >&2
  exit 1
fi
echo "check-milestones: OK"
