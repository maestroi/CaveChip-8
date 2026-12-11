# Checks (run one command per check; exit 0 = pass)

- **build-gate** (build gate): `./verify.sh` — fmt + clippy + workspace tests + build, all green (passes today; it proves only the stub builds, not the emulator).
- **ppm-valid**: `cargo test --test cli` — screenshot is a valid P6 PPM (3 bytes/pixel) and non-blank.
- **br8kout-headless**: `cargo run -- --headless --frames 300 --screenshot /tmp/br.ppm roms/br8kout.ch8 && python3 -c "import sys; d=open('/tmp/br.ppm','rb').read(); body=d.split(b'\n255\n',1)[1]; sys.exit(0 if len(body)==64*32*3 and any(b!=0 for b in body) else 1)"` — exits 0 and /tmp/br.ppm is a valid non-blank P6 PPM.
