use chip8_core::Cpu;

fn cpu_with_op(op: u16) -> Cpu {
    let mut cpu = Cpu::new();
    cpu.memory[0x200] = (op >> 8) as u8;
    cpu.memory[0x201] = op as u8;
    cpu.pc = 0x200;
    cpu
}

#[test]
fn call_pushes_return_address_and_jumps() {
    let mut cpu = cpu_with_op(0x2200); // CALL 0x200
    cpu.step();
    assert_eq!(cpu.pc, 0x200);
    assert_eq!(cpu.stack[0], 0x202);
    assert_eq!(cpu.sp, 1);
}

#[test]
fn ret_pops_return_address() {
    let mut cpu = cpu_with_op(0x2200);
    cpu.step(); // call 0x200 (pc now 0x200, stack[0]=0x202)
    cpu.memory[0x200] = 0x00;
    cpu.memory[0x201] = 0xEE; // RET at 0x200
    cpu.step();
    assert_eq!(cpu.pc, 0x202);
    assert_eq!(cpu.sp, 0);
}

#[test]
fn fx0a_returns_pressed_key_index() {
    let mut cpu = cpu_with_op(0xF10A); // FX0A Vx, no key held
    cpu.keys[5] = true;
    cpu.step();
    assert_eq!(cpu.v[1], 5);
}

#[test]
fn fx0a_no_key_held_returns_zero() {
    let mut cpu = cpu_with_op(0xF10A);
    cpu.step();
    assert_eq!(cpu.v[1], 0);
}

#[test]
fn fx1a_is_headless_noop() {
    let mut cpu = cpu_with_op(0xF11A);
    cpu.v[1] = 0x42;
    cpu.step();
    assert_eq!(cpu.v[1], 0x42); // unchanged
    assert_eq!(cpu.pc, 0x202); // pc advanced
}
