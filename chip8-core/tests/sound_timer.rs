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
fn set_sound_timer_from_register() {
    // V0=0x2A, 0xF018 -> sound_timer = 0x2A
    let rom = build_rom(&[0x602A, 0xF018]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    chip.step();
    assert_eq!(chip.sound_timer(), 0x2A);
}

#[test]
fn set_sound_timer_from_register_x() {
    // V3=0x17, 0xF318 -> sound_timer = 0x17
    let rom = build_rom(&[0x6327, 0xF318]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    chip.step();
    assert_eq!(chip.sound_timer(), 0x27);
}

#[test]
fn sound_timer_zero_when_register_zero() {
    let rom = build_rom(&[0x6000, 0xF018]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    chip.step();
    assert_eq!(chip.sound_timer(), 0x00);
}
