use chip8_core::{Cpu, Quirks};

fn cpu_with_sprite() -> Cpu {
    let mut cpu = Cpu::new();
    cpu.memory[0x200] = 0xD0; // placeholder; op assembled per-test
    cpu.memory[0x201] = 0x00;
    cpu.pc = 0x200;
    cpu.i = 0x300;
    cpu.memory[0x300] = 0xFF; // 8-pixel row
    cpu.memory[0x301] = 0x81;
    cpu.memory[0x302] = 0xFF;
    cpu.quirks = Quirks {
        wrap_clip: true,
        ..Default::default()
    };
    cpu
}

fn op(cpu: &mut Cpu, op: u16) {
    cpu.memory[0x200] = (op >> 8) as u8;
    cpu.memory[0x201] = op as u8;
}

#[test]
fn draw_clips_at_right_edge_default() {
    let mut cpu = cpu_with_sprite();
    cpu.v[1] = 60; // vx
    cpu.v[0] = 0; // vy
    op(&mut cpu, 0xD103); // x=1, y=0, n=3
    cpu.step();
    // only cols 60-63 drawn, rows 0-2; no wrap past edge
    assert!(cpu.screen[60]);
    assert!(cpu.screen[2 * 64 + 63]);
    assert!(!cpu.screen[0]);
    assert_eq!(cpu.v[0xF], 0);
}

#[test]
fn draw_wraps_when_wrap_quirk() {
    let mut cpu = cpu_with_sprite();
    cpu.quirks = Quirks {
        wrap_clip: false,
        ..Default::default()
    };
    cpu.v[1] = 60; // vx
    cpu.v[0] = 0; // vy
    op(&mut cpu, 0xD103); // x=1, y=0, n=3
    cpu.step();
    // wraps cols 60-63 -> 0-3
    assert!(cpu.screen[0]);
    assert!(cpu.screen[2 * 64 + 3]);
}

#[test]
fn draw_xor_sets_vf_on_overlap() {
    let mut cpu = cpu_with_sprite();
    cpu.v[1] = 0; // vx
    cpu.v[0] = 0; // vy
    op(&mut cpu, 0xD103); // x=1, y=0, n=3
    cpu.step(); // draws 3x8
    cpu.pc = 0x200; // re-execute same op
    cpu.step(); // draws again -> overlap
    assert_eq!(cpu.v[0xF], 1);
}

#[test]
fn draw_no_overlap_vf_zero() {
    let mut cpu = cpu_with_sprite();
    cpu.v[1] = 0; // vx
    cpu.v[0] = 0; // vy
    op(&mut cpu, 0xD103);
    cpu.step();
    assert_eq!(cpu.v[0xF], 0);
}
