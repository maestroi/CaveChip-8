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
fn set_copies_register() {
    // V1=0x42, V0=0x00, 0x8000 -> V0=0x42
    let rom = build_rom(&[0x6115, 0x8010]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    chip.step();
    assert_eq!(chip.v(0), 0x15);
}

#[test]
fn or_sets_bits() {
    let rom = build_rom(&[0x6005, 0x6110, 0x8011]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    chip.step();
    chip.step();
    assert_eq!(chip.v(0), 0x15);
    assert_eq!(chip.v(15), 0, "VF reset by OR");
}

#[test]
fn and_masks_bits() {
    let rom = build_rom(&[0x6F01, 0x6005, 0x6110, 0x8012]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    for _ in 0..4 {
        chip.step();
    }
    assert_eq!(chip.v(0), 0x00);
    assert_eq!(chip.v(15), 0, "VF reset by AND");
}

#[test]
fn xor_flips_bits() {
    let rom = build_rom(&[0x6005, 0x6110, 0x8013]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    for _ in 0..3 {
        chip.step();
    }
    assert_eq!(chip.v(0), 0x15);
    assert_eq!(chip.v(15), 0);
}

#[test]
fn add_carries_and_wraps() {
    // V0=0xF0, V1=0x20 -> V0=0x10, VF=1
    let rom = build_rom(&[0x60F0, 0x6120, 0x8014]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    for _ in 0..3 {
        chip.step();
    }
    assert_eq!(chip.v(0), 0x10);
    assert_eq!(chip.v(15), 1);
}

#[test]
fn add_no_carry_clears_vf() {
    let rom = build_rom(&[0x6005, 0x6106, 0x8014]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    for _ in 0..3 {
        chip.step();
    }
    assert_eq!(chip.v(0), 0x0B);
    assert_eq!(chip.v(15), 0);
}

#[test]
fn sub_sets_vf_without_borrow() {
    // V0=0x10, V1=0x05 -> V0=0x0B, VF=1
    let rom = build_rom(&[0x6010, 0x6105, 0x8015]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    for _ in 0..3 {
        chip.step();
    }
    assert_eq!(chip.v(0), 0x0B);
    assert_eq!(chip.v(15), 1);
}

#[test]
fn sub_borrow_clears_vf_and_wraps() {
    // V0=0x05, V1=0x10 -> V0=0xF5, VF=0
    let rom = build_rom(&[0x6005, 0x6110, 0x8015]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    for _ in 0..3 {
        chip.step();
    }
    assert_eq!(chip.v(0), 0xF5);
    assert_eq!(chip.v(15), 0);
}
