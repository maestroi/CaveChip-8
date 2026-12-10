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
fn skip_if_key_pressed() {
    // V0=1; 0xE09E skip if key V0 pressed; 0x60EE V0=0xEE
    let rom = build_rom(&[0x6001, 0xE09E, 0x60EE]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step(); // V0=1
    chip.key_press(Key::N1);
    chip.step(); // skip
    assert_eq!(chip.pc(), 0x206); // pc after 0xE09E (addr 0x204, skip -> 0x206)
    assert_eq!(chip.v(0), 1); // 0x60EE skipped
}

#[test]
fn no_skip_if_key_not_pressed() {
    let rom = build_rom(&[0x6001, 0xE09E, 0x60EE]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    chip.step();
    assert_eq!(chip.pc(), 0x204);
    chip.step();
    assert_eq!(chip.v(0), 0xEE);
}

#[test]
fn skip_if_key_not_pressed_a1() {
    let rom = build_rom(&[0x6001, 0xE0A1, 0x60EE]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    chip.step(); // key not pressed -> skip
    assert_eq!(chip.pc(), 0x206);
    assert_eq!(chip.v(0), 1);
}

#[test]
fn no_skip_a1_when_pressed() {
    let rom = build_rom(&[0x6001, 0xE0A1, 0x60EE]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    chip.key_press(Key::N1);
    chip.step(); // pressed -> no skip
    assert_eq!(chip.pc(), 0x204);
    chip.step();
    assert_eq!(chip.v(0), 0xEE);
}

#[test]
fn key_from_v4_and_nibble_x() {
    // 0x649E: V4=1; 0xE49E skip if V4's key pressed (x=4)
    let rom = build_rom(&[0x6401, 0xE49E, 0x64EE]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step(); // V4=1
    chip.key_press(Key::N1);
    chip.step();
    assert_eq!(chip.pc(), 0x206);
    assert_eq!(chip.v(4), 1);
}

#[test]
fn key_masked_to_nibble() {
    // V0 = 0x1F -> key 0x0F; press NF
    let rom = build_rom(&[0x60FF, 0xE09E, 0x60EE]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    chip.key_press(Key::NF);
    chip.step();
    assert_eq!(chip.pc(), 0x206);
}
