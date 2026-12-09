use chip8_core::Cpu;

fn fnv1a(bytes: &[bool]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

#[test]
fn logo_rom_renders_non_blank_frame() {
    let rom = std::fs::read("../roms/1-chip8-logo.ch8").expect("rom present");
    let mut cpu = Cpu::new();
    cpu.load_rom(&rom);
    for _ in 0..39 {
        cpu.run_frame(500);
    }
    assert!(cpu.non_blank(), "logo ROM produced a blank frame");
    let hash = fnv1a(&cpu.screen);
    assert_eq!(
        hash, 0xc5ca8a7e88b3f661, /* golden */
        "logo frame hash changed"
    );
}
