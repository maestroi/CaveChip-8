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
fn or_opcode_sets_result() {
    let mut v = [0u8; 16];
    v[0] = 0x0F;
    v[1] = 0xF0;
    let cpu = run(0x8011, v);
    assert_eq!(cpu.v[0], 0xFF);
}

#[test]
fn and_opcode_sets_result() {
    let mut v = [0u8; 16];
    v[0] = 0xF0;
    v[1] = 0x0F;
    let cpu = run(0x8012, v);
    assert_eq!(cpu.v[0], 0x00);
}

#[test]
fn xor_opcode_sets_result() {
    let mut v = [0u8; 16];
    v[0] = 0xFF;
    v[1] = 0x0F;
    let cpu = run(0x8013, v);
    assert_eq!(cpu.v[0], 0xF0);
}

#[test]
fn add_opcode_sets_carry() {
    let mut v = [0u8; 16];
    v[0] = 0xFF;
    v[1] = 0x01;
    let cpu = run(0x8014, v);
    assert_eq!(cpu.v[0], 0x00);
    assert_eq!(cpu.v[0xF], 1);
}

#[test]
fn add_opcode_no_carry() {
    let mut v = [0u8; 16];
    v[0] = 0x01;
    v[1] = 0x02;
    let cpu = run(0x8014, v);
    assert_eq!(cpu.v[0], 0x03);
    assert_eq!(cpu.v[0xF], 0);
}

#[test]
fn sub_opcode_sets_borrow() {
    let mut v = [0u8; 16];
    v[0] = 0x01;
    v[1] = 0x02;
    let cpu = run(0x8015, v);
    assert_eq!(cpu.v[0], 0xFF);
    assert_eq!(cpu.v[0xF], 0);
}

#[test]
fn sub_opcode_no_borrow() {
    let mut v = [0u8; 16];
    v[0] = 0x02;
    v[1] = 0x01;
    let cpu = run(0x8015, v);
    assert_eq!(cpu.v[0], 0x01);
    assert_eq!(cpu.v[0xF], 1);
}

#[test]
fn shift_right_sets_vf_and_shifts() {
    let mut v = [0u8; 16];
    v[0] = 0x80;
    let cpu = run(0x8016, v);
    assert_eq!(cpu.v[0], 0x40);
    assert_eq!(cpu.v[0xF], 0);
    let mut v = [0u8; 16];
    v[0] = 0x01;
    let cpu = run(0x8016, v);
    assert_eq!(cpu.v[0], 0x00);
    assert_eq!(cpu.v[0xF], 1);
}

#[test]
fn shift_left_sets_vf_and_shifts() {
    let mut v = [0u8; 16];
    v[0] = 0x01;
    let cpu = run(0x801E, v);
    assert_eq!(cpu.v[0], 0x02);
    assert_eq!(cpu.v[0xF], 0);
    let mut v = [0u8; 16];
    v[0] = 0x80;
    let cpu = run(0x801E, v);
    assert_eq!(cpu.v[0], 0x00);
    assert_eq!(cpu.v[0xF], 1);
}

#[test]
fn sub_x_from_y_sets_result_and_vf() {
    let mut v = [0u8; 16];
    v[0] = 0x01;
    v[1] = 0x03;
    let cpu = run(0x8017, v);
    assert_eq!(cpu.v[0], 0x02);
    assert_eq!(cpu.v[0xF], 1);
    let mut v = [0u8; 16];
    v[0] = 0x03;
    v[1] = 0x01;
    let cpu = run(0x8017, v);
    assert_eq!(cpu.v[0], 0xFE);
    assert_eq!(cpu.v[0xF], 0);
}

#[test]
fn skip_if_equal_skips() {
    let mut v = [0u8; 16];
    v[0] = 0x07;
    v[1] = 0x07;
    let cpu = run(0x5010, v);
    assert_eq!(cpu.pc, 0x204);
}

#[test]
fn skip_if_not_equal_does_not_skip() {
    let mut v = [0u8; 16];
    v[0] = 0x07;
    v[1] = 0x08;
    let cpu = run(0x5010, v);
    assert_eq!(cpu.pc, 0x202);
}

#[test]
fn skip_if_not_equal_9000_skips() {
    let mut v = [0u8; 16];
    v[0] = 0x07;
    v[1] = 0x08;
    let cpu = run(0x9010, v);
    assert_eq!(cpu.pc, 0x204);
}

#[test]
fn skip_if_equal_9000_does_not_skip() {
    let mut v = [0u8; 16];
    v[0] = 0x07;
    v[1] = 0x07;
    let cpu = run(0x9010, v);
    assert_eq!(cpu.pc, 0x202);
}

#[test]
fn skip_if_equal_3000_skips() {
    let mut v = [0u8; 16];
    v[0] = 0x09;
    let cpu = run(0x3009, v);
    assert_eq!(cpu.pc, 0x204);
}

#[test]
fn skip_if_not_equal_4000_skips() {
    let mut v = [0u8; 16];
    v[0] = 0x09;
    let cpu = run(0x4009, v);
    assert_eq!(cpu.pc, 0x202);
}
