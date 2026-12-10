use std::process::Command;

#[test]
fn blank_frame_exits_zero() {
    let dir = std::env::temp_dir().join(format!("chip8-cli-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let rom = dir.join("blank.ch8");
    // JP 0x200 — jump to self, blank frame, never halts.
    std::fs::write(&rom, [0x12, 0x00]).unwrap();
    let ppm = dir.join("blank.ppm");
    let out = Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .args(["--frames", "1", "--screenshot"])
        .arg(&ppm)
        .arg(&rom)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "exit code: {:?}, stderr: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    let bytes = std::fs::read(&ppm).unwrap();
    assert!(
        bytes.starts_with(b"P6\n64 32\n255\n"),
        "bad PPM header: {:?}",
        &bytes[..bytes.len().min(64)]
    );
    let _ = std::fs::remove_dir_all(&dir);
}
