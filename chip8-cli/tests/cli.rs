use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
}

#[test]
fn headless_screenshot_writes_nonblank_ppm() {
    let out = std::path::PathBuf::from("/tmp/s.ppm");
    let _ = std::fs::remove_file(&out);
    let status = bin()
        .args(["--headless", "--frames", "60", "--screenshot"])
        .arg(&out)
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/br8kout.ch8"))
        .output()
        .expect("run")
        .status;
    assert!(status.success());
    let ppm = std::fs::read(&out).expect("ppm written");
    // non-blank: at least some pixel bytes set
    let body = ppm.split(|&b| b == b'\n').next_back().unwrap();
    assert!(body.iter().any(|&b| b != 0));
}
