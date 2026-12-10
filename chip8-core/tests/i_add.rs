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
fn i_adds_v_x() {
    // I=0x200, V0=0x2A, 0xF01E -> I = 0x22A
    let rom = build_rom(&[0xA200, 0x602A, 0xF01E]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    chip.step();
    chip.step();
    assert_eq!(chip.i(), 0x22A);
}

#[test]
fn i_adds_v_x_register_x() {
    // I=0x210, V3=0x15, 0xF31E -> I = 0x225
    let rom = build_rom(&[0xA210, 0x6315, 0xF31E]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    chip.step();
    chip.step();
    assert_eq!(chip.i(), 0x225);
}

#[test]
fn i_unchanged_when_vx_zero() {
    let rom = build_rom(&[0xA200, 0x6000, 0xF01E]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    chip.step();
    chip.step();
    assert_eq!(chip.i(), 0x200);
}
