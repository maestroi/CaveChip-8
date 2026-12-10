use chip8_core::{Cpu, Quirks};

fn cpu_with_op(op: u16) -> Cpu {
    let mut cpu = Cpu::new();
    cpu.memory[0x200] = (op >> 8) as u8;
    cpu.memory[0x201] = op as u8;
    cpu.pc = 0x200;
    cpu
}

#[test]
fn jp_sets_pc() {
    let mut cpu = cpu_with_op(0x12AB);
    cpu.step();
    assert_eq!(cpu.pc, 0x2AB);
}

#[test]
fn jump_with_offset_uses_v0() {
    let mut cpu = cpu_with_op(0xB012);
    cpu.v[0] = 0x10;
    cpu.step();
    assert_eq!(cpu.pc, 0x10 + 0x012);
}

#[test]
fn jump_with_offset_quirk_uses_pc_plus_nnn() {
    let mut cpu = cpu_with_op(0xB012);
    cpu.v[0] = 0x10;
    cpu.quirks.jump_with_offset = true;
    cpu.step();
    // pc advanced by 2 after fetch (0x202), then + nnn (0x012)
    assert_eq!(cpu.pc, 0x202 + 0x012);
}

#[test]
fn jp_zero_sets_pc_zero() {
    let mut cpu = cpu_with_op(0x1000);
    cpu.step();
    assert_eq!(cpu.pc, 0x000);
}

#[test]
fn default_quirks_no_offset_mode() {
    let cpu = Cpu::new();
    assert!(!cpu.quirks.jump_with_offset);
    let _ = Quirks::default();
}
