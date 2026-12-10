use chip8_core::Cpu;

fn nonblank(screen: &[bool]) -> usize {
    screen.iter().filter(|&&b| b).count()
}

fn title_hash() -> u64 {
    let rom = std::fs::read("../roms/br8kout.ch8").expect("rom present");
    let mut cpu = Cpu::new();
    cpu.load_rom(&rom);
    for _ in 0..120 {
        cpu.run_frame(500);
    }
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in cpu.screen.iter() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

#[test]
fn gameplay_frame_differs_and_wall_floor() {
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
    let n = nonblank(&cpu.screen);
    assert!(cpu.non_blank(), "gameplay frame must be non-blank");
    assert!(
        n >= 295,
        "gameplay wall px floor must not shrink: {n} < 295 (295/2048 measured @200f)"
    );
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in cpu.screen.iter() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    assert_ne!(h, title_hash(), "gameplay frame must differ from title");
}
