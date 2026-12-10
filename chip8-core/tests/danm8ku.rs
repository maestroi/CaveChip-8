use chip8_core::Cpu;

fn fnv1a(bytes: &[bool]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

const GOLDEN_HASH: u64 = 0x1b1d9864d950c6e5;

#[test]
fn danm8ku_frame_matches_golden() {
    let rom = std::fs::read("../roms/danm8ku.ch8").expect("rom present");
    let mut cpu = Cpu::new();
    cpu.load_rom(&rom);
    for _ in 0..60 {
        cpu.run_frame(500);
    }
    assert!(cpu.non_blank(), "frame must be non-blank");
    let hash = fnv1a(&cpu.screen);
    let data = std::fs::read("../roms/danm8ku-golden.ppm").expect("golden ppm present");
    let header_end = data.windows(5).position(|w| w == b"\n255\n").unwrap() + 5;
    let pix = &data[header_end..];
    assert_eq!(pix.len(), 64 * 32 * 3, "golden ppm size");
    let bools: Vec<bool> = (0..2048).map(|i| pix[i * 3] > 0).collect();
    assert_eq!(hash, fnv1a(&bools), "frame hash != roms/danm8ku-golden.ppm");
    assert_eq!(hash, GOLDEN_HASH, "frame hash mismatch");
}
