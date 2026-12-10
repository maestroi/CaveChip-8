//! Full standard CHIP-8 layout: 1-4 -> 0-3, Q-W-E-R -> 4-7, A-S-D-F -> 8-11, Z-X-C-V -> 12-15.
use chip8_core::Cpu;

#[test]
fn full_layout_maps_every_key() {
    let map: [(u8, usize); 16] = [
        (b'1', 0),
        (b'2', 1),
        (b'3', 2),
        (b'4', 3),
        (b'Q', 4),
        (b'W', 5),
        (b'E', 6),
        (b'R', 7),
        (b'A', 8),
        (b'S', 9),
        (b'D', 10),
        (b'F', 11),
        (b'Z', 12),
        (b'X', 13),
        (b'C', 14),
        (b'V', 15),
    ];
    for (byte, key) in map {
        let mut cpu = Cpu::new();
        assert!(!cpu.handle_tui_byte(byte));
        assert!(cpu.keys[key], "byte {:?} should set keys[{}]", byte, key);
    }
}

#[test]
fn lowercase_also_maps() {
    let mut cpu = Cpu::new();
    cpu.handle_tui_byte(b'q');
    assert!(cpu.keys[4]);
}

#[test]
fn r_s_paddle_semantics_kept_full_layout() {
    let mut cpu = Cpu::new();
    cpu.handle_tui_byte(b'R');
    assert!(cpu.keys[7] && !cpu.keys[9]);
    cpu.handle_tui_byte(b'S');
    assert!(cpu.keys[9] && !cpu.keys[7]);
}
