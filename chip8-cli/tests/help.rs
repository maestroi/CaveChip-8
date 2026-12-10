use std::process::Command;

#[test]
fn help_prints_usage() {
    let out = Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .arg("--help")
        .output()
        .expect("run chip8-cli");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Usage"), "stdout was: {stdout}");
}
