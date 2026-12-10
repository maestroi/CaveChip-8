use chip8_core::Cpu;

fn cpu_with_op(op: u16) -> Cpu {
    let mut cpu = Cpu::new();
    cpu.memory[0x200] = (op >> 8) as u8;
    cpu.memory[0x201] = op as u8;
    cpu.pc = 0x200;
    cpu
}

#[test]
fn fx1a_key_press_is_unimplemented_arm() {
    let mut cpu = cpu_with_op(0xF01A);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| cpu.step()));
    assert!(r.is_err(), "FX1A should hit the unimplemented arm");
}

#[test]
fn unknown_opcode_hits_unimplemented_arm() {
    let mut cpu = cpu_with_op(0x0FFFu16);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| cpu.step()));
    assert!(
        r.is_err(),
        "unknown opcode should hit the unimplemented arm"
    );
}

#[test]
fn cpu_constructs() {
    let cpu = Cpu::new();
    assert_eq!(cpu.pc, 0x200);
    assert!(!cpu.halted);
    assert!(!cpu.non_blank());
}
