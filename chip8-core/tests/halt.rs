use chip8_core::Cpu;

#[test]
fn opcode_0000_halts() {
    let mut cpu = Cpu::new();
    cpu.memory[0x200] = 0x00;
    cpu.memory[0x201] = 0x00;
    cpu.pc = 0x200;
    cpu.step();
    assert!(cpu.halted);
}
