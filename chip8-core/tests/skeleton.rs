use chip8_core::{Chip8, Config, Key};

#[test]
fn load_step_clear_screen() {
    let rom = [0x00, 0xE0]; // 0x00E0: CLS
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    assert_eq!(chip.screen().len(), 64 * 32);
    assert!(chip.screen().iter().all(|&p| p == 0));
}

#[test]
fn return_with_empty_stack_does_not_panic() {
    let rom = [0x00, 0xEE]; // 0x00EE: RET
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    assert_eq!(chip.screen().len(), 64 * 32);
}

#[test]
fn key_latch_press_release() {
    let rom = [0x00, 0xE0];
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    assert!(!chip.key_pressed(Key::N0));
    chip.key_press(Key::N0);
    assert!(chip.key_pressed(Key::N0));
    chip.key_release(Key::N0);
    assert!(!chip.key_pressed(Key::N0));
}
