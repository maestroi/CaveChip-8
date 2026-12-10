//! Pty harness: send 0x1b, process exits 0 within <1s (Esc over a real pty).
use std::process::Command;

#[test]
fn esc_over_real_pty_exits_zero_within_one_second() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf();
    let bin = env!("CARGO_BIN_EXE_chip8-cli");
    let out = Command::new("python3")
        .arg(root.join("scripts/pty_esc_check.py"))
        .arg(bin)
        .arg(root.join("roms/br8kout.ch8"))
        .output()
        .expect("failed to spawn pty Esc harness");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "Esc pty harness failed (exit {:?})\nstdout:\n{}\nstderr:\n{}",
        out.status.code(),
        stdout,
        stderr
    );
    assert!(
        stdout.contains("code 0"),
        "harness must report exit code 0; stdout:\n{}",
        stdout
    );
}
