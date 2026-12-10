use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
}

fn rom() -> std::path::PathBuf {
    let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest
        .join("../roms/1-chip8-logo.ch8")
        .canonicalize()
        .unwrap()
}

#[test]
fn headless_run_writes_valid_ppm() {
    let out = std::env::temp_dir().join(format!("headless-{}.ppm", std::process::id()));
    let rom = rom();
    let status = bin()
        .arg("--frames")
        .arg("5")
        .arg("--screenshot")
        .arg(&out)
        .arg(&rom)
        .output()
        .expect("run");
    assert!(
        status.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&status.stderr)
    );
    let data = std::fs::read(&out).expect("read ppm");
    let text = String::from_utf8_lossy(&data);
    assert!(
        text.starts_with("P6 64 32\n"),
        "header was: {:?}",
        &text[..text.len().min(64)]
    );
    let header_end = data.iter().position(|&b| b == b'\n').unwrap() + 1;
    let header_end = data[header_end..]
        .iter()
        .position(|&b| b == b'\n')
        .map(|i| header_end + i + 1)
        .unwrap();
    let pixels = &data[header_end..];
    assert_eq!(
        pixels.len(),
        64 * 32 * 3,
        "pixel block len was {}",
        pixels.len()
    );
    let _ = std::fs::remove_file(&out);
}

#[test]
fn scripted_input_exits_zero() {
    let dir = std::env::temp_dir().join(format!("input-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let keys = dir.join("keys.txt");
    std::fs::write(&keys, "0 0 press\n1 0 release\n").unwrap();
    let out = dir.join("out.ppm");
    let status = bin()
        .arg("--frames")
        .arg("3")
        .arg("--screenshot")
        .arg(&out)
        .arg("--input")
        .arg(&keys)
        .arg(rom())
        .output()
        .expect("run");
    assert!(
        status.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&status.stderr)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn tui_not_implemented_exit_2() {
    let status = bin().arg("--tui").arg(rom()).output().expect("run");
    assert_eq!(status.status.code(), Some(2));
}

#[test]
fn unknown_flag_exit_2() {
    let status = bin().arg("--bogus").arg(rom()).output().expect("run");
    assert_eq!(status.status.code(), Some(2));
}
