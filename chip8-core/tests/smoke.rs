use chip8_core::Cpu;

#[test]
fn ibm_logo_draws_nonblank_frame() {
    let rom = std::fs::read("../roms/2-ibm-logo.ch8").unwrap();
    let mut cpu = Cpu::load(&rom).unwrap();
    for _ in 0..500 {
        cpu.step();
    }
    let d = cpu.display();
    assert!(
        d.iter().any(|&b| b != 0),
        "expected non-blank display after IBM logo steps"
    );
}
