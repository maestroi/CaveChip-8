use std::io::Write;
use std::process::{Command, Stdio};
use std::time::Instant;

#[test]
fn tui_exits_on_esc_via_stdin() {
    let rom = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../roms/1-chip8-logo.ch8");
    let mut child = Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .args(["--tui", "--frames", "200", rom.to_str().unwrap()])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let start = Instant::now();
    {
        let stdin = child.stdin.as_mut().unwrap();
        stdin.write_all(b"a\x1b").unwrap();
        stdin.flush().unwrap();
    }
    let out = child.wait_with_output().unwrap();
    let elapsed = start.elapsed();
    assert!(
        out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    // 200 frames at 16ms would take >= 3.2s; Esc must break the loop early.
    assert!(
        elapsed.as_millis() < 1500,
        "Esc did not exit promptly: {:?}",
        elapsed
    );
}

#[test]
fn tui_maps_key_bytes_without_panicking() {
    let rom = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../roms/1-chip8-logo.ch8");
    let mut child = Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .args(["--tui", "--frames", "10", rom.to_str().unwrap()])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        stdin.write_all(b"1234QWERASDFZXCv\x1b").unwrap();
        stdin.flush().unwrap();
    }
    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
}
