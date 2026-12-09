use std::env;
use std::fs;
use std::process::ExitCode;

fn usage() -> ! {
    eprintln!("usage: chip8-cli --frames N --screenshot out.ppm <rom>");
    std::process::exit(2);
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut frames: Option<usize> = None;
    let mut screenshot: Option<String> = None;
    let mut rom: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--frames" => {
                i += 1;
                frames = args.get(i).map(|s| s.parse().unwrap());
            }
            "--screenshot" => {
                i += 1;
                screenshot = args.get(i).cloned();
            }
            s if !s.starts_with("--") => {
                rom = Some(s.to_string());
            }
            _ => usage(),
        }
        i += 1;
    }
    let (frames, screenshot, rom) = match (frames, screenshot, rom) {
        (Some(f), Some(s), Some(r)) => (f, s, r),
        _ => usage(),
    };

    let rom_bytes = fs::read(&rom).unwrap_or_else(|e| {
        eprintln!("rom: {e}");
        std::process::exit(2)
    });
    let mut cpu = chip8_core::Cpu::new();
    cpu.load_rom(&rom_bytes);
    for _ in 0..frames {
        cpu.run_frame(500);
    }

    let mut ppm = "P6\n64 32\n255\n".to_string().into_bytes();
    for y in 0..32 {
        for x in 0..64 {
            let on = cpu.screen[y * 64 + x];
            let (r, g, b) = if on { (255, 255, 255) } else { (0, 0, 0) };
            ppm.extend_from_slice(&[r, g, b]);
        }
    }
    fs::write(&screenshot, ppm).unwrap_or_else(|e| {
        eprintln!("write: {e}");
        std::process::exit(2)
    });
    if !cpu.non_blank() {
        eprintln!("frame is blank");
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}
