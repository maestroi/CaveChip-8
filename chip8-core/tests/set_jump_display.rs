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
fn set_i_and_jump_to_i() {
    let rom = build_rom(&[0xA050, 0xB000]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step(); // I = 0x050
    chip.step(); // jump to I + V0 (= 0x050)
    assert_eq!(chip.pc(), 0x050);
}

#[test]
fn jump_with_offset_uses_v_x() {
    // I=0x050, V0=2, 0xB000 -> pc = 0x052
    let rom = build_rom(&[0xA050, 0x6002, 0xB000]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    for _ in 0..3 {
        chip.step();
    }
    assert_eq!(chip.pc(), 0x052);
}

#[test]
fn display_draws_sprite() {
    // V0=5, V1=3, I=0x208 (sprite at 0x208), 0xD011: x=0,y=1, 1-row sprite
    let mut rom = build_rom(&[0x6005, 0x6103, 0xA208, 0xD011]);
    rom.extend_from_slice(&[0xFF]); // 1 row of 8 pixels
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    for _ in 0..4 {
        chip.step();
    }
    let s = chip.screen();
    for x in 5..13 {
        assert_eq!(s[3 * 64 + x], 1, "pixel ({x},3)");
    }
    assert_eq!(s[3 * 64 + 4], 0);
    assert_eq!(s[3 * 64 + 13], 0);
    assert_eq!(s[2 * 64 + 5], 0);
}

#[test]
fn display_wraps_at_edges() {
    // V0=14, V1=0, I=0x208, 0xD011: x=0,y=1, 1-row sprite 0xF0
    // pixels 62..65 wrap -> 62,63,0,1
    let mut rom = build_rom(&[0x603E, 0x6100, 0xA208, 0xD011]);
    rom.extend_from_slice(&[0xF0]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    for _ in 0..4 {
        chip.step();
    }
    let s = chip.screen();
    for x in [62, 63, 0, 1] {
        assert_eq!(s[x], 1, "pixel ({x},0)");
    }
    assert_eq!(s[2], 0);
    assert_eq!(s[3], 0);
}
