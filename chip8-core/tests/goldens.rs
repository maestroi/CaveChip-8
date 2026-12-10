use chip8_core::{Cpu, Quirks};

fn fnv1a(bytes: &[bool]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn golden_hash_from_ppm(n: u32) -> u64 {
    let path = format!("../roms/{n}-golden.ppm");
    let data = std::fs::read(&path).expect("golden ppm present");
    let header_end = data.windows(5).position(|w| w == b"\n255\n").unwrap() + 5;
    let pix = &data[header_end..];
    assert_eq!(pix.len(), 64 * 32 * 3, "golden ppm size");
    let bools: Vec<bool> = (0..2048).map(|i| pix[i * 3] > 0).collect();
    fnv1a(&bools)
}

fn run_rom(n: u32, test_suite: bool, frames: usize) -> (u64, u8, bool) {
    let roms: Vec<_> = std::fs::read_dir("../roms")
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().map(|x| x == "ch8").unwrap_or(false))
        .filter(|p| {
            let stem = p.file_stem().unwrap().to_string_lossy();
            stem.starts_with(&format!("{n}-"))
        })
        .collect();
    assert_eq!(roms.len(), 1, "expected one ROM for {n}");
    let rom = std::fs::read(&roms[0]).unwrap();
    let mut cpu = Cpu::new();
    cpu.load_rom(&rom);
    if test_suite {
        cpu.memory[0x1FF] = 1;
        cpu.quirks = Quirks::test_suite();
    }
    let mut max_sound = 0u8;
    for _ in 0..frames {
        cpu.run_frame(500);
        if cpu.sound > max_sound {
            max_sound = cpu.sound;
        }
    }
    let hash = fnv1a(&cpu.screen);
    assert_eq!(
        hash,
        golden_hash_from_ppm(n),
        "frame hash mismatch vs roms/{n}-golden.ppm"
    );
    (hash, max_sound, cpu.non_blank())
}

#[test]
fn golden_logo_1() {
    let (hash, sound, _) = run_rom(1, false, 120);
    assert_eq!(hash, 0xc5ca8a7e88b3f661);
    assert_eq!(sound, 0);
}

#[test]
fn golden_logo_2() {
    let (hash, sound, _) = run_rom(2, false, 120);
    assert_eq!(hash, 0xa48d06336f5310e5);
    assert_eq!(sound, 0);
}

#[test]
fn golden_3() {
    let (hash, _, nonblank) = run_rom(3, true, 120);
    assert_eq!(hash, 0x1f239a36809cff0a);
    assert!(nonblank);
}

#[test]
fn golden_4() {
    let (hash, _, nonblank) = run_rom(4, true, 120);
    assert_eq!(hash, 0xb78c513fd659cd44);
    assert!(nonblank);
}

#[test]
fn golden_5() {
    let (hash, _, nonblank) = run_rom(5, true, 120);
    assert_eq!(hash, 0x441378324f3d7925);
    assert!(nonblank);
}

#[test]
fn golden_6() {
    let (hash, _, nonblank) = run_rom(6, true, 120);
    assert_eq!(hash, 0x08681fb9fa8be425);
    assert!(nonblank);
}

#[test]
fn golden_7_beep_sound_state() {
    let (_, sound, nonblank) = run_rom(7, false, 120);
    assert_eq!(sound, 18);
    assert!(!nonblank, "beep final frame must be blank");
}
