use std::process::Command;

fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .args(args)
        .output()
        .unwrap()
}

fn fnv(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

#[test]
fn scripted_key_press_changes_frame() {
    let dir = std::env::temp_dir().join(format!("chip8-cli-input-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let rom = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../roms/br8kout.ch8");
    let keys = dir.join("keys.txt");
    std::fs::write(&keys, "5 7 down\n60 7 up\n").unwrap();
    let ppm_a = dir.join("a.ppm");
    let ppm_b = dir.join("b.ppm");
    let out_a = run(&[
        "--frames",
        "120",
        "--screenshot",
        ppm_a.to_str().unwrap(),
        rom.to_str().unwrap(),
    ]);
    assert!(out_a.status.success(), "baseline: {:?}", out_a);
    let out_b = run(&[
        "--frames",
        "120",
        "--screenshot",
        ppm_b.to_str().unwrap(),
        "--input",
        keys.to_str().unwrap(),
        rom.to_str().unwrap(),
    ]);
    assert!(
        out_b.status.success(),
        "with input: {:?} stderr={}",
        out_b,
        String::from_utf8_lossy(&out_b.stderr)
    );
    let a = std::fs::read(&ppm_a).unwrap();
    let b = std::fs::read(&ppm_b).unwrap();
    assert_ne!(fnv(&a), fnv(&b), "scripted key press must change the frame");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn bad_key_file_exits_nonzero() {
    let dir = std::env::temp_dir().join(format!("chip8-cli-input-bad-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let rom = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../roms/br8kout.ch8");
    let keys = dir.join("bad.txt");
    std::fs::write(&keys, "5 bogus down\n").unwrap();
    let ppm = dir.join("x.ppm");
    let out = run(&[
        "--frames",
        "5",
        "--screenshot",
        ppm.to_str().unwrap(),
        "--input",
        keys.to_str().unwrap(),
        rom.to_str().unwrap(),
    ]);
    assert!(!out.status.success(), "bad key must fail");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("bad key"),
        "stderr must report the bad key: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let _ = std::fs::remove_dir_all(&dir);
}
