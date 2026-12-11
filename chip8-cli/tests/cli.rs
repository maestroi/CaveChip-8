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
    // valid binary P6 PPM: header line, dims, maxval, then exactly 64*32*3 bytes
    let mut parts = ppm.split(|&b| b == b'\n');
    assert_eq!(parts.next().unwrap(), b"P6");
    let dims = parts.next().unwrap();
    let mut d = dims.split(|&b| b == b' ');
    assert_eq!(
        (d.next().unwrap(), d.next().unwrap()),
        (&b"64"[..], &b"32"[..])
    );
    assert_eq!(parts.next().unwrap(), b"255");
    let body = parts.next().unwrap();
    assert_eq!(body.len(), 64 * 32 * 3, "P6 body must be 3 bytes/pixel");
    // non-blank: at least some pixel bytes set
    assert!(body.iter().any(|&b| b != 0));
}
