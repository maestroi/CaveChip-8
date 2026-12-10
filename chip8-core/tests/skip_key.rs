use chip8_core::Cpu;

fn cpu_with_op(op: u16) -> Cpu {
    let mut cpu = Cpu::new();
    cpu.memory[0x200] = (op >> 8) as u8;
    cpu.memory[0x201] = op as u8;
    cpu.pc = 0x200;
    cpu
}

#[test]
fn skip_on_key_pressed_skips_next() {
    let mut cpu = cpu_with_op(0xE09E); // 0xE09E: skip if key Vx pressed
    cpu.v[0] = 5;
    cpu.keys[5] = true;
    cpu.step();
    assert_eq!(cpu.pc, 0x204);
}

#[test]
fn skip_on_key_not_pressed_does_not_skip() {
    let mut cpu = cpu_with_op(0xE09E);
    cpu.v[0] = 5;
    cpu.keys[5] = false;
    cpu.step();
    assert_eq!(cpu.pc, 0x202);
}

#[test]
fn skip_on_non_key_pressed_does_not_skip() {
    let mut cpu = cpu_with_op(0xE0A1); // skip if key Vx NOT pressed
    cpu.v[0] = 7;
    cpu.keys[7] = true;
    cpu.step();
    assert_eq!(cpu.pc, 0x202);
}

#[test]
fn skip_on_non_key_not_pressed_skips_next() {
    let mut cpu = cpu_with_op(0xE0A1);
    cpu.v[0] = 7;
    cpu.keys[7] = false;
    cpu.step();
    assert_eq!(cpu.pc, 0x204);
}

#[test]
fn skip_on_key_wraps_index_modulo_16() {
    let mut cpu = cpu_with_op(0xE09E);
    cpu.v[0] = 0x11; // 17 -> key 1
    cpu.keys[1] = true;
    cpu.step();
    assert_eq!(cpu.pc, 0x204);
}
