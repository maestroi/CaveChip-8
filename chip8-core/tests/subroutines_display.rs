use chip8_core::{Chip8, Config};

fn build_rom(ops: &[u16]) -> Vec<u8> {
    let mut v = Vec::new();
    for op in ops {
        v.push((op >> 8) as u8);
        v.push((op & 0xff) as u8);
    }
    v
}

#[test]
fn call_pushes_return_and_return_jumps_back() {
    // 0x1204: call 0x204; 0x6001: V0=1 (subroutine at 0x204); 0x00EE: RET
    // 0x200: CALL 0x204 -> 0x204 executes, returns to 0x202
    let rom = build_rom(&[0x1208, 0x00EE, 0x0000, 0x0000, 0x6001, 0x00EE]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step(); // call 0x204
    assert_eq!(chip.pc(), 0x208);
    chip.step(); // V0 = 1
    assert_eq!(chip.v(0), 1);
    chip.step(); // return
    assert_eq!(chip.pc(), 0x202);
}

#[test]
fn return_with_empty_stack_falls_through() {
    let rom = build_rom(&[0x00EE]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    chip.step();
    assert_eq!(chip.pc(), 0x202);
}

#[test]
fn display_clips_at_right_edge_when_clip_enabled() {
    // V0=62, V1=0, sprite 1 row 0xF0 at 0x208, 0xD011
    // clip: pixels at x=62,63 drawn; x=64,65 (wrap would draw 0,1) clipped away
    let mut rom = build_rom(&[0x603E, 0x6100, 0xA208, 0xD011]);
    rom.extend_from_slice(&[0xF0]);
    let mut chip = Chip8::new(&rom, Config { clip_display: true, ..Default::default() }).unwrap();
    for _ in 0..4 {
        chip.step();
    }
    let s = chip.screen();
    assert_eq!(s[62], 1);
    assert_eq!(s[63], 1);
    assert_eq!(s[0], 0);
    assert_eq!(s[1], 0);
    assert_eq!(s[2], 0);
}

#[test]
fn display_wraps_at_right_edge_by_default() {
    let mut rom = build_rom(&[0x603E, 0x6100, 0xA208, 0xD011]);
    rom.extend_from_slice(&[0xF0]);
    let mut chip = Chip8::new(&rom, Config::default()).unwrap();
    for _ in 0..4 {
        chip.step();
    }
    let s = chip.screen();
    assert_eq!(s[62], 1);
    assert_eq!(s[63], 1);
    assert_eq!(s[0], 1);
    assert_eq!(s[1], 1);
}

#[test]
fn display_clips_at_bottom_edge_when_clip_enabled() {
    // V0=0, V1=31, 2-row sprite 0xFF,0xFF at 0x208: row 1 at y=32 clipped
    let mut rom = build_rom(&[0x6000, 0x611F, 0xA208, 0xD012]);
    rom.extend_from_slice(&[0xFF, 0xFF]);
    let mut chip = Chip8::new(&rom, Config { clip_display: true, ..Default::default() }).unwrap();
    for _ in 0..4 {
        chip.step();
    }
    let s = chip.screen();
    for (x, &px) in s[31 * 64..31 * 64 + 8].iter().enumerate() {
        assert_eq!(px, 1, "pixel ({x},31)");
    }
    for (x, &px) in s[0..8].iter().enumerate() {
        assert_eq!(px, 0, "pixel ({x},0) must stay clipped");
    }
}
