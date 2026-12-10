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
fn jump_lands_on_imm12() {
    // 0x1204: jump to 0x204; 0x00EE at 0x204 (RET, empty stack -> falls through)
    let rom = build_rom(&[0x1204, 0x6001, 0x00EE]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    assert_eq!(chip.pc(), 0x204);
    chip.step();
    assert_eq!(chip.pc(), 0x206); // RET was a no-op: no return address was pushed
}

#[test]
fn call_pushes_return_address_and_lands() {
    // 0x2206: call 0x206; 0x6001: V0=1; 0x6002: V1=2; 0x6003: V2=3 (at 0x208); 0x00EE
    let rom = build_rom(&[0x2206, 0x6001, 0x6002, 0x6203, 0x00EE]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    assert_eq!(chip.pc(), 0x206);
    chip.step();
    assert_eq!(chip.v(2), 3);
    chip.step();
    assert_eq!(chip.pc(), 0x202); // returned to addr+2
}
