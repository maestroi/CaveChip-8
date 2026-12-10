use chip8_core::Cpu;

fn cpu_with_op(op: u16) -> Cpu {
    let mut cpu = Cpu::new();
    cpu.memory[0x200] = (op >> 8) as u8;
    cpu.memory[0x201] = op as u8;
    cpu.pc = 0x200;
    cpu
}

#[test]
fn fx29_stores_bcd_of_vx_at_i() {
    let mut cpu = cpu_with_op(0xF029);
    cpu.i = 0x300;
    cpu.v[0] = 0xFF; // 255
    cpu.step();
    assert_eq!(cpu.memory[0x300], 2);
    assert_eq!(cpu.memory[0x301], 5);
    assert_eq!(cpu.memory[0x302], 5);
}

#[test]
fn fx33_stores_bcd_of_memory_at_i() {
    let mut cpu = cpu_with_op(0xF033);
    cpu.i = 0x300;
    cpu.memory[0x300] = 0x2A; // 42
    cpu.step();
    assert_eq!(cpu.memory[0x300], 0);
    assert_eq!(cpu.memory[0x301], 4);
    assert_eq!(cpu.memory[0x302], 2);
}

#[test]
fn fx1a_does_not_panic() {
    let mut cpu = cpu_with_op(0xF01A);
    cpu.step();
}
