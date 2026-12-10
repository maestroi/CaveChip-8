use chip8_core::{Chip8, Config};
use std::time::Duration;

fn build_rom(ops: &[u16]) -> Vec<u8> {
    let mut v = Vec::new();
    for op in ops {
        v.push((op >> 8) as u8);
        v.push((op & 0xff) as u8);
    }
    v
}

#[test]
fn set_delay_timer_and_read_it_back() {
    // V0=0x2A, 0xF015 -> delay_timer=0x2A; then 0xF007 -> V0 = 0x2A
    let rom = build_rom(&[0x602A, 0xF015, 0xF007]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    chip.step();
    assert_eq!(chip.delay_timer(), 0x2A);
    chip.step();
    assert_eq!(chip.v(0), 0x2A);
}

#[test]
fn tick_timers_decrements_at_60hz() {
    let rom = build_rom(&[0x602A, 0xF015]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    chip.step();
    assert_eq!(chip.delay_timer(), 0x2A);
    chip.tick_timers(Duration::from_nanos(1_000_000_000 / 60));
    assert_eq!(chip.delay_timer(), 0x29);
    chip.tick_timers(Duration::from_nanos(2 * 1_000_000_000 / 60));
    assert_eq!(chip.delay_timer(), 0x27);
    chip.tick_timers(Duration::from_millis(1));
    assert_eq!(chip.delay_timer(), 0x27);
}

#[test]
fn tick_timers_floors_at_zero() {
    let rom = build_rom(&[0x6001, 0xF015]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    chip.step();
    chip.tick_timers(Duration::from_nanos(5 * 1_000_000_000 / 60));
    assert_eq!(chip.delay_timer(), 0);
}

#[test]
fn store_load_registers_keep_index_unchanged() {
    // I=0x300, V0=0x11, V1=0x12, V2=0x13; 0xF255 stores; 0xF265 loads back.
    let rom = build_rom(&[0xA300, 0x6011, 0x6112, 0x6213, 0xF255, 0xF265]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    for _ in 0..6 {
        chip.step();
    }
    assert_eq!(chip.i(), 0x300);
    assert_eq!(chip.mem(0x300), 0x11);
    assert_eq!(chip.mem(0x301), 0x12);
    assert_eq!(chip.mem(0x302), 0x13);
    assert_eq!(chip.v(0), 0x11);
    assert_eq!(chip.v(1), 0x12);
    assert_eq!(chip.v(2), 0x13);
}

#[test]
fn store_load_increment_quirk() {
    let rom = build_rom(&[0xA300, 0x6011, 0x6112, 0x6213, 0xF255, 0xF265]);
    let mut chip = Chip8::new(&rom, Config { load_store_incr: true, ..Default::default() }).unwrap();
    for _ in 0..6 {
        chip.step();
    }
    assert_eq!(chip.i(), 0x306, "I incremented by X+1 per instruction (quirk)");
    assert_eq!(chip.mem(0x300), 0x11);
    assert_eq!(chip.mem(0x302), 0x13);
}
