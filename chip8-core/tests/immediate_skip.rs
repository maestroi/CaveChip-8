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
fn set_immediate_and_add_with_wrap() {
    // 0x6005: V0 = 5 ; 0x7FF0: V0 += 0xFF -> wraps to 0xFE... use 0x7F0F: V0 = 5+15=20
    let rom = build_rom(&[0x6005, 0x700F]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    assert_eq!(chip.v(0), 5);
    chip.step();
    assert_eq!(chip.v(0), 20);
    // wrap: 0x60FF then 0x7010 -> 0xFF + 0x10 = 0x0F
    let rom = build_rom(&[0x60FF, 0x7010]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    chip.step();
    assert_eq!(chip.v(0), 0x0F);
}

#[test]
fn skip_if_equal_imm() {
    // 0x6005 V0=5; 0x3005 skip if V0==5 (should skip); 0x601E V0=0x1E
    let rom = build_rom(&[0x6005, 0x3005, 0x601E]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    chip.step();
    assert_eq!(chip.pc(), 0x206); // skipped over 0x3005 and 0x601E... pc = after 0x601E
}

#[test]
fn no_skip_if_not_equal_imm() {
    // 0x6005 V0=5; 0x3010 skip if V0==16 (no); 0x601E V0=0x1E
    let rom = build_rom(&[0x6005, 0x3010, 0x601E]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    chip.step();
    assert_eq!(chip.pc(), 0x204); // did not skip
    chip.step();
    assert_eq!(chip.v(0), 0x1E);
}

#[test]
fn skip_if_not_equal_imm() {
    // V0=5; 0x4010 skip if V0!=16 (yes, 5!=16) -> skip
    let rom = build_rom(&[0x6005, 0x4010, 0x601E]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    chip.step();
    assert_eq!(chip.pc(), 0x206);
    assert_eq!(chip.v(0), 5);
}

#[test]
fn skip_if_equal_registers() {
    // V0=5, V1=5; 0x5010 skip if V0==V1 (skip); 0x601E V0=0x1E
    let rom = build_rom(&[0x6005, 0x6105, 0x5010, 0x601E]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step(); // V0=5
    chip.step(); // V1=5
    chip.step(); // skip
    assert_eq!(chip.pc(), 0x208);
}

#[test]
fn skip_if_not_equal_registers() {
    // V0=5, V1=6; 0x5010 skip if V0==V1 (no); 0x601E V0=0x1E
    let rom = build_rom(&[0x6005, 0x6106, 0x5010, 0x601E]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    chip.step();
    chip.step();
    assert_eq!(chip.pc(), 0x206);
    chip.step();
    assert_eq!(chip.v(0), 0x1E);
}

#[test]
fn skip_if_not_equal_registers_9xxx() {
    // V0=5, V1=6; 0x9010 skip if V0!=V1 (skip); 0x601E
    let rom = build_rom(&[0x6005, 0x6106, 0x9010, 0x601E]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    chip.step();
    chip.step();
    assert_eq!(chip.pc(), 0x208);
}
