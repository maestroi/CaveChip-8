use chip8_core::Emulator;

fn rom(bytes: &[u8]) -> Vec<u8> {
    bytes.to_vec()
}

#[test]
fn load_validates_and_rejects_empty() {
    assert!(Emulator::load(&[]).is_err());
    let big = vec![0u8; 0x2000];
    assert!(Emulator::load(&big).is_err());
}

#[test]
fn step_frame_updates_screen() {
    // LD I, 0x300 (0xA3 0x00); DRAW V1, V0, 1px (0xD1 0x01); sprite at 0x300.
    let mut rom = vec![0u8; 0x104];
    rom[0..4].copy_from_slice(&[0xA3, 0x00, 0xD1, 0x01]);
    rom[0x100] = 0xFF;
    let mut e = Emulator::load(&rom).unwrap();
    e.step_frame(&[false; 16]);
    assert!(e.screen().iter().any(|&p| p));
}

#[test]
fn timers_tick_once_per_frame() {
    // LD V0=10; LD DELAY V0; LD V0=15; LD SOUND V0
    let code = [0x60, 0x0A, 0xF0, 0x15, 0x60, 0x0F, 0xF0, 0x18];
    let mut e = Emulator::load(&rom(&code)).unwrap();
    e.step_frame(&[false; 16]);
    assert_eq!(e.delay_timer(), 9);
    assert_eq!(e.sound_timer(), 14);
}
