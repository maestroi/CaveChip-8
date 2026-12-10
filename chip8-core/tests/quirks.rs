use chip8_core::{Cpu, Quirks};

fn cpu_with_op(op: u16) -> Cpu {
    let mut cpu = Cpu::new();
    cpu.memory[0x200] = (op >> 8) as u8;
    cpu.memory[0x201] = op as u8;
    cpu.pc = 0x200;
    cpu
}

#[test]
fn test_suite_quirks_are_all_off() {
    let q = Quirks::test_suite();
    assert!(!q.shift_reset_vf);
    assert!(!q.shift_v_x_only);
    assert!(!q.load_store_increment);
    assert!(!q.jump_with_offset);
    assert!(!q.vf_reset_on_logic);
    assert!(!q.wrap_clip);
}

#[test]
fn shift_right_uses_vy_into_vx_by_default() {
    let mut cpu = cpu_with_op(0x8006); // x=0, y=0 -> v0 = v0 >> 1 (quirk off)
    cpu.quirks = Quirks::test_suite();
    cpu.v[1] = 0x42; // v1 (y=1)
    cpu.memory[0x200] = (0x8016 >> 8) as u8; // 0x8016: x=0, y=1, shift right
    cpu.memory[0x201] = 0x16;
    cpu.v[0] = 0x99;
    cpu.step();
    // default: v0 = v1 >> 1 = 0x21
    assert_eq!(cpu.v[0], 0x21);
    assert_eq!(cpu.v[0xF], 0); // bit shifted out of v1? default quirk: vF = bit from v1
}

#[test]
fn shift_right_quirk_operates_on_vx_only() {
    let mut cpu = cpu_with_op(0x8016); // x=0, y=1
    cpu.quirks = Quirks::test_suite();
    cpu.quirks.shift_v_x_only = true;
    cpu.v[0] = 0x42; // v0 (shifted)
    cpu.v[1] = 0x99; // v1 (ignored)
    cpu.step();
    assert_eq!(cpu.v[0], 0x21);
    assert_eq!(cpu.v[0xF], 0); // bit shifted out of v0 = 0
}

#[test]
fn logic_ops_reset_vf_with_quirk() {
    let mut cpu = cpu_with_op(0x8011); // v0 |= v1
    cpu.quirks = Quirks::test_suite();
    cpu.quirks.vf_reset_on_logic = true;
    cpu.v[0xF] = 1;
    cpu.v[0] = 0x11;
    cpu.v[1] = 0x22;
    cpu.step();
    assert_eq!(cpu.v[0], 0x33);
    assert_eq!(cpu.v[0xF], 0);
}

#[test]
fn logic_ops_do_not_reset_vf_by_default() {
    let mut cpu = cpu_with_op(0x8011);
    cpu.quirks = Quirks::test_suite();
    cpu.v[0xF] = 1;
    cpu.v[0] = 0x11;
    cpu.v[1] = 0x22;
    cpu.step();
    assert_eq!(cpu.v[0], 0x33);
    assert_eq!(cpu.v[0xF], 1);
}
