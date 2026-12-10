use chip8_core::Cpu;

fn nonblank(screen: &[bool]) -> usize {
    screen.iter().filter(|&&b| b).count()
}

#[test]
fn title_screen_nonblank_wall_floor() {
    let rom = std::fs::read("../roms/br8kout.ch8").expect("rom present");
    let mut cpu = Cpu::new();
    cpu.load_rom(&rom);
    for _ in 0..120 {
        cpu.run_frame(500);
    }
    let n = nonblank(&cpu.screen);
    assert!(cpu.non_blank(), "title screen must be non-blank");
    assert!(
        n >= 293,
        "title wall px floor must not shrink: {n} < 13 (293/2048 measured @120f)"
    );
}
