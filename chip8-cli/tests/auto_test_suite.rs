use std::process::Command;

fn fnv1a(bytes: &[bool]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

#[test]
fn quirks_rom_defaults_to_test_suite_without_flag() {
    let dir = std::env::temp_dir().join(format!("chip8-auto-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let ppm = dir.join("q.ppm");
    let out = Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .args(["--frames", "120", "--screenshot"])
        .arg(&ppm)
        .arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../roms/5-quirks.ch8"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let _data = std::fs::read(&ppm).unwrap();
    let out = std::process::Command::new("python3")
        .arg("../scripts/ref_compare.py")
        .arg(&ppm)
        .arg("../.git/openloop-ref/quirks.png")
        .output()
        .expect("python3 ref_compare.py");
    assert!(
        out.status.success(),
        "ref_compare stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mismatch: usize = String::from_utf8_lossy(&out.stdout).trim().parse().unwrap();
    assert!(
        mismatch <= 488,
        "5-quirks mismatch vs quirks.png must not grow: {mismatch} > 488"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn keypad_rom_defaults_to_test_suite_without_flag() {
    let dir = std::env::temp_dir().join(format!("chip8-auto6-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let ppm = dir.join("k.ppm");
    let out = Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .args(["--frames", "120", "--screenshot"])
        .arg(&ppm)
        .arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../roms/6-keypad.ch8"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let data = std::fs::read(&ppm).unwrap();
    let header_end = data.windows(5).position(|w| w == b"\n255\n").unwrap() + 5;
    let pix = &data[header_end..];
    let bools: Vec<bool> = (0..2048).map(|i| pix[i * 3] > 0).collect();
    assert_eq!(
        fnv1a(&bools),
        0x08681fb9fa8be425,
        "default-mode frame must match test-suite golden"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
