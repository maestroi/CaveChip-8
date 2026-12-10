#!/bin/sh
# Generate golden frames (roms/*.ppm, git-ignored) from committed ROMs.
# Tests read these ppm files; they are build/screenshot output, never committed.
set -eu
cd "$(dirname "$0")/.."
cargo build --quiet
BIN=target/debug/chip8-cli
for n in 1 2 3 4 5 6 7; do
  rom=$(ls roms/$n-*.ch8)
  if [ "$n" -ge 3 ] && [ "$n" -le 6 ]; then
    $BIN --frames 120 --screenshot roms/$n-golden.ppm --quirks test-suite "$rom"
  else
    $BIN --frames 120 --screenshot roms/$n-golden.ppm "$rom"
  fi
done
$BIN --frames 120 --screenshot roms/br8kout-golden.ppm roms/br8kout.ch8
$BIN --frames 200 --screenshot roms/br8kout-gameplay.ppm --input keys.txt roms/br8kout.ch8
$BIN --frames 60 --screenshot roms/danm8ku-golden.ppm roms/danm8ku.ch8
echo "goldens generated"
