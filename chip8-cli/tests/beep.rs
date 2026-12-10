use std::process::Command;

#[test]
fn beep_rom_exits_zero_and_reports_sound_state() {
    let dir = std::env::temp_dir().join(format!("chip8-cli-beep-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let ppm = dir.join("beep.ppm");
    let out = Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .args(["--frames", "120", "--screenshot"])
        .arg(&ppm)
        .arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../roms/7-beep.ch8"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "exit code: {:?}, stderr: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    let sound_max: u8 = stdout
        .lines()
        .find_map(|l| l.strip_prefix("sound_max="))
        .and_then(|v| v.split_whitespace().next())
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    assert!(
        sound_max > 0,
        "stdout must report a positive sound timer: {stdout}"
    );
    let ppm_bytes = std::fs::read(&ppm).unwrap();
    assert!(ppm_bytes.starts_with(b"P6\n64 32\n255\n"));
    assert!(
        !ppm_bytes[19..].iter().any(|&b| b > 0),
        "beep frame must be all-black"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
