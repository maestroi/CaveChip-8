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
fn shr_sets_vf_to_bit_shifted_out() {
    // V0=0x43 (LSB=1) -> V0=0x21, VF=1
    let rom = build_rom(&[0x6043, 0x8006]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    for _ in 0..2 {
        chip.step();
    }
    assert_eq!(chip.v(0), 0x21);
    assert_eq!(chip.v(15), 1, "VF = LSB shifted out");
}

#[test]
fn shr_even_bit_clears_vf() {
    // V0=0x42 (LSB=0) -> V0=0x21, VF=0
    let rom = build_rom(&[0x6042, 0x8006]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    for _ in 0..2 {
        chip.step();
    }
    assert_eq!(chip.v(0), 0x21);
    assert_eq!(chip.v(15), 0);
}

#[test]
fn shl_sets_vf_to_bit_shifted_out() {
    // V0=0x80 (MSB=1) -> V0=0x00, VF=1
    let rom = build_rom(&[0x6080, 0x800E]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    for _ in 0..2 {
        chip.step();
    }
    assert_eq!(chip.v(0), 0x00);
    assert_eq!(chip.v(15), 1, "VF = MSB shifted out");
}

#[test]
fn shl_even_msb_clears_vf() {
    // V0=0x42 -> V0=0x84, VF=0
    let rom = build_rom(&[0x6042, 0x800E]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    for _ in 0..2 {
        chip.step();
    }
    assert_eq!(chip.v(0), 0x84);
    assert_eq!(chip.v(15), 0);
}

#[test]
fn sub_borrow_no_borrow_sets_vf() {
    // V0=0x05, V1=0x10 -> V0 = V1 - V0 = 0x0B, VF=1 (no borrow)
    let rom = build_rom(&[0x6005, 0x6110, 0x8017]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    for _ in 0..3 {
        chip.step();
    }
    assert_eq!(chip.v(0), 0x0B);
    assert_eq!(chip.v(15), 1);
}

#[test]
fn sub_borrow_borrows_clears_vf_and_wraps() {
    // V0=0x10, V1=0x05 -> V0 = V1 - V0 = 0xFB (borrow), VF=0
    let rom = build_rom(&[0x6010, 0x6105, 0x8017]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    for _ in 0..3 {
        chip.step();
    }
    assert_eq!(chip.v(0), 0xF5);
    assert_eq!(chip.v(15), 0);
}
