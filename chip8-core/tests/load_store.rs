use chip8_core::Cpu;

fn cpu_with_op(op: u16) -> Cpu {
    let mut cpu = Cpu::new();
    cpu.memory[0x200] = (op >> 8) as u8;
    cpu.memory[0x201] = op as u8;
    cpu.pc = 0x200;
    cpu
}

#[test]
fn load_immediate_sets_register() {
    let mut cpu = cpu_with_op(0x601A);
    cpu.step();
    assert_eq!(cpu.v[0], 0x1A);
}

#[test]
fn load_register_copies_vy_into_vx() {
    let mut cpu = cpu_with_op(0x8010);
    cpu.v[0] = 0x11;
    cpu.v[1] = 0x22;
    cpu.step();
    assert_eq!(cpu.v[0], 0x22);
}

#[test]
fn store_register_writes_memory_at_i() {
    let mut cpu = cpu_with_op(0xF055);
    cpu.i = 0x300;
    cpu.v[0] = 0xAB;
    cpu.step();
    assert_eq!(cpu.memory[0x300], 0xAB);
}

#[test]
fn load_register_from_memory_reads_at_i() {
    let mut cpu = cpu_with_op(0xF065);
    cpu.i = 0x300;
    cpu.memory[0x300] = 0xCD;
    cpu.step();
    assert_eq!(cpu.v[0], 0xCD);
}

#[test]
fn store_register_increments_i_with_quirk() {
    let mut cpu = cpu_with_op(0xF055);
    cpu.quirks.load_store_increment = true;
    cpu.i = 0x300;
    cpu.v[0] = 0xAB;
    cpu.step();
    assert_eq!(cpu.i, 0x301);
}

#[test]
fn load_register_increments_i_with_quirk() {
    let mut cpu = cpu_with_op(0xF065);
    cpu.quirks.load_store_increment = true;
    cpu.i = 0x300;
    cpu.memory[0x300] = 0xCD;
    cpu.step();
    assert_eq!(cpu.i, 0x301);
}

#[test]
fn store_register_does_not_increment_i_without_quirk() {
    let mut cpu = cpu_with_op(0xF055);
    cpu.i = 0x300;
    cpu.v[0] = 0xAB;
    cpu.step();
    assert_eq!(cpu.i, 0x300);
}
