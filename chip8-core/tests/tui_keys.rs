//! TUI key-drain: R/A hold left (keys[7]), S/D hold right (keys[9]); other bytes ignored.
use chip8_core::Cpu;

#[test]
fn r_and_a_hold_left() {
    let mut cpu = Cpu::new();
    assert!(!cpu.handle_tui_byte(b'R'));
    assert!(cpu.keys[7]);
    assert!(!cpu.keys[9]);
    let mut cpu = Cpu::new();
    assert!(!cpu.handle_tui_byte(b'A'));
    assert!(cpu.keys[7]);
    assert!(!cpu.keys[9]);
}

#[test]
fn s_and_d_hold_right() {
    let mut cpu = Cpu::new();
    assert!(!cpu.handle_tui_byte(b'S'));
    assert!(cpu.keys[9]);
    assert!(!cpu.keys[7]);
    let mut cpu = Cpu::new();
    assert!(!cpu.handle_tui_byte(b'D'));
    assert!(cpu.keys[9]);
    assert!(!cpu.keys[7]);
}

#[test]
fn hold_on_press_not_toggle() {
    let mut cpu = Cpu::new();
    cpu.handle_tui_byte(b'R');
    cpu.handle_tui_byte(b'R');
    assert!(cpu.keys[7]); // still held, not toggled off
    cpu.handle_tui_byte(b'S');
    cpu.handle_tui_byte(b'S');
    assert!(cpu.keys[9]);
}

#[test]
fn other_bytes_ignored() {
    let mut cpu = Cpu::new();
    cpu.handle_tui_byte(b'X');
    cpu.handle_tui_byte(b'1');
    cpu.handle_tui_byte(b' ');
    assert!(cpu.keys.iter().all(|&k| !k));
}

#[test]
fn esc_returns_true_and_does_not_set_keys() {
    let mut cpu = Cpu::new();
    assert!(cpu.handle_tui_byte(0x1b));
    assert!(cpu.keys.iter().all(|&k| !k));
}

#[test]
fn opposite_direction_releases_other_key() {
    let mut cpu = Cpu::new();
    cpu.handle_tui_byte(b'R');
    assert!(cpu.keys[7] && !cpu.keys[9]);
    cpu.handle_tui_byte(b'S');
    assert!(cpu.keys[9] && !cpu.keys[7]);
    cpu.handle_tui_byte(b'R');
    assert!(cpu.keys[7] && !cpu.keys[9]);
}
