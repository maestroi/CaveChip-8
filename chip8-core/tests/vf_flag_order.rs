use chip8_core::Cpu;

fn cpu_with_op(op: u16) -> Cpu {
    let mut cpu = Cpu::new();
    cpu.memory[0x200] = (op >> 8) as u8;
    cpu.memory[0x201] = op as u8;
    cpu.pc = 0x200;
    cpu
}

fn run(op: u16, v: [u8; 16]) -> Cpu {
    let mut cpu = cpu_with_op(op);
    cpu.v = v;
    cpu.step();
    cpu
}

#[test]
fn add_x_eq_f_no_carry() {
    let mut v = [0u8; 16];
    v[0xF] = 254;
    v[0] = 1;
    let cpu = run(0x8F04, v); // 8xy4, x=0xF, y=0
    assert_eq!(cpu.v[0xF], 0, "flag must survive X=F (254+1=255, no carry)");
}

#[test]
fn add_x_eq_f_carry() {
    let mut v = [0u8; 16];
    v[0xF] = 255;
    v[0] = 1;
    let cpu = run(0x8F04, v);
    assert_eq!(cpu.v[0xF], 1, "flag must survive X=F (255+1=256, carry)");
}

#[test]
fn sub_x_eq_f_no_borrow() {
    let mut v = [0u8; 16];
    v[0xF] = 254;
    v[0] = 1;
    let cpu = run(0x8F05, v); // 8xy5, x=0xF, y=0
    assert_eq!(cpu.v[0xF], 1, "flag must survive X=F (254-1, no borrow)");
}

#[test]
fn sub_y_x_eq_f_no_borrow_flag() {
    let mut v = [0u8; 16];
    v[0xF] = 254;
    v[0] = 1;
    let cpu = run(0x8F07, v); // 8xy7, x=0xF, y=0 (y>=x false)
    assert_eq!(cpu.v[0xF], 0, "flag must survive X=F (1-254, borrow)");
}
