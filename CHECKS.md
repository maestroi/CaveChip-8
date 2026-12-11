# Checks (run one command per check; exit 0 = pass)

- **build-gate** (build gate): `./verify.sh` — fmt + clippy + workspace tests + build, all green (passes today; it proves only the stub builds, not the emulator).
- **ppm-valid**: `cargo test --test cli` — screenshot is a valid P6 PPM (3 bytes/pixel) and non-blank.
