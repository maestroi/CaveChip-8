use chip8_core::Cpu;

fn fnv1a(bytes: &[bool]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

const TITLE_HASH: u64 = 0xf5a53a95f3431e66;
const GAMEPLAY_HASH: u64 = 0xdf7f0bc36d43136;

#[test]
fn gameplay_frame_differs_from_title_and_matches_golden() {
    let rom = std::fs::read("../roms/br8kout.ch8").expect("rom present");
    let mut cpu = Cpu::new();
    cpu.load_rom(&rom);
    // scripted moves + a shot (same keys.txt the CLI uses)
    let events = [
        (5usize, 7u8, true),
        (40, 7, false),
        (50, 9, true),
        (60, 9, false),
    ];
    for frame in 0..200usize {
        for &(f, k, down) in &events {
            if f == frame {
                cpu.keys[k as usize] = down;
            }
        }
        cpu.run_frame(500);
    }
    assert!(cpu.non_blank(), "gameplay frame must be non-blank");
    let hash = fnv1a(&cpu.screen);
    let data = std::fs::read("../roms/br8kout-gameplay.ppm").expect("golden ppm present");
    let header_end = data.windows(5).position(|w| w == b"\n255\n").unwrap() + 5;
    let pix = &data[header_end..];
    let bools: Vec<bool> = (0..2048).map(|i| pix[i * 3] > 0).collect();
    assert_eq!(
        hash,
        fnv1a(&bools),
        "gameplay frame hash != roms/br8kout-gameplay.ppm"
    );
    assert_eq!(hash, GAMEPLAY_HASH, "gameplay frame hash mismatch");
    assert_ne!(hash, TITLE_HASH, "gameplay frame must differ from title");
}
