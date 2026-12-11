#[test]
fn binary_runs() {
    // Smoke test: the binary exists and exits 0.
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .output()
        .expect("failed to run chip8-cli");
    assert!(output.status.success());
}
