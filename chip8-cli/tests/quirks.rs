use std::process::Command;

#[test]
fn quirks_rom_exits_zero_and_renders_with_test_suite_quirks() {
    let dir = std::env::temp_dir().join(format!("chip8-cli-quirks-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let ppm = dir.join("quirks.ppm");
    let out = Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .args(["--frames", "120", "--screenshot"])
        .arg(&ppm)
        .args(["--quirks", "test-suite"])
        .arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../roms/5-quirks.ch8"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "exit code: {:?}, stderr: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    let bytes = std::fs::read(&ppm).unwrap();
    assert!(bytes.starts_with(b"P6\n64 32\n255\n"));
    let px = bytes[19..].iter().filter(|&&b| b > 0).count();
    assert!(
        px > 100,
        "quirks frame must be non-blank ({px} px); stdout: {}",
        String::from_utf8_lossy(&out.stdout)
    );
    let _ = std::fs::remove_dir_all(&dir);
}
