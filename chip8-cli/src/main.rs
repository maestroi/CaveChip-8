use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str =
    "Usage: chip8-cli [--frames N] [--screenshot out.ppm] [--input keys.txt] [--tui] <rom.ch8>";

struct Args {
    frames: usize,
    screenshot: Option<PathBuf>,
    input: Option<PathBuf>,
    tui: bool,
    rom: PathBuf,
}

fn parse_args() -> Result<Args, String> {
    let mut frames = 1usize;
    let mut screenshot = None;
    let mut input = None;
    let mut tui = false;
    let mut rom = None;
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--frames" => {
                frames = it
                    .next()
                    .and_then(|v| v.parse().ok())
                    .ok_or("--frames needs a number")?;
            }
            "--screenshot" => {
                screenshot = Some(PathBuf::from(it.next().ok_or("--screenshot needs a path")?));
            }
            "--input" => {
                input = Some(PathBuf::from(it.next().ok_or("--input needs a path")?));
            }
            "--tui" => tui = true,
            "-h" | "--help" => return Err(USAGE.to_string()),
            _ if a.starts_with("--") => return Err(format!("unknown flag {a}\n{USAGE}")),
            _ => {
                if rom.is_some() {
                    return Err(format!("unexpected extra arg {a}\n{USAGE}"));
                }
                rom = Some(PathBuf::from(a));
            }
        }
    }
    let rom = rom.ok_or_else(|| format!("missing ROM argument\n{USAGE}"))?;
    Ok(Args {
        frames,
        screenshot,
        input,
        tui,
        rom,
    })
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    if args.tui {
        eprintln!("--tui is not implemented yet (M1 walking skeleton: headless only)");
        return ExitCode::from(2);
    }
    let rom = match std::fs::read(&args.rom) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("cannot read ROM {:?}: {e}", args.rom);
            return ExitCode::FAILURE;
        }
    };
    let mut cpu = match chip8_core::Cpu::load(&rom) {
        Ok(c) => c,
        Err(_) => {
            eprintln!("bad ROM");
            return ExitCode::FAILURE;
        }
    };

    // Scripted input: keys.txt lines "<frame> <key>" (key 0-15).
    let mut events: Vec<(usize, usize)> = Vec::new();
    if let Some(path) = &args.input {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        for line in text.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 2 {
                if let (Ok(frame), Ok(key)) = (parts[0].parse::<usize>(), parts[1].parse::<usize>())
                {
                    if key < 16 {
                        events.push((frame, key));
                    }
                }
            }
        }
    }
    let mut keys: [bool; 16] = [false; 16];

    for frame in 0..args.frames {
        for &(f, k) in &events {
            if f == frame {
                keys[k] = true;
            }
        }
        // Step ~10 instructions per frame (headless proxy: ~60 Hz frames).
        for _ in 0..10 {
            cpu.step();
        }
        cpu.tick(16);
        cpu.keys(keys);
    }

    if let Some(path) = &args.screenshot {
        if let Err(e) = chip8_core::screenshot_ppm(cpu.display(), path) {
            eprintln!("cannot write screenshot: {e}");
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}
