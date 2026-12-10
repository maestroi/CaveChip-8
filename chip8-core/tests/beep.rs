use chip8_core::Cpu;

#[test]
fn beep_rom_sets_sound_timer_without_drawing() {
    let rom = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../roms/7-beep.ch8");
    let bytes = std::fs::read(rom).unwrap();
    let mut cpu = Cpu::new();
    cpu.load_rom(&bytes);
    let mut max_sound = 0u8;
    for _ in 0..120 {
        cpu.run_frame(500);
        if cpu.sound > max_sound {
            max_sound = cpu.sound;
        }
    }
    assert!(max_sound > 0, "beep ROM must set the sound timer");
    assert!(!cpu.non_blank(), "final frame must be blank");
}
