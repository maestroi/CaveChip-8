//! Pty harness: every 16-key layout key + lowercase sent over a real pty,
//! TUI stays alive/rendering, then paddle R/S + Esc exit 0.
use std::process::Command;

#[test]
fn tui_full_keys_over_real_pty_then_paddle_and_esc() {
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
    assert!(
        stdout.contains("keys: 32 sent, TUI alive"),
        "harness must report all 16 keys + lowercase sent; stdout:\n{}",
        stdout
    );
}
