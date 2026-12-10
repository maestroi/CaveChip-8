//! Pty harness: send every 16-key layout key + lowercase over a real pty;
//! TUI must stay alive/rendering, then Esc exits 0 within <1s.
use std::process::Command;

#[test]
fn tui_full_layout_over_real_pty_no_crash_and_esc_exits() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf();
    let bin = env!("CARGO_BIN_EXE_chip8-cli");
    let out = Command::new("python3")
        .arg(root.join("scripts/pty_full_layout_check.py"))
        .arg(bin)
        .arg(root.join("roms/br8kout.ch8"))
        .output()
        .expect("failed to spawn full-layout pty harness");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "full-layout pty harness failed (exit {:?})\nstdout:\n{}\nstderr:\n{}",
        out.status.code(),
        stdout,
        stderr
    );
    assert!(
        stdout.contains("PASS"),
        "harness must report PASS; stdout:\n{}",
        stdout
    );
}
