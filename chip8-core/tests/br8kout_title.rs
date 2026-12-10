use chip8_core::Cpu;

fn fnv1a(bytes: &[bool]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

#[test]
fn title_screen_nonblank_and_matches_golden() {
    let rom = std::fs::read("../roms/br8kout.ch8").expect("rom present");
    let mut cpu = Cpu::new();
    cpu.load_rom(&rom);
    for _ in 0..120 {
        cpu.run_frame(500);
    }
    assert!(cpu.non_blank(), "title screen must be non-blank");
    let hash = fnv1a(&cpu.screen);
    let data = std::fs::read("../roms/br8kout-golden.ppm").expect("golden ppm present");
    let header_end = data.windows(5).position(|w| w == b"\n255\n").unwrap() + 5;
    let pix = &data[header_end..];
    let bools: Vec<bool> = (0..2048).map(|i| pix[i * 3] > 0).collect();
    assert_eq!(
        hash,
        fnv1a(&bools),
        "title frame hash != roms/br8kout-golden.ppm"
    );
    assert_eq!(hash, 0xf5a53a95f3431e66, "title frame hash mismatch");
}
