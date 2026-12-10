use std::process::Command;
use std::time::Instant;

fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn tui_runs_and_renders_half_blocks() {
    let rom = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../roms/1-chip8-logo.ch8");
    let start = Instant::now();
    let out = run(&["--tui", "--frames", "3", rom.to_str().unwrap()]);
    let elapsed = start.elapsed();
    assert!(
        out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains('▀') || stdout.contains('█') || stdout.contains('▄'),
        "stdout must contain unicode half-blocks: {stdout:?}"
    );
    assert!(
        elapsed.as_millis() >= 40,
        "3 frames at ~60Hz should take >= ~40ms, took {:?}",
        elapsed
    );
}

#[test]
fn tui_requires_rom_and_rejects_unknown_flags() {
    let out = run(&["--tui", "--bogus"]);
    assert!(!out.status.success());
    let out = run(&["--tui"]);
    assert!(!out.status.success(), "missing rom must fail");
}
