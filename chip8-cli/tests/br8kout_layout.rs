use std::process::Command;

fn parse_ppm(path: &std::path::Path) -> Vec<bool> {
    let data = std::fs::read(path).expect("ppm written");
    let mut parts = data.split(|&b| b == b'\n');
    assert_eq!(parts.next().unwrap(), b"P6");
    let dims = parts.next().unwrap();
    let mut d = dims.split(|&b| b == b' ');
    let (w, h) = (
        std::str::from_utf8(d.next().unwrap()).unwrap().parse::<usize>().unwrap(),
        std::str::from_utf8(d.next().unwrap()).unwrap().parse::<usize>().unwrap(),
    );
    assert_eq!((w, h), (64, 32));
    assert_eq!(parts.next().unwrap(), b"255");
    let body = parts.next().unwrap();
    assert_eq!(body.len(), w * h * 3);
    (0..w * h)
        .map(|i| body[i * 3] > 0)
        .collect()
}

#[test]
fn br8kout_shows_paddle_bricks_layout() {
    let out = std::path::PathBuf::from("/tmp/br8kout_layout.ppm");
    let _ = std::fs::remove_file(&out);
    let status = Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .args(["--headless", "--frames", "600", "--screenshot"])
        .arg(&out)
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/br8kout.ch8"))
        .output()
        .expect("run")
        .status;
    assert!(status.success());
    let px = parse_ppm(&out);
    let get = |x: usize, y: usize| px[y * 64 + x];

    // paddle: 8x1 at ~(30, 30), sprite 0b11111100 -> 6 lit pixels around row 30
    let paddle_px = (28..42).filter(|&x| get(x, 30)).count();
    assert!(paddle_px >= 6, "paddle missing in row 30: {paddle_px} lit px");

    // bricks: 8x1 at rows 2..=14, cols 5..=53 (top region)
    let brick_px = (0..=15)
        .flat_map(|y| (0..64).map(move |x| (x, y)))
        .filter(|&(x, y)| y % 2 == 0 && get(x, y))
        .count();
    assert!(brick_px >= 6, "bricks missing in top region: {brick_px} lit px");

    // no brick-like band in the lower half (rows 20..28), except the ball (<=1 px)
    let lower_px = (20..28).flat_map(|y| (0..64).map(move |x| (x, y))).filter(|&(x, y)| get(x, y)).count();
    assert!(lower_px <= 2, "bricks leaked into lower half: {lower_px} lit px");
}
