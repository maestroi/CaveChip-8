use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

fn usage() -> ! {
    eprintln!("usage: chip8-cli [--headless] [--frames N] [--screenshot out.ppm] [--keys keys.txt] [--speed N] <ROM>");
    std::process::exit(2);
}

fn parse_keys(path: &PathBuf) -> Vec<(usize, u8, bool)> {
    // keys file: lines "frame key press/release"
    let text = fs::read_to_string(path).unwrap_or_default();
    let mut events = Vec::new();
    for line in text.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 3 {
            if let (Ok(f), Ok(k)) = (parts[0].parse::<usize>(), parts[1].parse::<u8>()) {
                let press = parts[2] != "release" && parts[2] != "off";
                events.push((f, k, press));
            }
        }
    }
    events
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut headless = false;
    let mut frames: usize = 60;
    let mut screenshot: Option<PathBuf> = None;
    let mut keys_path: Option<PathBuf> = None;
    let mut speed: Option<usize> = None;
    let mut rom: Option<String> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--headless" => headless = true,
            "--frames" => {
                i += 1;
                frames = args.get(i).and_then(|s| s.parse().ok()).unwrap_or(60);
            }
            "--screenshot" => {
                i += 1;
                screenshot = args.get(i).map(PathBuf::from);
            }
            "--keys" => {
                i += 1;
                keys_path = args.get(i).map(PathBuf::from);
            }
            "--speed" => {
                i += 1;
                speed = args.get(i).and_then(|s| s.parse().ok());
            }
            "-h" | "--help" => usage(),
            s if s.starts_with('-') => usage(),
            s => rom = Some(s.to_string()),
        }
        i += 1;
    }

    let rom = match rom {
        Some(r) => r,
        None => usage(),
    };

    let data = match fs::read(&rom) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("error: cannot read ROM '{}': {}", rom, e);
            return ExitCode::from(1);
        }
    };

    let mut emu = match chip8_core::Emulator::load(&data) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("error: invalid ROM '{}': {}", rom, e);
            return ExitCode::from(1);
        }
    };
    if let Some(sp) = speed {
        emu.set_speed(sp);
    }

    let keys_file = keys_path.map(|p| parse_keys(&p)).unwrap_or_default();

    for frame in 0..frames {
        let mut keys = [false; 16];
        // apply key events for this frame: keys pressed at or before this frame stay pressed
        for &(f, k, press) in &keys_file {
            if f <= frame {
                keys[k as usize & 0xF] = press;
            }
        }
        emu.step_frame(&keys);
    }

    if headless {
        if let Some(path) = screenshot {
            let screen = emu.screen();
            let mut out = Vec::new();
            out.extend_from_slice(b"P6\n64 32\n255\n");
            for &p in &screen {
                let v = if p { 255 } else { 0 };
                out.extend_from_slice(&[v, v, v]);
            }
            if let Err(e) = fs::write(&path, &out) {
                eprintln!("error: cannot write screenshot '{}': {}", path.display(), e);
                return ExitCode::from(1);
            }
        }
        println!("{}", emu.status_line());
        return ExitCode::SUCCESS;
    }

    // non-headless: not implemented yet
    println!("{}", emu.status_line());
    ExitCode::SUCCESS
}
