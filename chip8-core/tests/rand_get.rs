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
fn f01f_sets_v_x_to_rand() {
    // 0xF01F: V0 = next_rand()
    let rom = build_rom(&[0xF01F]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    assert_ne!(chip.v(0), 0, "V0 should be rand, not left at 0");
}

#[test]
fn f01f_uses_x_bits_8_to_11() {
    // 0xF11F: V1 = next_rand(); V0 untouched
    let rom = build_rom(&[0xF11F]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    assert_eq!(chip.v(0), 0);
    assert_ne!(chip.v(1), 0);
}
