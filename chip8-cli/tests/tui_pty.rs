//! Pty harness: R moves paddle left, S moves it back right, Esc exits <1s.
use std::process::Command;

#[test]
fn tui_over_real_pty_moves_paddle_both_directions_and_esc_exits() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf();
    let bin = env!("CARGO_BIN_EXE_chip8-cli");
    let out = Command::new("python3")
        .arg(root.join("scripts/pty_tui_check.py"))
        .arg(bin)
        .arg(root.join("roms/br8kout.ch8"))
        .output()
        .expect("failed to spawn pty harness");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "pty harness failed (exit {:?})\nstdout:\n{}\nstderr:\n{}",
        out.status.code(),
        stdout,
        stderr
    );
}
