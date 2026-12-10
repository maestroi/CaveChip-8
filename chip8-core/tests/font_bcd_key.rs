use chip8_core::{Chip8, Config, Key};

fn build_rom(ops: &[u16]) -> Vec<u8> {
    let mut v = Vec::new();
    for op in ops {
        v.push((op >> 8) as u8);
        v.push((op & 0xff) as u8);
    }
    v
}

#[test]
fn font_loaded_at_050() {
    let rom = build_rom(&[0x00E0]);
    let chip = Chip8::new(&rom, Config::default()).unwrap();
    assert_eq!(chip.mem(0x050), 0xF0); // '0' top row
    assert_eq!(chip.mem(0x09B), 0xF0); // 'F' top row
    assert_eq!(chip.mem(0x09F), 0x80); // 'F' bottom row
}

#[test]
fn font_glyph_index_set_from_register() {
    // V0 = 5, 0xF029 -> I = 0x050 + 5*5 = 0x07D
    let rom = build_rom(&[0x6005, 0xF029]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    chip.step();
    assert_eq!(chip.i(), 0x050 + 5 * 5);
}

#[test]
fn font_glyph_masks_register_to_low_nibble() {
    // V0 = 0x15, 0xF029 -> I = 0x050 + (0x15 & 0x0F)*5 = 0x055
    let rom = build_rom(&[0x6015, 0xF029]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    chip.step();
    assert_eq!(chip.i(), 0x050 + 5 * 5);
}

#[test]
fn bcd_stores_three_digits() {
    // V0 = 156, I = 0x030, 0xF033 -> mem[0x030..0x033] = 1,5,6
    let rom = build_rom(&[0xA030, 0x609C, 0xF033]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    chip.step();
    chip.step();
    assert_eq!(chip.mem(0x030), 1);
    assert_eq!(chip.mem(0x031), 5);
    assert_eq!(chip.mem(0x032), 6);
}

#[test]
fn bcd_zero_register() {
    let rom = build_rom(&[0xA040, 0x6000, 0xF033]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    chip.step();
    chip.step();
    assert_eq!(chip.mem(0x040), 0);
    assert_eq!(chip.mem(0x041), 0);
    assert_eq!(chip.mem(0x042), 0);
}

#[test]
fn get_key_stores_latched_key_and_advances() {
    let rom = build_rom(&[0xF00A, 0x00E0]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.key_press(Key::N5);
    chip.step();
    assert_eq!(chip.v(0), 5);
    assert_eq!(chip.pc(), 0x202);
}

#[test]
fn get_key_blocks_when_no_key_latched() {
    let rom = build_rom(&[0xF00A, 0x00E0]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    assert_eq!(chip.v(0), 0);
    assert_eq!(chip.pc(), 0x200);
    chip.key_press(Key::NC);
    chip.step();
    assert_eq!(chip.v(0), 12);
    assert_eq!(chip.pc(), 0x202);
}
