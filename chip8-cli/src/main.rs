use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "\
Usage: chip8-cli [OPTIONS] ROM

Options:
  --tui                      Run in terminal UI
  --frames N                 Run N frames then stop
  --screenshot out.ppm       Write final screen as PPM
  --input keys.txt           Scripted key input (\"frame key press|release\")
  --help                     Print this help

Example: chip8-cli --frames 20 --screenshot out.ppm roms/2-ibm-logo.ch8";

fn parse_args(args: &[String]) -> Result<Parsed, String> {
    let mut frames: Option<u32> = None;
    let mut screenshot: Option<std::path::PathBuf> = None;
    let mut input: Option<std::path::PathBuf> = None;
    let mut tui = false;
    let mut rom: Option<std::path::PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        match a.as_str() {
            "--help" | "-h" => return Err("help".to_string()),
            "--tui" => tui = true,
            "--frames" => {
                i += 1;
                let v = args.get(i).ok_or("--frames needs a value")?;
                frames = Some(v.parse().map_err(|_| "--frames: invalid number")?);
            }
            "--screenshot" => {
                i += 1;
                let v = args.get(i).ok_or("--screenshot needs a value")?;
                screenshot = Some(v.into());
            }
            "--input" => {
                i += 1;
                let v = args.get(i).ok_or("--input needs a value")?;
                input = Some(v.into());
            }
            _ if a.starts_with("--") => return Err(format!("unknown flag: {a}")),
            _ => {
                if rom.is_some() {
                    return Err(format!("unexpected extra argument: {a}"));
                }
                rom = Some(a.into());
            }
        }
        i += 1;
    }
    if rom.is_none() {
        return Err("missing ROM".to_string());
    }
    if tui {
        return Err("tui".to_string());
    }
    Ok(Parsed {
        frames,
        screenshot,
        input,
        tui,
    })
}

struct Parsed {
    frames: Option<u32>,
    screenshot: Option<std::path::PathBuf>,
    input: Option<std::path::PathBuf>,
    #[allow(dead_code)]
    tui: bool,
}

fn parse_key(s: &str) -> Option<chip8_core::Key> {
    let n = u8::from_str_radix(s, 16).ok()?;
    match n {
        0 => Some(chip8_core::Key::N0),
        1 => Some(chip8_core::Key::N1),
        2 => Some(chip8_core::Key::N2),
        3 => Some(chip8_core::Key::N3),
        4 => Some(chip8_core::Key::N4),
        5 => Some(chip8_core::Key::N5),
        6 => Some(chip8_core::Key::N6),
        7 => Some(chip8_core::Key::N7),
        8 => Some(chip8_core::Key::N8),
        9 => Some(chip8_core::Key::N9),
        10 => Some(chip8_core::Key::NA),
        11 => Some(chip8_core::Key::NB),
        12 => Some(chip8_core::Key::NC),
        13 => Some(chip8_core::Key::ND),
        14 => Some(chip8_core::Key::NE),
        15 => Some(chip8_core::Key::NF),
        _ => None,
    }
}

#[derive(Debug)]
struct InputEvent {
    frame: u32,
    key: chip8_core::Key,
    press: bool,
}

fn load_input(path: &Path) -> Result<Vec<InputEvent>, String> {
    let text =
        std::fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let mut events = Vec::new();
    for (lineno, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() != 3 {
            return Err(format!(
                "{}:{}: expected '<frame> <key> press|release'",
                path.display(),
                lineno + 1
            ));
        }
        let frame: u32 = parts[0]
            .parse()
            .map_err(|_| format!("{}:{}: bad frame", path.display(), lineno + 1))?;
        let key = parse_key(parts[1])
            .ok_or_else(|| format!("{}:{}: bad key {:?}", path.display(), lineno + 1, parts[1]))?;
        let press = match parts[2] {
            "press" => true,
            "release" => false,
            _ => {
                return Err(format!(
                    "{}:{}: expected press|release",
                    path.display(),
                    lineno + 1
                ))
            }
        };
        events.push(InputEvent { frame, key, press });
    }
    Ok(events)
}

fn write_ppm(path: &Path, screen: &[u8; 64 * 32]) -> Result<(), String> {
    let mut out = Vec::with_capacity(16 + screen.len() * 3);
    out.extend_from_slice(b"P6 64 32\n255\n");
    for &p in screen.iter() {
        let v = if p != 0 { 255 } else { 0 };
        out.extend_from_slice(&[v, v, v]);
    }
    std::fs::write(path, out).map_err(|e| format!("write {}: {e}", path.display()))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let parsed = match parse_args(&args) {
        Ok(p) => p,
        Err(e) if e == "help" => {
            println!("{USAGE}");
            return ExitCode::from(0);
        }
        Err(e) if e == "tui" => {
            eprintln!("chip8-cli: --tui not implemented yet");
            return ExitCode::from(2);
        }
        Err(e) => {
            eprintln!("chip8-cli: {e}");
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    let rom_path = std::path::PathBuf::from(args.last().unwrap());
    let rom = match std::fs::read(&rom_path) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("chip8-cli: read {}: {e}", rom_path.display());
            return ExitCode::from(2);
        }
    };
    let mut chip = match chip8_core::Chip8::new(&rom, chip8_core::Config::default()) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("chip8-cli: {e}");
            return ExitCode::from(2);
        }
    };
    let events = match &parsed.input {
        Some(p) => match load_input(p) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("chip8-cli: {e}");
                return ExitCode::from(2);
            }
        },
        None => Vec::new(),
    };
    let frames = parsed.frames.unwrap_or(0);
    for frame in 0..frames {
        for ev in events.iter().filter(|e| e.frame == frame) {
            if ev.press {
                chip.key_press(ev.key);
            } else {
                chip.key_release(ev.key);
            }
        }
        chip.tick_timers(std::time::Duration::from_nanos(1_000_000_000 / 60));
        for _ in 0..10 {
            chip.step();
        }
    }
    if let Some(path) = &parsed.screenshot {
        if let Err(e) = write_ppm(path, chip.screen()) {
            eprintln!("chip8-cli: {e}");
            return ExitCode::from(2);
        }
    }
    ExitCode::from(0)
}
