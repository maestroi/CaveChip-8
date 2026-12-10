use chip8_core::{Chip8, Config};

fn build_rom(ops: &[u16]) -> Vec<u8> {
    let mut v = Vec::new();
    for op in ops {
        v.push((op >> 8) as u8);
        v.push((op & 0xff) as u8);
    }
    v
}

#[test]
fn rand_with_zero_imm_clears_register() {
    // V0 = 0xFF then 0xC000: V0 = rand & 0 -> 0
    let rom = build_rom(&[0x60FF, 0xC000]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    chip.step();
    assert_eq!(chip.v(0), 0);
}

#[test]
fn rand_is_masked_by_imm() {
    // 0xC03F: V0 = rand & 0x3F -> <= 0x3F
    let rom = build_rom(&[0xC03F]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    assert!(chip.v(0) <= 0x3F);
}
