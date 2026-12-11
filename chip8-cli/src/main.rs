use chip8_cli::default_speed_for;
use chip8_cli::headless;
use chip8_cli::tui;
use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

fn usage() -> ! {
    eprintln!("usage: chip8-cli [--headless] [--frames N] [--screenshot out.ppm] [--keys keys.txt] [--speed N] <ROM>");
    std::process::exit(2);
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut headless_mode = false;
    let mut frames: usize = 60;
    let mut screenshot: Option<PathBuf> = None;
    let mut keys_path: Option<PathBuf> = None;
    let mut speed: Option<usize> = None;
    let mut rom: Option<String> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--headless" => headless_mode = true,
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
        None => {
            // no ROM: list mode (TUI).
            return tui::run_list(&PathBuf::from("roms"));
        }
    };

    let data = match std::fs::read(&rom) {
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
    } else {
        emu.set_speed(default_speed_for(&rom));
    }

    if headless_mode {
        let keys = keys_path
            .as_ref()
            .map(headless::parse_keys)
            .unwrap_or_default();
        headless::run(&mut emu, frames, &keys);
        if let Some(path) = screenshot {
            if let Err(e) = headless::write_ppm(&path, &emu.screen()) {
                eprintln!("error: cannot write screenshot '{}': {}", path.display(), e);
                return ExitCode::from(1);
            }
        }
        println!("{}", emu.status_line());
        return ExitCode::SUCCESS;
    }

    let _ = emu; // TUI loads the ROM itself
    tui::run_standalone(std::path::Path::new(&rom))
}
