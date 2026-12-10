use chip8_core::Cpu;

fn cpu_with_op(op: u16) -> Cpu {
    let mut cpu = Cpu::new();
    cpu.memory[0x200] = (op >> 8) as u8;
    cpu.memory[0x201] = op as u8;
    cpu.pc = 0x200;
    cpu
}

#[test]
fn fx07_reads_delay_into_vx() {
    let mut cpu = cpu_with_op(0xF007);
    cpu.delay = 42;
    cpu.step();
    assert_eq!(cpu.v[0], 42);
}

#[test]
fn fx15_writes_delay_from_vx() {
    let mut cpu = cpu_with_op(0xF015);
    cpu.v[0] = 42;
    cpu.step();
    assert_eq!(cpu.delay, 42);
}

#[test]
fn fx18_writes_sound_from_vx() {
    let mut cpu = cpu_with_op(0xF018);
    cpu.v[0] = 42;
    cpu.step();
    assert_eq!(cpu.sound, 42);
}

#[test]
fn fx1e_adds_to_delay_with_wrap() {
    let mut cpu = cpu_with_op(0xF01E);
    cpu.delay = 200;
    cpu.v[0] = 100; // 200+100 = 300 wraps to 44
    cpu.step();
    assert_eq!(cpu.delay, 44);
}

#[test]
fn fx1f_adds_to_sound_with_wrap() {
    let mut cpu = cpu_with_op(0xF01F);
    cpu.sound = 200;
    cpu.v[0] = 100;
    cpu.step();
    assert_eq!(cpu.sound, 44);
}

#[test]
fn tick_timers_decrements_and_floors_at_zero() {
    let mut cpu = Cpu::new();
    cpu.delay = 2;
    cpu.sound = 1;
    cpu.tick_timers();
    assert_eq!(cpu.delay, 1);
    assert_eq!(cpu.sound, 0);
    cpu.tick_timers();
    assert_eq!(cpu.delay, 0);
    assert_eq!(cpu.sound, 0);
}
